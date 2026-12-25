//! Linux font queries through libfontconfig.
//!
//! The library is loaded at run time; without it every function returns empty and callers use the
//! usual font paths. Queries use the safe API of the `fontconfig` crate, and [`raw`] calls C
//! where that API is missing or wrong.

use std::ffi::CString;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use ::fontconfig::{
    FC_ANTIALIAS, FC_FAMILY, FC_HINT_NONE, FC_HINT_STYLE, FC_HINTING, FC_LCD_FILTER, FC_LCD_LIGHT,
    FC_LCD_NONE, FC_PIXEL_SIZE, FC_RGBA, FC_RGBA_BGR, FC_RGBA_NONE, FC_RGBA_RGB, FC_RGBA_VBGR,
    FC_RGBA_VRGB, FC_SLANT, FC_SLANT_ITALIC, FC_SLANT_OBLIQUE, FC_SLANT_ROMAN, FC_WEIGHT,
    FC_WEIGHT_BOLD, Fontconfig, Pattern, list_fonts,
};
use skrifa::Font;
use skrifa::font::attribute::Style;

use super::antialias::{
    DesktopAntialias, DesktopTextSettings, LcdFilter, Rendering, SubpixelOrder,
};
use super::font_list::family_name;
use super::font_path::FontFile;

pub(super) struct Match {
    pub(super) file: FontFile,
    /// All family names of the result, to tell whether the queried name matched.
    families: Vec<String>,
}

/// Maximum fallback candidates, so a missing font does not make us open every one.
const SORTED_FONTS: usize = 64;

/// Maximum results examined for one character.
const CHAR_FONTS: usize = 8;

/// Maximum fonts in a generic family's chain ([`chain`]), the best match included.
///
/// Users configure a few fonts per family and distributions add some more; each is opened only
/// when the fonts before it lack a character.
const CHAIN_FONTS: usize = 8;

/// Maximum wait for [`sorted`], which blocks the interface during a draw.
///
/// On timeout (e.g. a cache rebuild) fixed candidates are used.
const SORT_TIMEOUT: Duration = Duration::from_secs(2);

/// A family name that cannot exist, to tell aliases from substitutions applied to any name.
const PROBE: &str = "fui fontconfig probe 2f6d9a";

/// Generic family names, including accepted old spellings.
const GENERIC: [&str; 13] = [
    "serif",
    "sans-serif",
    "monospace",
    "cursive",
    "fantasy",
    "system-ui",
    "emoji",
    "math",
    "fangsong",
    "sans",
    "sans serif",
    "mono",
    "system ui",
];

/// Returns the initialized fontconfig, or `None` if the library is unavailable.
///
/// The configuration loads once, so a private one needs `FONTCONFIG_FILE` set before the first
/// call; its tests run in a child process (see `test_fonts`).
fn current() -> Option<&'static Fontconfig> {
    static CONFIG: OnceLock<Option<Fontconfig>> = OnceLock::new();
    CONFIG.get_or_init(Fontconfig::new).as_ref()
}

/// Returns the best match for `pattern`, such as `monospace:lang=zh-cn`.
pub(super) fn best(pattern: &str) -> Option<Match> {
    let config = current()?;
    let mut pattern = raw::parse(config, pattern)?;
    Match::from_pattern(&raw::font_match(config, &mut pattern)?)
}

/// Returns up to [`SORTED_FONTS`] fonts for `pattern`, best first, trimmed as by [`covering`].
///
/// Queries on another thread; returns nothing after [`SORT_TIMEOUT`].
pub(super) fn sorted(pattern: &str) -> Vec<FontFile> {
    let pattern = pattern.to_owned();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(sorted_files(&pattern));
    });
    receiver.recv_timeout(SORT_TIMEOUT).unwrap_or_default()
}

fn sorted_files(pattern: &str) -> Vec<FontFile> {
    covering(pattern, SORTED_FONTS)
}

/// Returns the fallback chain of a generic family `pattern`, such as `monospace:lang=zh-cn`: the
/// best match, then the other fonts configured for it, trimmed as by [`covering`], at most
/// [`CHAIN_FONTS`]. Empty without fontconfig or a match.
pub(super) fn chain(pattern: &str) -> Vec<FontFile> {
    covering(pattern, CHAIN_FONTS)
}

/// Returns the first font sorted for `pattern` (such as `sans-serif`) that contains `c`.
pub(super) fn for_char(pattern: &str, c: char) -> Option<FontFile> {
    let config = current()?;
    let mut pattern = raw::parse(config, pattern)?;
    raw::sort_for_char(config, &mut pattern, c, CHAR_FONTS)
}

