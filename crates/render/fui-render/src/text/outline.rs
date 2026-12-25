//! Glyph outlines, for text drawn as vector paths (such as text in SVG images).
//!
//! A request lists fonts as a [`FontSet`](crate::FontSet) does; characters they lack go to the
//! platform's fallback fonts in turn, then to the font the system picks for them. Files are
//! mapped on demand and outlines cached by font and glyph.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use skrifa::{DrawMemory, ScalerFont};
use zeno::{Command, PathData, Point};

use crate::text::font::{
    Face, actual_style, built_in, fallback_files, font_for_char, italic_candidates,
};
use crate::text::font_path::{FontFile, resolve_face, resolve_name};
use crate::text::system_outline::GlyphPath;
use crate::{FontSpec, FontWeight};

mod inner;

/// The font of a text drawn as outlines: fonts by priority, a weight and a style.
///
/// # Examples
///
/// ```
/// use fui_render::{FontSpec, FontWeight, GenericFamily, OutlineFont};
///
/// let fonts = [
///     FontSpec::Name("Helvetica".into()),
///     FontSpec::Generic(GenericFamily::SansSerif),
/// ];
/// let heading = OutlineFont::new(&fonts).bold().italic();
/// assert_eq!((heading.weight, heading.italic), (FontWeight::BOLD, true));
/// ```
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct OutlineFont<'a> {
    /// The fonts, tried in order for each character; the platform's fallbacks follow, then the
    /// font the system picks for it.
    pub fonts: &'a [FontSpec],
    /// The weight, from 100 to 900 and rounded to a hundred; 400 is regular.
    pub weight: FontWeight,
    /// Italic, slanting the upright font when it has no italic.
    pub italic: bool,
}

impl<'a> OutlineFont<'a> {
    /// Upright text of regular weight in `fonts`.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontSpec, FontWeight, GenericFamily, OutlineFont};
    ///
    /// let fonts = [FontSpec::Generic(GenericFamily::Serif)];
    /// let font = OutlineFont::new(&fonts);
    /// assert_eq!((font.weight, font.italic), (FontWeight::NORMAL, false));
    /// ```
    pub const fn new(fonts: &'a [FontSpec]) -> OutlineFont<'a> {
        OutlineFont {
            fonts,
            weight: FontWeight::NORMAL,
            italic: false,
        }
    }

    /// The same font at `weight`.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontWeight, OutlineFont};
    ///
    /// assert_eq!(OutlineFont::new(&[]).weight(FontWeight::LIGHT).weight, FontWeight::LIGHT);
    /// ```
    #[must_use]
    pub const fn weight(mut self, weight: FontWeight) -> OutlineFont<'a> {
        self.weight = weight;
        self
    }

    /// The same font at weight 700.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontWeight, OutlineFont};
    ///
    /// assert_eq!(OutlineFont::new(&[]).bold().weight, FontWeight::BOLD);
    /// ```
    #[must_use]
    pub const fn bold(self) -> OutlineFont<'a> {
        self.weight(FontWeight::BOLD)
    }

    /// The same font in italic.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::OutlineFont;
    ///
    /// assert!(OutlineFont::new(&[]).italic().italic);
    /// ```
    #[must_use]
    pub const fn italic(mut self) -> OutlineFont<'a> {
        self.italic = true;
        self
    }
}

/// A glyph outline and its advance.
///
/// Coordinates are in em, from the left end of the baseline, with y pointing down. The outline
/// is shared with the cache, so cloning a glyph does not copy it.
///
/// # Examples
///
/// ```
/// use fui_render::{FontSpec, GenericFamily, OutlineFont, OutlineFonts};
///
/// let fonts = OutlineFonts::new();
/// let sans = [FontSpec::Generic(GenericFamily::SansSerif)];
/// if let Some(glyph) = fonts.glyph(OutlineFont::new(&sans), 'A') {
///     // At 16 pixels the pen moves on by this much.
///     let advance = glyph.advance * 16.0;
///     assert!(advance > 0.0 && !glyph.outline.is_empty());
/// }
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct OutlineGlyph {
    /// Lines and quadratic and cubic curves, in em.
    pub outline: Arc<[Command]>,
    /// The horizontal distance to the next glyph, in em.
    pub advance: f32,
}

