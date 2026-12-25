//! libfontconfig 的底层 C 调用：补齐安全 API 缺失、UTF-8 限制或行为有误之处。

use std::ffi::{CStr, CString, c_char, c_int};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr::{self, NonNull};

use ::fontconfig::{FC_FAMILY, FC_FILE, FC_POSTSCRIPT_NAME, Fontconfig, Pattern};
use fontconfig_sys as sys;
use fontconfig_sys::constants::FC_CHARSET;
use fontconfig_sys::statics::{LIB, LIB_RESULT};

use crate::text::font_path::FontFile;

/// Parses fontconfig pattern syntax.
pub(super) fn parse<'a>(config: &'a Fontconfig, pattern: &str) -> Option<Pattern<'a>> {
    if LIB_RESULT.is_err() {
        return None;
    }
    let pattern = CString::new(pattern).ok()?;
    // SAFETY: the library is loaded, `pattern` is NUL-terminated and the result is
    // null-checked.
    let raw = unsafe { (LIB.FcNameParse)(pattern.as_ptr().cast::<u8>()) };
    let raw = NonNull::new(raw)?;
    // SAFETY: `FcNameParse` returns a new pattern owned here; `raw` is not used again.
    Some(unsafe { adopt(config, raw) })
}

/// Substitutes configuration and defaults, then returns the best match.
///
/// Calls `FcFontMatch` because `Pattern::font_match` adds a reference, leaking the result.
pub(super) fn font_match<'a>(
    config: &'a Fontconfig,
    pattern: &mut Pattern<'_>,
) -> Option<Pattern<'a>> {
    if LIB_RESULT.is_err() {
        return None;
    }
    pattern.config_substitute().ok()?;
    pattern.default_substitute();
    let mut result = sys::FcResultNoMatch;
    // SAFETY: the library is loaded, `pattern` is valid, a null config means the current one
    // and `result` is a writable local. The return value is null-checked.
    let raw = unsafe { (LIB.FcFontMatch)(ptr::null_mut(), pattern.as_mut_ptr(), &mut result) };
    let raw = NonNull::new(raw)?;
    // SAFETY: `FcFontMatch` returns a new pattern owned here; `raw` is not used again.
    Some(unsafe { adopt(config, raw) })
}

/// Substitutes configuration and defaults, then returns the first `limit` sorted fonts, trimmed
/// to those adding characters.
///
/// Calls `FcFontSort` because `Pattern::sort_fonts` passes `UnicodeCoverage` as `FcBool`,
/// inverting `Trim` and `NoTrim`.
pub(super) fn sort(config: &Fontconfig, pattern: &mut Pattern<'_>, limit: usize) -> Vec<FontFile> {
    if LIB_RESULT.is_err() {
        return Vec::new();
    }
    if pattern.config_substitute().is_err() {
        return Vec::new();
    }
    pattern.default_substitute();
    let mut result = sys::FcResultNoMatch;
    // SAFETY: the library is loaded and `pattern` valid; null config means the current one,
    // no charset is collected and `result` is writable. The return value is null-checked.
    let set = unsafe {
        (LIB.FcFontSort)(
            ptr::null_mut(),
            pattern.as_mut_ptr(),
            1,
            ptr::null_mut(),
            &mut result,
        )
    };
    let Some(set) = NonNull::new(set) else {
        return Vec::new();
    };
    // SAFETY: the new set's `fonts` holds `nfont` valid patterns until it is destroyed below.
    let fonts = unsafe {
        let set = set.as_ref();
        let count = usize::try_from(set.nfont).unwrap_or(0);
        match set.fonts.is_null() {
            true => &[][..],
            false => std::slice::from_raw_parts(set.fonts, count),
        }
    };
    let files = (fonts.iter().take(limit))
        .filter_map(|&raw| {
            // SAFETY: `raw` is a valid pattern in the set; `from_pattern` adds a reference that
            // `Pattern` releases on drop, and the set keeps its own.
            let pattern = unsafe { Pattern::from_pattern(config, raw) };
            file(&pattern)
        })
        .collect();
    // SAFETY: `FcFontSort` created the set; destroyed once here, `fonts` unused afterwards.
    unsafe { (LIB.FcFontSetDestroy)(set.as_ptr()) };
    files
}

/// Hands a new pattern from C to [`Pattern`], which then holds exactly one reference.
///
/// # Safety
///
/// libfontconfig is loaded; `raw` is valid, the caller owns one reference and does not use
/// `raw` afterwards.
unsafe fn adopt(config: &Fontconfig, raw: NonNull<sys::FcPattern>) -> Pattern<'_> {
    // SAFETY: the caller guarantees `raw` is valid; `from_pattern` adds a reference.
    let pattern = unsafe { Pattern::from_pattern(config, raw.as_ptr()) };
    // SAFETY: `raw` is still valid; this releases the caller's reference, leaving `pattern`'s.
    unsafe { (LIB.FcPatternDestroy)(raw.as_ptr()) };
    pattern
}

/// Returns the font path, keeping non-UTF-8 bytes; `None` if the file is missing.
pub(super) fn path(pattern: &Pattern<'_>) -> Option<PathBuf> {
    let path = string(pattern, FC_FILE, 0)?;
    let path = PathBuf::from(std::ffi::OsStr::from_bytes(path.to_bytes()));
    path.is_file().then_some(path)
}

pub(super) fn families(pattern: &Pattern<'_>) -> Vec<String> {
    let mut families = Vec::new();
    for index in 0.. {
        let Some(family) = string(pattern, FC_FAMILY, index) else {
            break;
        };
        families.push(family.to_string_lossy().into_owned());
    }
    families
}