/// Returns the first `limit` sorted fonts, keeping those that add characters (`FcFontSort` trim).
fn covering(pattern: &str, limit: usize) -> Vec<FontFile> {
    let Some(config) = current() else {
        return Vec::new();
    };
    let Some(mut pattern) = raw::parse(config, pattern) else {
        return Vec::new();
    };
    raw::sort(config, &mut pattern, limit)
}

/// Returns all listed font files, sorted and deduplicated; `None` if unavailable.
pub(super) fn files() -> Option<Vec<PathBuf>> {
    let pattern = Pattern::new(current()?).ok()?;
    let set = list_fonts(&pattern, None).ok()?;
    // An empty set has a null `fonts`; `FontSet::iter` then yields nothing without making a slice.
    let mut paths: Vec<PathBuf> = set.iter().filter_map(|font| raw::path(&font)).collect();
    paths.sort_unstable();
    paths.dedup();
    Some(paths)
}

pub(super) fn available() -> bool {
    current().is_some()
}

/// Looks up a literal family name with the given style.
///
/// Matches only installed families, generic names and configured aliases, not fontconfig's
/// fallback for unknown names.
pub(super) fn lookup(family: &str, bold: bool, italic: bool) -> Option<Match> {
    let family = family.trim();
    if family.is_empty() {
        return None;
    }
    let config = current()?;
    let mut matching = request(config, family, bold, italic)?;
    let found = Match::from_pattern(&raw::font_match(config, &mut matching)?)?;
    if is_generic(family) || names_family(&found.families, family) {
        return Some(found);
    }

    // Substitution inserts alias targets. Generic fallbacks also appear for [`PROBE`], so only
    // rules specific to this name make the lists differ.
    let mut substituted = request(current()?, family, bold, italic)?;
    substituted.config_substitute().ok()?;
    let requested = without_family(raw::families(&substituted), family);
    let mut probe = request(current()?, PROBE, bold, italic)?;
    probe.config_substitute().ok()?;
    let probe = without_family(raw::families(&probe), PROBE);
    let added = families_added(&requested, &probe);
    let installed =
        added.iter().any(|name| is_generic(name) || names_family(&found.families, name));
    (!added.is_empty() && installed).then_some(found)
}

/// Returns fontconfig's settings for drawing `font` at `pixel_size` physical pixels: those its
/// rules give the font matching its family, weight and slant at that size.
///
/// The `desktop` settings go into the query first. Configurations append their defaults, which
/// so come after them, while rules that assign values still override them.
pub(crate) fn rendering(
    font: &Font,
    pixel_size: f32,
    desktop: DesktopTextSettings,
) -> Option<Rendering> {
    let config = current()?;
    let attributes = font.default_attributes();
    let slant = match attributes.style {
        Style::Normal => FC_SLANT_ROMAN,
        Style::Italic => FC_SLANT_ITALIC,
        Style::Oblique(_) => FC_SLANT_OBLIQUE,
    };
    let mut pattern = Pattern::new(config).ok()?;
    add_string(&mut pattern, FC_FAMILY, &family_name(font)?)?;
    pattern
        .add_integer(FC_WEIGHT, weight(attributes.weight.value().round() as u16))
        .ok()?;
    pattern.add_integer(FC_SLANT, slant).ok()?;
    raw::add_double(&mut pattern, FC_PIXEL_SIZE, f64::from(pixel_size))?;
    let rgba = match desktop.antialias {
        Some(DesktopAntialias::None) | None => None,
        Some(DesktopAntialias::Grayscale) => Some(FC_RGBA_NONE),
        Some(DesktopAntialias::Subpixel(order)) => Some(match order {
            SubpixelOrder::Rgb => FC_RGBA_RGB,
            SubpixelOrder::Bgr => FC_RGBA_BGR,
            SubpixelOrder::VerticalRgb => FC_RGBA_VRGB,
            SubpixelOrder::VerticalBgr => FC_RGBA_VBGR,
        }),
    };
    if let Some(antialias) = desktop.antialias {
        raw::add_bool(
            &mut pattern,
            FC_ANTIALIAS,
            antialias != DesktopAntialias::None,
        )?;
    }
    if let Some(rgba) = rgba {
        pattern.add_integer(FC_RGBA, rgba).ok()?;
    }
    if let Some(hinting) = desktop.hinting {
        raw::add_bool(&mut pattern, FC_HINTING, hinting)?;
    }
    let found = raw::font_match(config, &mut pattern)?;
    Some(rendering_of(
        raw::boolean(&found, FC_ANTIALIAS),
        raw::boolean(&found, FC_HINTING),
        found.get_int(FC_HINT_STYLE).ok(),
        found.get_int(FC_RGBA).ok(),
        found.get_int(FC_LCD_FILTER).ok(),
    ))
}