/// Vertical metrics of a font in em, all positive.
///
/// # Examples
///
/// ```
/// use fui_render::{FontSpec, GenericFamily, OutlineFont, OutlineFonts};
///
/// let fonts = OutlineFonts::new();
/// let serif = [FontSpec::Generic(GenericFamily::Serif)];
/// let metrics = fonts.metrics(OutlineFont::new(&serif));
/// // A line of 16 pixel text.
/// let height = (metrics.ascent + metrics.descent) * 16.0;
/// assert!(height > 0.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct OutlineMetrics {
    /// The height above the baseline.
    pub ascent: f32,
    /// The depth below the baseline.
    pub descent: f32,
    /// The height of the lowercase `x`.
    pub x_height: f32,
}

/// Fonts for glyph outlines, caching files and outlines; one registry can serve every image.
///
/// # Examples
///
/// ```
/// use fui_render::{FontSpec, GenericFamily, OutlineFont, OutlineFonts};
///
/// let fonts = OutlineFonts::new();
/// let families = [
///     FontSpec::Name("Helvetica".into()),
///     FontSpec::Generic(GenericFamily::SansSerif),
/// ];
/// let bold = OutlineFont::new(&families).bold();
/// let width: f32 = "Hi"
///     .chars()
///     .filter_map(|c| fonts.glyph(bold, c))
///     .map(|glyph| glyph.advance)
///     .sum();
/// assert!(width >= 0.0);
/// ```
pub struct OutlineFonts {
    /// Locked, so that several users can share the caches.
    inner: Mutex<Inner>,
}

/// An opened font and how to take its outlines.
struct OutlineFace {
    face: Face,
    /// Slants the outlines (by a shear of 0.25, about 14°) when the font has no italic.
    fake_italic: bool,
}

