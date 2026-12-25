//! Glyph cache: rasterized glyphs, advances, emoji sequences, and synthesized italic and bold.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use harfrust::Script;
use skrifa::raw::types::GlyphId;
use skrifa::{DrawMemory, Font, HintOptions, RasterTarget, ScalerFont};
use zeno::{Fill, Format, Join, Mask, Origin, Placement, Stroke, Style, Transform, Vector};

use crate::text::emoji as sequence;

use crate::FontKind;
use crate::TextAntialias;
use crate::cache::{FastMap, Generations};
use crate::text::antialias::{DesktopTextSettings, LcdFilter, Raster, Rendering, SubpixelOrder};
use crate::text::antialias::{subpixel_mask, threshold};
use crate::text::font::{Face, Fonts};
use crate::text::line::{Direction, LineCache, LineCluster, ShapedLine, needs_line};
use crate::text::punctuation::{PunctuationContext, contextual};
use crate::text::shaper::{Settings, Shaper};
use crate::text::squeeze::{self, Blank, Mark};
use crate::text::system_outline::GlyphPath;
use crate::text::{BOLD_RATIO, FontStyle, Metrics, OBLIQUE_DEGREES, fontconfig};

mod measure;
mod rasterize;
mod shaping;

pub(crate) use rasterize::*;

/// Soft limit of one glyph cache generation at 1× scale, in bytes.
///
/// The two generations swap at frame start. A frame needing more (dense CJK) keeps all of it, up
/// to four times this per generation. Higher display scales raise the limit up to
/// [`MAX_GLYPH_CACHE_BYTES`].
pub(crate) const GLYPH_CACHE_BYTES: usize = 2 << 20;

/// Ceiling for one glyph cache generation at high DPI (e.g. 2× 4K with CJK).
const MAX_GLYPH_CACHE_BYTES: usize = 4 << 20;

/// Maximum advance cache entries; cleared when full.
pub(crate) const ADVANCE_CACHE_ENTRIES: usize = 1 << 16;

/// Maximum fonts and sizes whose system settings, and whether the font grid-fits there, are kept;
/// each cleared when full.
const RENDERING_ENTRIES: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct GlyphKey {
    pub(crate) slot: u8,
    pub(crate) glyph: u16,
    /// Physical pixel font size in quarter pixels. `u16` would saturate past 16383 px.
    pub(crate) size: u32,
    /// Horizontal subpixel step: quarters of a pixel.
    pub(crate) subpixel: u8,
    /// Synthesized italic: slanted upright glyphs.
    pub(crate) oblique: bool,
    /// Synthesized weight: strokes widened by this many hundreds of weight units.
    pub(crate) widen: u8,
    /// Synthesized narrowing: this many sixteenths taken off the width, at most [`MAX_SQUEEZE`].
    pub(crate) squeeze: u8,
    /// Stretched or narrowed horizontally until its advance is this many pixels; 0 leaves it.
    /// Joined lines and blocks use it to fill their cell exactly.
    pub(crate) fit: u16,
    /// Coverage mapped for a dark background (see [`GlyphCache::get`]).
    pub(crate) dark: bool,
    pub(crate) raster: Raster,
    /// Whether outlines are hinted. Only vertical positions move, so layout is unaffected.
    pub(crate) hinted: bool,
}

/// The most a glyph is narrowed to fit a cell before it is scaled down, in sixteenths: to 11/16.
pub(crate) const MAX_SQUEEZE: u8 = 5;

/// The sixteenths to narrow a glyph by so that `room` of `width` is enough, rounded up and at most
/// [`MAX_SQUEEZE`]; `width` must exceed `room`.
pub(crate) fn squeeze_for(room: i32, width: i32) -> u8 {
    let missing = 1.0 - room as f32 / width as f32;
    ((missing * 16.0).ceil() as u8).clamp(1, MAX_SQUEEZE)
}

/// What the bytes of a glyph hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GlyphFormat {
    /// One coverage byte per pixel.
    Coverage,
    /// Red, green and blue coverage per pixel.
    Subpixel,
    /// Straight RGBA8.
    Color,
}

pub(crate) struct Glyph {
    /// In physical pixels, like the three fields below.
    pub(crate) width: u16,
    pub(crate) height: u16,
    /// Offset of the left edge from the pen, rightward.
    pub(crate) left: i16,
    /// Height of the top edge above the baseline.
    pub(crate) top: i16,
    pub(crate) format: GlyphFormat,
    /// Shared by blending threads.
    pub(crate) data: Arc<[u8]>,
}

/// Platform default for hinting, matching system text: off on macOS, on elsewhere.
const HINTING: bool = cfg!(not(target_vendor = "apple"));