/// Maps fontconfig's `antialias`, `hinting`, `hintstyle`, `rgba` and `lcdfilter`, each `None`
/// when unset, to settings.
fn rendering_of(
    antialias: Option<bool>,
    hinting: Option<bool>,
    hint_style: Option<i32>,
    rgba: Option<i32>,
    lcd_filter: Option<i32>,
) -> Rendering {
    let subpixel = match rgba {
        Some(FC_RGBA_RGB) => Some(SubpixelOrder::Rgb),
        Some(FC_RGBA_BGR) => Some(SubpixelOrder::Bgr),
        Some(FC_RGBA_VRGB) => Some(SubpixelOrder::VerticalRgb),
        Some(FC_RGBA_VBGR) => Some(SubpixelOrder::VerticalBgr),
        _ => None,
    };
    let filter = match lcd_filter {
        Some(FC_LCD_NONE) => LcdFilter::None,
        Some(FC_LCD_LIGHT) => LcdFilter::Light,
        // `lcdlegacy`, an older filter that most rasterizers no longer offer, draws as the default.
        _ => LcdFilter::Default,
    };
    Rendering {
        antialias: antialias.unwrap_or(true),
        // Hinting only moves glyphs vertically, which `hintslight` to `hintfull` all allow.
        hinting: hinting.unwrap_or(true) && hint_style != Some(FC_HINT_NONE),
        subpixel,
        filter,
    }
}

/// Converts an OpenType weight (100–1000) to fontconfig's scale, as `FcWeightFromOpenType` does.
fn weight(opentype: u16) -> i32 {
    // (OpenType, fontconfig) pairs, interpolated between.
    const STEPS: [(i32, i32); 12] = [
        (100, 0),
        (200, 40),
        (300, 50),
        (350, 55),
        (380, 75),
        (400, 80),
        (500, 100),
        (600, 180),
        (700, 200),
        (800, 205),
        (900, 210),
        (1000, 215),
    ];
    let w = i32::from(opentype).clamp(100, 1000);
    let i = STEPS.iter().position(|&(ot, _)| ot >= w).unwrap_or(STEPS.len() - 1);
    if i == 0 || STEPS[i].0 == w {
        return STEPS[i].1;
    }
    let ((a, fa), (b, fb)) = (STEPS[i - 1], STEPS[i]);
    fa + (fb - fa) * (w - a) / (b - a)
}

fn request<'a>(
    config: &'a Fontconfig,
    family: &str,
    bold: bool,
    italic: bool,
) -> Option<Pattern<'a>> {
    let mut pattern = Pattern::new(config).ok()?;
    add_string(&mut pattern, FC_FAMILY, family)?;
    if bold {
        pattern.add_integer(FC_WEIGHT, FC_WEIGHT_BOLD).ok()?;
    }
    if italic {
        pattern.add_integer(FC_SLANT, FC_SLANT_ITALIC).ok()?;
    }
    Some(pattern)
}

fn add_string(pattern: &mut Pattern<'_>, name: &std::ffi::CStr, value: &str) -> Option<()> {
    let value = CString::new(value).ok()?;
    pattern.add_string(name, &value).ok()
}

impl Match {
    fn from_pattern(pattern: &Pattern<'_>) -> Option<Match> {
        Some(Match {
            file: raw::file(pattern)?,
            families: raw::families(pattern),
        })
    }
}

/// Returns whether `found` contains `family`, ignoring case and whitespace as fontconfig does,
/// but not hyphens or underscores.
fn names_family(found: &[String], family: &str) -> bool {
    let family = family_key(family);
    found.iter().any(|name| family_key(name) == family)
}

fn is_generic(family: &str) -> bool {
    let family = family_key(family);
    GENERIC.iter().any(|generic| family_key(generic) == family)
}

fn family_key(family: &str) -> String {
    family
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

fn without_family(families: Vec<String>, family: &str) -> Vec<String> {
    let family = family_key(family);
    families.into_iter().filter(|name| family_key(name) != family).collect()
}

/// Returns the names `requested` has beyond `probe`, keeping order and multiplicity.
fn families_added(requested: &[String], probe: &[String]) -> Vec<String> {
    let mut remaining = probe.to_vec();
    requested
        .iter()
        .filter(|family| {
            let key = family_key(family);
            match remaining.iter().position(|name| family_key(name) == key) {
                Some(at) => {
                    remaining.remove(at);
                    false
                }
                None => true,
            }
        })
        .cloned()
        .collect()
}

/// Calls the safe API lacks, limits to UTF-8 or gets wrong.
///
/// [`Pattern`] manages new patterns; new font and character sets are destroyed after use.
// `unsafe` is confined to this module's libfontconfig calls.
#[allow(unsafe_code)]
mod raw;

#[cfg(all(test, target_os = "linux"))]
pub(crate) mod test_fonts;

#[cfg(all(test, target_os = "linux"))]
mod tests;