/// Returns the pattern's font; only collection files keep the index.
///
/// `FC_INDEX` gives the collection index in its low 16 bits (high bits: named instance).
pub(super) fn file(pattern: &Pattern<'_>) -> Option<FontFile> {
    let path = path(pattern)?;
    let postscript = pattern
        .get_string(FC_POSTSCRIPT_NAME)
        .ok()
        .filter(|name| !name.is_empty())
        .map(str::to_owned);
    let collection = path
        .extension()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ttc") || ext.eq_ignore_ascii_case("otc"));
    let index = pattern.face_index().ok().and_then(|index| u32::try_from(index & 0xFFFF).ok());
    Some(FontFile {
        path,
        postscript,
        index: collection.then_some(index).flatten(),
    })
}

/// Requires `c` in `pattern`, sorts, and returns the first of `limit` results containing it.
pub(super) fn sort_for_char(
    config: &Fontconfig,
    pattern: &mut Pattern<'_>,
    c: char,
    limit: usize,
) -> Option<FontFile> {
    if LIB_RESULT.is_err() {
        return None;
    }
    // SAFETY: the library is loaded; the new charset is null-checked, and the pattern keeps
    // its own reference when ours is released.
    unsafe {
        let wanted = NonNull::new((LIB.FcCharSetCreate)())?;
        (LIB.FcCharSetAddChar)(wanted.as_ptr(), u32::from(c));
        (LIB.FcPatternAddCharSet)(pattern.as_mut_ptr(), FC_CHARSET.as_ptr(), wanted.as_ptr());
        (LIB.FcCharSetDestroy)(wanted.as_ptr());
    }
    pattern.config_substitute().ok()?;
    pattern.default_substitute();
    let mut result = sys::FcResultNoMatch;
    // SAFETY: as in [`sort`].
    let set = unsafe {
        (LIB.FcFontSort)(
            ptr::null_mut(),
            pattern.as_mut_ptr(),
            1,
            ptr::null_mut(),
            &mut result,
        )
    };
    let set = NonNull::new(set)?;
    // SAFETY: as in [`sort`]: `fonts` holds `nfont` valid patterns until destroyed below.
    let fonts = unsafe {
        let set = set.as_ref();
        let count = usize::try_from(set.nfont).unwrap_or(0);
        match set.fonts.is_null() {
            true => &[][..],
            false => std::slice::from_raw_parts(set.fonts, count),
        }
    };
    let found = fonts.iter().take(limit).find_map(|&raw| {
        let mut charset: *mut sys::FcCharSet = ptr::null_mut();
        // SAFETY: `raw` is valid; `charset` is read only on `FcResultMatch`, when it points to
        // the pattern's charset, valid until the set is destroyed.
        let has = unsafe {
            (LIB.FcPatternGetCharSet)(raw, FC_CHARSET.as_ptr(), 0, &mut charset)
                == sys::FcResultMatch
                && !charset.is_null()
                && (LIB.FcCharSetHasChar)(charset, u32::from(c)) != 0
        };
        if !has {
            return None;
        }
        // SAFETY: as in [`sort`]: the reference added here is released on drop.
        let pattern = unsafe { Pattern::from_pattern(config, raw) };
        file(&pattern)
    });
    // SAFETY: `FcFontSort` created the set; destroyed once here, `fonts` unused afterwards.
    unsafe { (LIB.FcFontSetDestroy)(set.as_ptr()) };
    found
}

pub(super) fn add_double(pattern: &mut Pattern<'_>, name: &CStr, value: f64) -> Option<()> {
    if LIB_RESULT.is_err() {
        return None;
    }
    // SAFETY: the library is loaded, `pattern` is valid and `name` is NUL-terminated.
    let added = unsafe { (LIB.FcPatternAddDouble)(pattern.as_mut_ptr(), name.as_ptr(), value) };
    (added != 0).then_some(())
}

pub(super) fn add_bool(pattern: &mut Pattern<'_>, name: &CStr, value: bool) -> Option<()> {
    if LIB_RESULT.is_err() {
        return None;
    }
    // SAFETY: the library is loaded, `pattern` is valid and `name` is NUL-terminated.
    let added = unsafe {
        (LIB.FcPatternAddBool)(
            pattern.as_mut_ptr(),
            name.as_ptr(),
            sys::FcBool::from(value),
        )
    };
    (added != 0).then_some(())
}

/// The first value of a boolean property; `None` when unset.
pub(super) fn boolean(pattern: &Pattern<'_>, name: &CStr) -> Option<bool> {
    if LIB_RESULT.is_err() {
        return None;
    }
    let mut value: sys::FcBool = 0;
    // SAFETY: the library is loaded, `pattern` is valid, `name` is NUL-terminated and `value`
    // is a writable local.
    let result =
        unsafe { (LIB.FcPatternGetBool)(pattern.as_ptr() as *mut _, name.as_ptr(), 0, &mut value) };
    (result == sys::FcResultMatch).then_some(value != 0)
}

fn string<'a>(pattern: &'a Pattern<'_>, name: &CStr, index: c_int) -> Option<&'a CStr> {
    if LIB_RESULT.is_err() {
        return None;
    }
    let mut value: *mut sys::FcChar8 = ptr::null_mut();
    // SAFETY: `pattern` is valid; `value` is read only on `FcResultMatch`, when it is a
    // NUL-terminated string owned by the pattern and outliving this borrow.
    let result = unsafe {
        (LIB.FcPatternGetString)(pattern.as_ptr() as *mut _, name.as_ptr(), index, &mut value)
    };
    if result != sys::FcResultMatch || value.is_null() {
        return None;
    }
    // SAFETY: as above; the string is NUL-terminated and freed with the pattern.
    Some(unsafe { CStr::from_ptr(value as *const c_char) })
}
