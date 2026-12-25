//! Fonts: font files are mapped on demand; the system font library is not scanned.
//!
//! Every kind of text has a family: a primary font and a chain of fonts tried when it lacks a
//! character. A font opened at one weight takes one slot, shared by every chain that names it.
//! Fonts other than the primaries, italics and derived bold faces are mapped on first use.

use skrifa::raw::types::NameId;

use crate::cache::FastMap;
use crate::text::feature::{FontFeature, FontFeatures};
use crate::text::font_path::FontFile;
use crate::text::fontconfig;
use crate::{FontSpec, FontWeight};

mod candidates;
mod face;
mod weight;

use candidates::Candidates;
pub(crate) use candidates::{fallback_files, font_for_char, generic_fonts};
use face::REGULAR;
pub(crate) use face::actual_style;
use face::is_color_emoji;
pub(crate) use face::{Face, built_in, glyph, has_char, load, postscript_name, select};
#[cfg(any(not(target_vendor = "apple"), test))]
pub(crate) use face::{family, font_count, fonts, name, names};
mod italic;
mod lookup;
mod resolve;
mod setup;
mod spec;

pub(crate) use italic::italic_candidates;
#[cfg(all(test, target_os = "linux"))]
pub(super) use setup::resolve_list;
pub use spec::{FontKind, FontSet, FontStack, FontWeights};

const WEIGHT_MIN: u16 = 100;
const WEIGHT_MAX: u16 = 900;

enum Slot {
    /// Not mapped yet: the candidates and the weight shift.
    Pending(Choices, i16),
    /// Not mapped yet: the configured fonts, of which the first color emoji font is taken, and
    /// the weight shift.
    Colored(Vec<FontFile>, i16),
    Ready(Loaded),
    Missing,
}

impl Slot {
    /// A slot opened from `file` at weight `shift`; other weights are derived on first use.
    fn opened(face: Face, file: FontFile, shift: i16) -> Slot {
        Slot::Ready(Loaded {
            face,
            origin: Some((file, shift)),
            derived: Vec::new(),
            slanted: false,
        })
    }
}

struct Loaded {
    face: Face,
    /// The file and weight shift it was opened with, to derive its other weights; `None` for
    /// a derived weight.
    origin: Option<(FontFile, i16)>,
    /// The slot derived for each weight step asked for, `None` when the font has no such
    /// weight; see [`Fonts::weighted`].
    derived: Vec<(i8, Option<u8>)>,
    /// Derived from an italic slot: the glyphs are italic and never slanted again.
    slanted: bool,
}

/// Slot of the interface font, which always opens.
const UI: u8 = 0;

/// Families of the kinds without a stack; those of stacks follow.
const MONO_FAMILY: usize = 0;
const UI_FAMILY: usize = 1;
const MATH_FAMILY: usize = 2;
const FIRST_STACK: usize = 3;

/// Maximum fonts used per setting. Slots are `u8`: the lists plus fallbacks must fit in 256.
const LISTED_FONTS: usize = 16;

/// Maximum slots for system fallbacks, leaving room for listed and bold fonts.
const SYSTEM_FALLBACKS: usize = 32;

/// Misses in one 256-code-point block after which the system is no longer asked.
const BLOCK_MISSES: u8 = 4;

/// Font files the system has named that could not be opened, after which a full cache is
/// cleared.
const UNOPENABLE_FILES: usize = 16;

/// Maximum entries in each resolution cache; cleared when full.
const RESOLVED_ENTRIES: usize = 1 << 16;

