//! Shaped lines: bidirectional reordering and shaping by font and script.
//!
//! Complex text (see [`is_complex`]) goes through here. Other left-to-right text (digits,
//! punctuation, CJK, emoji) is laid out per character.
//!
//! Eligible left-to-right pieces are shaped in cached words and individual spaces. Kerning
//! across an ASCII space is not applied in those pieces.

use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;

use harfrust::Script;
use unicode_bidi::{BidiClass, BidiInfo, Level};
use unicode_segmentation::{GraphemeCursor, UnicodeSegmentation};

use crate::text::emoji as sequence;

use crate::FontKind;
use crate::cache::{FastMap, FxHasher, Generations};
use crate::text::FontStyle;
use crate::text::feature::FontFeature;
use crate::text::font::Face;
use crate::text::glyphs::GlyphCache;
use crate::text::glyphs::widening;
use crate::text::punctuation::{Glyph, PunctuationContext, contextual, is_cjk};
use crate::text::shaper::{Settings, ShapedGlyph, Shaper};
use crate::text::squeeze::{self, Mark};
use crate::text::unicode::{self, attaches, is_shared};

mod direction;
mod placement;
mod shaped;
mod shaping;

pub use direction::Direction;
pub(crate) use direction::is_complex;
pub use placement::tab_stop;

/// A glyph of a shaped line, in logical pixels.
#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug, Clone, Copy)]
pub(crate) struct LineGlyph {
    pub(crate) slot: u8,
    pub(crate) id: u16,
    /// From the line start.
    pub(crate) x: f32,
    /// Upward from the baseline.
    pub(crate) y: f32,
    /// First character of the cluster.
    pub(crate) base: char,
}

/// An indivisible piece of the source text and its place in the line.
#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug, Clone)]
pub(crate) struct LineCluster {
    /// Byte range in the source.
    pub(crate) range: Range<u32>,
    /// Left edge from the line start.
    pub(crate) x: f32,
    pub(crate) w: f32,
    /// In a right-to-left run.
    pub(crate) rtl: bool,
    /// Where its glyphs are placed from: left of `x` when squeezing removed its own leading
    /// blank, which leaves the caret boundary at `x`.
    pub(crate) pen: f32,
    /// Index of its first glyph in [`ShapedLine::glyphs`].
    pub(crate) glyph: u32,
}

/// A piece of shaped text that cannot be divided: what a caret steps over and what a cell of
/// a grid holds.
///
/// It follows the script, not only the characters: a base letter with its marks, the letters
/// of an Indic conjunct, or a Myanmar kinzi with the consonant it sits on are one cluster each,
/// where grapheme rules alone would split some of them.
///
/// # Examples
///
/// ```
/// use fui_render::{Direction, Font, FontSet, FontSystem, TextCluster};
///
/// # fn main() -> Result<(), fui_render::Error> {
/// let fonts = FontSystem::new(&FontSet::default())?;
/// let mut clusters: Vec<TextCluster> = Vec::new();
/// fonts.clusters(Font::ui(14.0), "ab", Direction::Ltr, |cluster| clusters.push(cluster));
/// assert_eq!(clusters.len(), 2);
/// assert_eq!(clusters[1].range, 1..2);
/// assert!(clusters[1].x >= clusters[0].x + clusters[0].width - 0.5);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TextCluster {
    /// The bytes of the text it covers.
    pub range: Range<usize>,
    /// Its left edge from the left end of the line, in logical pixels.
    pub x: f32,
    /// Its width in logical pixels.
    pub width: f32,
    /// Whether it lies in a right-to-left run.
    pub rtl: bool,
}

/// A shaped line in visual order.
#[derive(Debug, Default)]
pub(crate) struct ShapedLine {
    /// Paragraph direction.
    pub(crate) dir: Direction,
    pub(crate) width: f32,
    /// The fonts chosen for punctuation from the surrounding text, by byte position. Another
    /// context reuses the line only if it chooses the same.
    context: Box<[(u32, Option<Glyph>)]>,
    /// Whether the line was shaped with its own text as the context.
    own_context: bool,
    /// The mark placed last, which may be squeezed against the text after the line.
    pub(crate) last: Option<Mark>,
    /// Left to right.
    pub(crate) glyphs: Vec<LineGlyph>,
    /// Left to right.
    pub(crate) clusters: Vec<LineCluster>,
    /// Indices of `clusters` in the order of their characters, as cuts find them by byte.
    logical: Vec<u32>,
    /// Whether any cluster lies in a right-to-left run.
    pub(crate) rtl: bool,
}