/// Where a face comes from, as remembered.
enum Source {
    /// A family name, compared ignoring ASCII case.
    Name(String),
    Path(PathBuf),
    Bytes(&'static [u8]),
    /// An index into [`Inner::fallbacks`].
    Fallback(usize),
    /// A font the system picks for a character.
    File(FontFile),
}

/// Where a face comes from, as asked.
#[derive(Clone, Copy)]
enum Wanted<'a> {
    Name(&'a str),
    Path(&'a Path),
    Bytes(&'static [u8]),
    Fallback(usize),
    File(&'a FontFile),
}

impl Source {
    fn is(&self, wanted: Wanted<'_>) -> bool {
        match (self, wanted) {
            (Source::Name(a), Wanted::Name(b)) => a.eq_ignore_ascii_case(b),
            (Source::Path(a), Wanted::Path(b)) => a == b,
            (Source::Bytes(a), Wanted::Bytes(b)) => std::ptr::eq(*a, b),
            (Source::Fallback(a), Wanted::Fallback(b)) => *a == b,
            (Source::File(a), Wanted::File(b)) => a == b,
            _ => false,
        }
    }
}

impl Wanted<'_> {
    fn remembered(self) -> Source {
        match self {
            Wanted::Name(name) => Source::Name(name.to_owned()),
            Wanted::Path(path) => Source::Path(path.to_owned()),
            Wanted::Bytes(bytes) => Source::Bytes(bytes),
            Wanted::Fallback(index) => Source::Fallback(index),
            Wanted::File(file) => Source::File(file.clone()),
        }
    }
}

/// Soft limit of the outline cache, in bytes; it is cleared when exceeded.
const GLYPH_CACHE_BYTES: usize = 8 << 20;

/// Maximum lookups remembered. Names and weights come from untrusted files, so past this the
/// lookups, faces and outlines are all cleared.
const MAX_LOOKUPS: usize = 256;

/// Maximum characters whose system font is remembered; past this they are all forgotten.
const MAX_SYSTEM_CHARS: usize = 1024;

#[derive(Default)]
struct Inner {
    /// Each (source, weight, italic) asked for and its index into `faces`; `None` if not found.
    ///
    /// Few are in use, so a linear search beats hashing a lowercased name.
    lookup: Vec<(Source, u16, bool, Option<usize>)>,
    faces: Vec<OutlineFace>,
    /// (face, glyph) to outline; `None` if unreadable.
    glyphs: HashMap<(usize, u16), Option<OutlineGlyph>>,
    /// Estimated size of `glyphs`.
    bytes: usize,
    /// The platform's fonts for characters the requested ones lack; listed on first use.
    fallbacks: Option<Vec<FontFile>>,
    /// The font the system picks for each character asked for that no other font has.
    system: HashMap<char, Option<FontFile>>,
}

impl Default for OutlineFonts {
    fn default() -> Self {
        Self::new()
    }
}

impl OutlineFonts {
    /// Creates an empty registry.
    ///
    /// # Examples
    ///
    /// ```
    /// let fonts = fui_render::OutlineFonts::new();
    /// # let _ = fonts;
    /// ```
    pub fn new() -> OutlineFonts {
        OutlineFonts {
            inner: Mutex::new(Inner::default()),
        }
    }

    /// Returns the outline of `c` in `font`, or `None` if no font has it.
    ///
    /// Takes the first of the fonts, then of the platform's fallbacks, then the font the system
    /// picks for the character, that has the character and a readable outline. The weight comes
    /// from the font's own weights: its weight axis, or the nearest font of its family. Strokes
    /// are not widened where it has none.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontSpec, GenericFamily, OutlineFont, OutlineFonts};
    ///
    /// let fonts = OutlineFonts::new();
    /// let mono = [FontSpec::Generic(GenericFamily::Monospace)];
    /// let regular = fonts.glyph(OutlineFont::new(&mono), 'x');
    /// let bold_italic = fonts.glyph(OutlineFont::new(&mono).bold().italic(), 'x');
    /// # let _ = (regular, bold_italic);
    /// ```
    pub fn glyph(&self, font: OutlineFont<'_>, c: char) -> Option<OutlineGlyph> {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        inner.first(font, Some(c), |inner, index| {
            let id = inner.faces[index].face.glyph(c);
            // A font with the character but an unreadable outline yields to the next.
            (id != 0).then(|| inner.outline(index, id)).flatten()
        })
    }

    /// Returns the vertical metrics of the first font of `font` that opens.
    ///
    /// Without one: ascent 0.8, descent 0.2 and x-height 0.5, near common Latin fonts.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontSpec, OutlineFont, OutlineFonts};
    ///
    /// let fonts = OutlineFonts::new();
    /// let missing = [FontSpec::Name("no such family".into())];
    /// let metrics = fonts.metrics(OutlineFont::new(&missing));
    /// assert!(metrics.ascent > 0.0 && metrics.x_height > 0.0);
    /// ```
    pub fn metrics(&self, font: OutlineFont<'_>) -> OutlineMetrics {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let found = inner.first(font, None, |inner, index| {
            let face = &inner.faces[index].face;
            let (m, upem) = (face.font().metrics(), face.units_per_em());
            let line = m.h_line().unwrap_or_default();
            let x_height = m.x_height.map(|h| h.to_f32()).filter(|&h| h > 0.0);
            Some(OutlineMetrics {
                ascent: line.ascender.to_f32() / upem,
                descent: -line.descender.to_f32() / upem,
                x_height: x_height.map_or(0.5, |h| h / upem),
            })
        });
        found.unwrap_or(OutlineMetrics {
            ascent: 0.8,
            descent: 0.2,
            x_height: 0.5,
        })
    }
}

#[cfg(test)]
mod tests;