// Counts how often the system is asked for a font showing a character, for tests of the
// fallback caches.
#[cfg(test)]
thread_local! {
    pub(crate) static SYSTEM_LOOKUPS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The fonts of one kind of text.
struct Family {
    /// The first font that opened, at the family's weight.
    primary: u8,
    /// The slots tried in order for a character: the primary, the fonts listed after it, those
    /// of the kind it is based on, those of the other kind unless configured, the platform
    /// fallbacks, then the other kind's configured fonts, all at the family's weight.
    chain: Vec<u8>,
    /// Weight shift (see [`Face::open_at`]).
    shift: i16,
    monospaced: bool,
    /// The OpenType features of the family, as an index into [`Fonts::feature_sets`].
    features: u16,
    /// Slot of the primary's own italic, for monospaced families; `None` once it turns out to be
    /// absent or to have other advances.
    italic: Option<u8>,
    /// Whether `italic` has been mapped and checked.
    italic_checked: bool,
}

/// Fast paths of the first 128 code points; `None` if the primary font lacks the character.
type Ascii<T> = [Option<T>; 128];

pub(crate) struct Fonts {
    slots: Vec<Slot>,
    /// The file and weight shift of each slot holding one font; a chain naming the same reuses
    /// the slot.
    placed: Vec<(FontFile, i16, u8)>,
    /// One per kind: [`MONO_FAMILY`], [`UI_FAMILY`], [`MATH_FAMILY`], then the stacks.
    families: Vec<Family>,
    /// The distinct OpenType feature lists; index 0 is always empty.
    feature_sets: Vec<Vec<FontFeature>>,
    /// Slots holding a font's own italic, and the slot of the upright font each belongs to.
    italics: Vec<(u8, u8)>,
    /// (variant, char) to (slot, glyph ID); see [`Self::variant`].
    resolved: FastMap<(u8, char), (u8, u16)>,
    /// (variant, weight step, char) to (slot, glyph ID, widening) for other weights.
    resolved_weighted: FastMap<(u8, i8, char), (u8, u16, u8)>,
    /// ASCII fast path by variant.
    ascii: Vec<Ascii<(u8, u16)>>,
    /// Bold ASCII fast path by variant; `None` until resolved.
    ascii_bold: Vec<Ascii<(u8, u16, u8)>>,
    /// Candidates of the platform fallbacks, one slot each per weight.
    fallbacks: Vec<Choices>,
    /// The platform fallback slots opened so far, by weight shift.
    fallback_sets: Vec<(i16, Vec<u8>)>,
    /// Index of the color emoji font in `fallbacks`.
    emoji_choice: usize,
    /// Slot of the color emoji font, tried first for characters with emoji presentation. It has
    /// no weight, so every set shares it.
    emoji: u8,
    /// Slot of the configured color emoji font, tried ahead of `emoji` for the characters it
    /// has; `None` without configured fonts.
    configured_emoji: Option<u8>,
    /// System fallback fonts, the weight shift they were opened at and their slots.
    system: Vec<(FontFile, i16, u8)>,
    /// Files the system named that could not be opened, which it is not asked for again.
    unopenable: Vec<FontFile>,
    /// Misses per block (code point / 256).
    block_misses: FastMap<u32, u8>,
}

/// Candidates for a fallback slot: fontconfig results precede fixed files. Queried on first use.
#[derive(Clone)]
struct Choices {
    /// Such as `sans-serif:lang=zh-cn`.
    query: Option<String>,
    files: Vec<FontFile>,
    /// Representative character.
    probe: Option<char>,
}

impl Choices {
    fn files(files: Vec<FontFile>) -> Choices {
        Choices {
            query: None,
            files,
            probe: None,
        }
    }

    /// Returns every candidate, best first.
    fn all(&self) -> Vec<FontFile> {
        let mut files = self.query.as_deref().map_or_else(Vec::new, fontconfig::sorted);
        files.extend(self.files.iter().cloned());
        files
    }

    /// Opens, at weight `shift`, the first candidate containing [`Self::probe`], or the first
    /// that opens when there is no probe or none contains it.
    fn open(&self, shift: i16) -> Option<(Face, FontFile)> {
        let asked = self.query.as_deref().map_or_else(Vec::new, fontconfig::sorted);
        let mut first = None;
        let faces = asked.iter().chain(&self.files);
        for (face, file) in
            faces.filter_map(|file| Face::open_at(file, shift).map(|f| (f, file.clone())))
        {
            let Some(probe) = self.probe else {
                return Some((face, file));
            };
            if face.glyph(probe) != 0 {
                return Some((face, file));
            }
            first.get_or_insert((face, file));
        }
        first
    }
}

#[cfg(test)]
pub(crate) mod tests;