/// The clusters of a line that start in a byte range, as [`ShapedLine::cut`] gives them.
pub(crate) struct Cut {
    /// Indices in [`ShapedLine::clusters`], left to right.
    pub(crate) clusters: Range<usize>,
    /// Indices in [`ShapedLine::glyphs`], left to right.
    pub(crate) glyphs: Range<usize>,
    /// Where the first is placed, from the line start: its left edge.
    pub(crate) start: f32,
    /// Where the cluster after them is placed, or the line's width: their right edge.
    pub(crate) end: f32,
}

/// Lines per cache generation, counting each parameter set separately. A fuller generation
/// rotates when the renderer draws its next frame, so a frame that shapes more keeps what it
/// needs.
const LINE_ENTRIES: usize = 512;

/// Lines that rotate a generation at once, bounding memory when one frame shapes more, or when
/// text is measured without frames being drawn.
const LINE_HARD_LIMIT: usize = 4 * LINE_ENTRIES;

/// Kind, style, quarter-pixel size and forced direction (`None`: from content).
type LineParams = (FontKind, FontStyle, u32, Option<Direction>);

type Generation = FastMap<Box<str>, Vec<(LineParams, Option<u64>, Rc<ShapedLine>)>>;

/// Two-generation cache, rotated per frame like the glyph cache; reused old lines move back.
#[derive(Default)]
pub(crate) struct LineCache {
    generations: [Generation; 2],
    /// Lines, not texts, so one text at many sizes (animation) is bounded too.
    count: usize,
    /// Reusable shapes shared by lines and font sizes.
    words: WordCache,
}

impl LineCache {
    /// Starts a frame, rotating if the new generation holds more than [`LINE_ENTRIES`] lines.
    pub(crate) fn new_frame(&mut self) {
        self.words.0.new_frame();
        if self.count > LINE_ENTRIES {
            self.rotate();
        }
    }

    fn rotate(&mut self) {
        self.generations.swap(0, 1);
        self.generations[0].clear();
        self.count = 0;
    }
}

/// A run of one font and script: byte range, slot, script.
struct Piece {
    range: Range<usize>,
    slot: u8,
    script: Script,
    /// Synthesis for contextual glyphs already resolved at their requested weight.
    widen: Option<u8>,
}

/// Part of a bidi run, by byte range: text or an emoji sequence.
enum Segment {
    Text(Range<usize>),
    Emoji(Range<usize>),
}

/// A cluster with source and glyph ranges relative to the fragment.
struct RawCluster {
    /// Bytes covered in the UTF-8 source.
    source: Range<u32>,
    /// Glyphs in the fragment's shared buffer.
    glyphs: Range<usize>,
    /// First character, for drawing and squeezing.
    base: char,
    /// Last character, for squeezing against the next cluster.
    last: char,
    /// Whether missing glyphs can be placeholders for selectors and joiners.
    marked: bool,
}

/// Shape data stored contiguously so placement needs no per-cluster allocations.
#[derive(Default)]
struct RawShape {
    /// Clusters and their ranges in the source and glyph buffers.
    clusters: Vec<RawCluster>,
    /// Glyphs referenced by the clusters.
    glyphs: Vec<ShapedGlyph>,
}

/// The soft byte limit per generation, with fourfold slack during a frame.
const WORD_CACHE_BYTES: usize = 2 << 20;

/// Longer words are shaped directly to keep single entries small.
const MAX_CACHED_WORD_BYTES: usize = 256;

/// A word in font units, with its original inputs to check hash collisions.
struct CachedWord {
    /// Font and shaping features.
    settings: Settings,
    /// The UTF-8 source, including a space when shaped on its own.
    text: Box<str>,
    /// Shape with byte ranges relative to the word.
    shape: Rc<RawShape>,
}

/// Two generations of word shapes, keyed by the hash of the settings and UTF-8 text.
struct WordCache(Generations<u64, CachedWord>);

impl Default for WordCache {
    /// Creates an empty cache with per-frame rotation and a hard byte limit.
    fn default() -> Self {
        Self(Generations::per_frame(WORD_CACHE_BYTES))
    }
}

