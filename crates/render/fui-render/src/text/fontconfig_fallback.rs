//! 无 fontconfig 平台（非 Linux）的字体查询占位实现：查询均为空，调用方使用平台字体来源。

use super::font_path::FontFile;

pub(crate) struct Match {
    pub(crate) file: FontFile,
}

pub(crate) fn best(_pattern: &str) -> Option<Match> {
    None
}

pub(crate) fn sorted(_pattern: &str) -> Vec<FontFile> {
    Vec::new()
}

pub(crate) fn chain(_pattern: &str) -> Vec<FontFile> {
    Vec::new()
}

#[cfg_attr(any(target_vendor = "apple", target_os = "windows"), allow(dead_code))]
pub(crate) fn for_char(_pattern: &str, _c: char) -> Option<FontFile> {
    None
}

#[cfg_attr(target_vendor = "apple", allow(dead_code))]
pub(crate) fn files() -> Option<Vec<std::path::PathBuf>> {
    None
}

#[cfg_attr(target_vendor = "apple", allow(dead_code))]
pub(crate) fn available() -> bool {
    false
}

#[cfg_attr(target_vendor = "apple", allow(dead_code))]
pub(crate) fn lookup(_family: &str, _bold: bool, _italic: bool) -> Option<Match> {
    None
}

pub(crate) fn rendering(
    _font: &skrifa::Font,
    _pixel_size: f32,
    _desktop: super::antialias::DesktopTextSettings,
) -> Option<super::antialias::Rendering> {
    None
}