pub(crate) struct GlyphCache {
    pub(crate) fonts: Fonts,
    /// Different for every font system and every change of its fonts.
    pub(crate) revision: u64,
    /// Whether outlines are hinted where the system does not decide.
    pub(crate) hinting: bool,
    /// Outline scalers, hinted ones kept for their programs.
    scalers: Scalers,
    /// Each generation is limited to [`GLYPH_CACHE_BYTES`] (scaled up with display DPI).
    glyphs: Generations<(GlyphKey, i16), Glyph>,
    glyph_cap: usize,
    /// (slot, glyph, size × 4) to advance in logical pixels.
    pub(crate) advances: FastMap<(u8, u16, u32), f32>,
    /// (slot, optical, features, character) to the glyph its kind's OpenType features draw it
    /// as, or 0 when they leave it to the character map.
    feature_glyphs: FastMap<(u8, i16, u16, char), u16>,
    pub(crate) shaper: Shaper,
    /// Shaped lines of complex text; see [`crate::text::line`].
    pub(crate) lines: LineCache,
    /// Embedding levels of the paragraphs rows of text were shaped in.
    pub(crate) bidi: crate::text::bidi::Bidi,
    /// The levels of the row being shaped, kept to shape the next one without allocating.
    pub(crate) row_levels: Vec<unicode_bidi::Level>,
    /// Shaped emoji sequences in new and old generations, at the last optical size used.
    sequences: [SequenceCache; 2],
    /// Cached because measuring [`heights`] may read outlines.
    metrics: RefCell<FastMap<(FontKind, u32), Metrics>>,
    /// (slot, glyph, optical coordinate) to the blank half of full-width punctuation.
    pub(crate) blanks: FastMap<(u8, u16, i16), Blank>,
    /// Runs shaped with ligatures, in generations as `sequences`.
    ligated: [ligature::Cache; 2],
    /// (slot, size × 4) to the optical-size coordinate, for faces with that axis.
    opticals: FastMap<(u8, u32), i16>,
    /// The text whose parts were laid out last; see [`GlyphCache::range_line`].
    last_text: LastText,
    /// Defaults for the system's settings; see [`GlyphCache::set_desktop`].
    desktop: DesktopTextSettings,
    /// Optional `ClearType` contrast (`1000..=2200`); see [`GlyphCache::set_contrast`].
    contrast: Option<u16>,
    /// (slot, size × 4) to the system's settings for drawing it, the last one apart.
    renderings: FastMap<(u8, u32), Rendering>,
    last_rendering: Option<((u8, u32), Rendering)>,
    /// (slot, pixels per em) to whether its font asks for grid fitting there, the last one apart.
    grid_fits: FastMap<(u8, u32), bool>,
    last_grid_fit: Option<((u8, u32), bool)>,
}

/// A text and the line it is shaped as, kept so that its parts, drawn one after another, find
/// the line without scanning and hashing all of it each time.
#[derive(Default)]
struct LastText {
    text: String,
    /// Kind, style and quarter-pixel size; `None` before any text.
    params: Option<(FontKind, FontStyle, u32)>,
    /// `None` when the text needs no shaping.
    line: Option<Rc<ShapedLine>>,
}

/// The shaped line a range of text is laid out with; see [`GlyphCache::range_line`].
pub(crate) enum RangeLine {
    /// All of the text, to cut the range from (see [`ShapedLine::cut`]), so that ranges add up
    /// to the whole with kerning, ligatures and squeezing across their ends.
    Cut(Rc<ShapedLine>),
    /// The range shaped by itself, as text with right-to-left runs is, with punctuation chosen
    /// from all of the text.
    Alone(Rc<ShapedLine>),
}

/// A number no font system has had, for [`GlyphCache::revision`].
fn next_revision() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// Maximum cached metrics; cleared when full.
const METRICS_ENTRIES: usize = 64;

/// Maximum emoji sequences per generation.
const SEQUENCE_ENTRIES: usize = 1024;

/// Maximum cached optical-size coordinates; cleared when full.
const OPTICAL_ENTRIES: usize = 256;

type SequenceCache = FastMap<Box<str>, (i16, Option<Rc<Shaped>>)>;

/// An emoji sequence shaped by the emoji font, in units of the font size.
#[derive(Debug)]
pub(crate) struct Shaped {
    pub(crate) slot: u8,
    /// (glyph ID, x offset, y offset, advance).
    pub(crate) glyphs: Vec<(u16, f32, f32, f32)>,
}