impl WordCache {
    /// Returns the shape of a left-to-right word in font units.
    fn get(
        &mut self,
        shaper: &mut Shaper,
        face: &Face,
        settings: Settings,
        extra: &[FontFeature],
        text: &str,
    ) -> Rc<RawShape> {
        let mut shape = || shape_clusters(shaper, face, settings, extra, 0.0, text);
        if text.len() > MAX_CACHED_WORD_BYTES {
            return Rc::new(shape());
        }
        let mut hasher = FxHasher::default();
        settings.hash(&mut hasher);
        text.hash(&mut hasher);
        let entry = self.0.get_or_insert_with(
            hasher.finish(),
            |word| {
                word.text.len()
                    + std::mem::size_of::<(u64, CachedWord)>()
                    + std::mem::size_of::<RawShape>()
                    + word.shape.clusters.capacity() * std::mem::size_of::<RawCluster>()
                    + word.shape.glyphs.capacity() * std::mem::size_of::<ShapedGlyph>()
            },
            || CachedWord {
                settings,
                text: text.into(),
                shape: Rc::new(shape()),
            },
        );
        if entry.settings == settings && *entry.text == *text {
            entry.shape.clone()
        } else {
            Rc::new(shape())
        }
    }
}

/// Shapes one fragment with ranges relative to its start, in clusters from left to right. `size`
/// is in pixels; 0 keeps font units.
fn shape_clusters(
    shaper: &mut Shaper,
    face: &Face,
    settings: Settings,
    extra: &[FontFeature],
    size: f32,
    text: &str,
) -> RawShape {
    let scale = if size == 0.0 {
        1.0
    } else {
        size / face.units_per_em()
    };
    let mut shape = RawShape::default();
    shaper.shape(
        &face.at(settings.optical),
        settings,
        extra,
        text,
        scale,
        |source, glyphs| {
            let start = shape.glyphs.len();
            shape.glyphs.extend_from_slice(glyphs);
            let cluster = &text[source.start as usize..source.end as usize];
            shape.clusters.push(RawCluster {
                source,
                glyphs: start..shape.glyphs.len(),
                base: cluster.chars().next().unwrap_or(' '),
                last: cluster.chars().next_back().unwrap_or(' '),
                marked: cluster.chars().any(sequence::ignorable),
            });
        },
    );
    shape
}

/// Position and squeezing state shared by all fragments of a line.
struct Placement<'a> {
    /// The source used for font selection and shaping.
    text: &'a str,
    context: PunctuationContext<'a>,
    start: usize,
    /// Quantised size in logical pixels.
    size: f32,
    /// Current horizontal position.
    pen: f32,
    /// The advance of `0`, which sets the tab stops; 0 in text without tabs.
    digit: f32,
    /// Last punctuation glyph in left-to-right order.
    prev: Option<Mark>,
    /// Fonts chosen from the surrounding text, for [`ShapedLine::context`].
    decisions: Vec<(u32, Option<Glyph>)>,
    /// Glyphs and clusters already placed.
    line: ShapedLine,
}

/// Returns whether positioning requires shaping: complex text, tabular figures or a right-to-left
/// paragraph.
pub(crate) fn needs_line(text: &str, style: FontStyle, dir: Direction) -> bool {
    !text.is_empty() && (style.spacing != 0 || dir.is_rtl() || needs_shaping(text, style))
}

/// Returns whether `text` in `dir` may be ordered differently from its own rows: it has a
/// right-to-left letter, an Arabic number or an explicit direction, which the rows of a paragraph
/// share. Other text resolves to the paragraph's direction throughout, so a row of it laid out
/// alone stands as it does in the paragraph.
pub(crate) fn needs_levels(text: &str, dir: Direction) -> bool {
    dir.is_rtl()
        || text.chars().any(|c| {
            matches!(
                unicode_bidi::bidi_class(c),
                BidiClass::R | BidiClass::AL | BidiClass::AN
            ) || matches!(c as u32, 0x200E | 0x200F | 0x202A..0x202F | 0x2066..0x206A)
        })
}

/// Returns whether `text` in `style` needs shaping: it is complex, has digits to make tabular, or
/// tabs, whose width depends on where they are.
pub(crate) fn needs_shaping(text: &str, style: FontStyle) -> bool {
    is_complex(text)
        || (style.tabular && text.bytes().any(|b| b.is_ascii_digit()))
        || text.contains('\t')
}

#[cfg(test)]
mod tests;
