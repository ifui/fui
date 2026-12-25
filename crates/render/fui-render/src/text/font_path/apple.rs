//! CoreText 字体包装（Apple 平台，仅 macOS/iOS 等 Apple 目标编译）。

use objc2_core_foundation::{CFArray, CFRange, CFRetained, CFString, CFURL};
use objc2_core_text::{
    CTFont, CTFontDescriptor, CTFontManagerCopyAvailableFontFamilyNames, CTFontSymbolicTraits,
    kCTFontNameAttribute, kCTFontURLAttribute,
};

use super::{FaceMatch, FontFile};

/// Asks for the style within an existing family; without both bold and italic, tries bold
/// alone, then italic alone.
pub(super) fn resolve_face(family: &str, bold: bool, italic: bool) -> Option<FaceMatch> {
    let matched = lookup(family)?;
    // SAFETY: `matched` is a valid descriptor alive during the call; a null matrix, which is
    // accepted, means identity.
    let base = unsafe { CTFont::with_font_descriptor(&matched, 13.0, std::ptr::null()) };
    let want = |b: bool, i: bool| {
        let mut traits = CTFontSymbolicTraits::empty();
        if b {
            traits |= CTFontSymbolicTraits::TraitBold;
        }
        if i {
            traits |= CTFontSymbolicTraits::TraitItalic;
        }
        traits
    };
    let mut font = base.clone();
    for (b, i) in [(bold, italic), (bold, false), (false, italic)] {
        let traits = want(b, i);
        if traits.is_empty() {
            continue;
        }
        // SAFETY: `base` is a valid font alive during the call and a null matrix means
        // identity. A missing style yields `None`, checked before use.
        let styled =
            unsafe { base.copy_with_symbolic_traits(0.0, std::ptr::null(), traits, traits) };
        if let Some(styled) = styled {
            font = styled;
            break;
        }
    }
    // SAFETY: read-only query on `font`, alive for this function.
    let traits = unsafe { font.symbolic_traits() };
    // SAFETY: read-only query on `font`; the caller owns the returned descriptor.
    let descriptor = unsafe { font.font_descriptor() };
    Some(FaceMatch {
        file: font_file(&descriptor)?,
        bold: traits.contains(CTFontSymbolicTraits::TraitBold),
        italic: traits.contains(CTFontSymbolicTraits::TraitItalic),
    })
}

/// Returns installed family names from CoreText, possibly localized.
pub(in crate::text) fn families() -> Vec<String> {
    // SAFETY: no preconditions; the caller owns the returned array, documented to hold only
    // `CFString`s, so it may be used as `CFArray<CFString>`.
    let names: CFRetained<CFArray<CFString>> =
        unsafe { CFRetained::cast_unchecked(CTFontManagerCopyAvailableFontFamilyNames()) };
    names.iter().map(|name| name.to_string()).collect()
}

pub(super) fn resolve(name: &str) -> Option<FontFile> {
    lookup(name).and_then(|descriptor| font_file(&descriptor))
}

/// Returns the font CoreText substitutes for `c`: its cascade over every installed font.
///
/// A character nothing covers yields the last resort font, which has no file.
pub(super) fn for_char(c: char) -> Option<FontFile> {
    let base = lookup("Helvetica")?;
    // SAFETY: `base` is a valid descriptor alive during the call; a null matrix, which is
    // accepted, means identity.
    let base = unsafe { CTFont::with_font_descriptor(&base, 13.0, std::ptr::null()) };
    let mut units = [0u16; 2];
    let text = CFString::from_str(c.encode_utf8(&mut [0; 4]));
    let range = CFRange {
        location: 0,
        length: c.encode_utf16(&mut units).len() as isize,
    };
    // SAFETY: `base` and `text` are valid and alive during the call, and `range` lies
    // within `text`, which holds exactly the UTF-16 units of `c`.
    let font = unsafe { base.for_string(&text, range) };
    // SAFETY: read-only query on `font`; the caller owns the returned descriptor.
    let descriptor = unsafe { font.font_descriptor() };
    font_file(&descriptor)
}

/// Returns the descriptor CoreText picks for a family (regular face), PostScript or localized
/// name.
///
/// Matches descriptors because `CTFontCreateWithName` silently substitutes Helvetica.
/// Reserved names starting with `.` count as missing.
fn lookup(name: &str) -> Option<CFRetained<CTFontDescriptor>> {
    if name.is_empty() || name.starts_with('.') {
        return None;
    }
    let requested = CFString::from_str(name);
    // SAFETY: `requested` is a valid `CFString` alive during the call; size 0, which is
    // accepted, leaves the size attribute unset.
    let descriptor = unsafe { CTFontDescriptor::with_name_and_size(&requested, 0.0) };
    // SAFETY: `descriptor` is valid, and null is accepted for no mandatory attributes.
    unsafe { descriptor.matching_font_descriptor(None) }
}

/// Returns `None` if the file or either attribute is missing.
fn font_file(descriptor: &CTFontDescriptor) -> Option<FontFile> {
    // SAFETY: read-only query on a live `descriptor`; a missing attribute yields `None`.
    let url = unsafe { descriptor.attribute(kCTFontURLAttribute) }?;
    // The URL's path is percent-encoded, so take the file system path.
    let path = url.downcast::<CFURL>().ok()?.to_file_path()?;
    // SAFETY: read-only query on a live `descriptor`; a missing attribute yields `None`, and
    // the owned `CFType` is converted to `CFString` immediately.
    let postscript = unsafe { descriptor.attribute(kCTFontNameAttribute) }
        .and_then(|name| name.downcast::<CFString>().ok())
        .map(|name| name.to_string());
    path.is_file().then_some(FontFile {
        path,
        postscript,
        index: None,
    })
}