impl Shaped {
    /// Returns the rightmost glyph edge. Some fonts layer a picture from overlapping glyphs, so
    /// summing advances overshoots.
    pub(crate) fn advance(&self) -> f32 {
        let mut pen = 0.0;
        let mut right = 0.0f32;
        for &(_, dx, _, advance) in &self.glyphs {
            right = right.max(pen + dx + advance);
            pen += advance;
        }
        right
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Resolved {
    pub(crate) slot: u8,
    pub(crate) glyph: u16,
    /// In logical pixels, including synthesized widening.
    pub(crate) advance: f32,
    /// Font advance before synthesized widening, in logical pixels.
    pub(crate) font_advance: f32,
    /// Hundreds of weight units asked for that the font lacks: strokes are widened by them.
    pub(crate) widen: u8,
}

impl Resolved {
    pub(crate) fn mark(self, c: char) -> Option<Mark> {
        squeeze::candidate(c).then_some((self.slot, self.glyph, self.advance))
    }
}

impl GlyphCache {
    pub(crate) fn new(fonts: Fonts) -> Self {
        Self {
            fonts,
            revision: next_revision(),
            hinting: HINTING,
            scalers: Scalers::default(),
            glyphs: Generations::per_frame(GLYPH_CACHE_BYTES),
            glyph_cap: GLYPH_CACHE_BYTES,
            advances: FastMap::default(),
            feature_glyphs: FastMap::default(),
            shaper: Shaper::default(),
            lines: Default::default(),
            bidi: Default::default(),
            row_levels: Vec::new(),
            sequences: Default::default(),
            metrics: RefCell::default(),
            blanks: FastMap::default(),
            ligated: Default::default(),
            opticals: FastMap::default(),
            last_text: LastText::default(),
            desktop: DesktopTextSettings::default(),
            contrast: None,
            renderings: FastMap::default(),
            last_rendering: None,
            grid_fits: FastMap::default(),
            last_grid_fit: None,
        }
    }

    /// Replaces the fonts, dropping everything cached for the old ones.
    pub(crate) fn set_fonts(&mut self, fonts: Fonts) {
        self.fonts = fonts;
        self.revision = next_revision();
        self.scalers = Scalers::default();
        self.shaper = Shaper::default();
        self.glyphs.clear();
        self.advances = FastMap::default();
        self.feature_glyphs = FastMap::default();
        self.lines = LineCache::default();
        self.sequences = Default::default();
        self.metrics.borrow_mut().clear();
        self.blanks = FastMap::default();
        self.ligated = Default::default();
        self.opticals = FastMap::default();
        self.last_text = LastText::default();
        self.renderings = FastMap::default();
        self.last_rendering = None;
        self.grid_fits = FastMap::default();
        self.last_grid_fit = None;
    }

    /// Starts a frame, rotating the glyph and line caches if due (see
    /// [`Generations::per_frame`]).
    pub(crate) fn new_frame(&mut self) {
        self.glyphs.new_frame();
        self.lines.new_frame();
        self.bidi.new_frame();
    }

    /// Scales the per-generation glyph cache budget up with display `scale` (area grows as
    /// `scale²`), capped at [`MAX_GLYPH_CACHE_BYTES`].
    pub(crate) fn note_scale(&mut self, scale: f32) {
        let factor = (scale * scale).clamp(1.0, 4.0);
        let target = ((GLYPH_CACHE_BYTES as f32 * factor) as usize).min(MAX_GLYPH_CACHE_BYTES);
        if target > self.glyph_cap {
            self.glyph_cap = target;
            self.glyphs.set_cap(target);
        }
    }
}

/// Returns the stroke widening, as a share of the font size, that stands for `hundreds` of
/// weight units.
pub(crate) fn widening(hundreds: u8) -> f32 {
    f32::from(hundreds) * BOLD_RATIO / 3.0
}

/// Whether a font's `gasp` table asks for grid fitting at `ppem` in antialiased text, as each
/// range up to a size tells; yes without the table. Version 1 tells it for `ClearType`'s symmetric
/// smoothing, which antialiased text follows, as on Windows; version 0 only for the older font
/// smoothing.
fn grid_fits_at(gasp: Option<&[u8]>, ppem: u32) -> bool {
    /// Grid fitting for the older font smoothing, and for `ClearType`'s symmetric smoothing.
    const GRIDFIT: u16 = 0x1;
    const SYMMETRIC_GRIDFIT: u16 = 0x4;
    let Some(gasp) = gasp else {
        return true;
    };
    let at = |i: usize| gasp.get(i..i + 2).map(|b| u16::from_be_bytes([b[0], b[1]]));
    let (Some(version), Some(count)) = (at(0), at(2)) else {
        return true;
    };
    let bit = if version == 0 {
        GRIDFIT
    } else {
        SYMMETRIC_GRIDFIT
    };
    (0..usize::from(count))
        .map_while(|i| Some((at(4 + 4 * i)?, at(6 + 4 * i)?)))
        .find(|&(max, _)| ppem <= u32::from(max))
        .is_none_or(|(_, behavior)| behavior & bit != 0)
}

/// Returns x-height and cap height in logical pixels, measured from `x` and `H` if the OS/2 table
/// (versions 0 and 1) lacks them.
pub(crate) fn heights(font: &Font, size: f32) -> (f32, f32) {
    let metrics = font.metrics();
    let scale = size / f32::from(font.units_per_em());
    let top = |stated: Option<skrifa::raw::types::F48Dot16>, c: char| {
        if let Some(stated) = stated.map(|stated| stated.to_f32()).filter(|&h| h > 0.0) {
            return stated * scale;
        }
        let glyph = GlyphId::new(crate::text::font::glyph(font, c).into());
        font.glyph_metrics().extents(glyph).map_or(0.0, |ink| ink.y_bearing * scale)
    };
    (top(metrics.x_height, 'x'), top(metrics.cap_height, 'H'))
}

mod ligature;

#[cfg(test)]
mod tests;
