//! Opened fonts: selecting a font in a file, setting its weight, and sharing file contents.
//!
//! A weight shift moves along the `wght` axis, else switches to a sibling file of the family
//! (see [`weight::sibling`]) or, for system-outlined fonts, a named instance (see
//! [`weight::system_instance`]); what the font cannot reach is made up by widening strokes.

use std::fs::{File, Metadata};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::SystemTime;

use skrifa::font::InstanceBuilder;
use skrifa::font::attribute::Style;
use skrifa::raw::FileRef;
use skrifa::raw::TableProvider as _;
use skrifa::raw::types::{F2Dot14, NameId};
use skrifa::{Font, Tag};

use super::weight;
use crate::text::font_path::FontFile;
use crate::text::system_outline::SystemOutlines;

pub(crate) struct Face {
    /// The font at [`Self::coords`]. Faces of the same file share its contents.
    font: Font,
    /// Normalized variation coordinates: those of a named instance, else `wght` pinned to 400
    /// plus the requested shift (some fonts default lower). Empty for static fonts, for system
    /// outlines that are not a named instance, and for faces opened without a pinned weight,
    /// unless the face has an optical-size axis: then one per axis, that one set per size by
    /// [`Self::at`].
    pub(crate) coords: Vec<i16>,
    /// The index of the optical-size axis of a face whose outlines are read here.
    optical_axis: Option<usize>,
    /// The font at other optical sizes, the most recently made last.
    opticals: Mutex<Vec<(i16, Font)>>,
    /// Set when glyphs live only in the `hvgl` table; `None` means they are read here.
    pub(crate) system: Option<SystemOutlines>,
    /// Stroke widening relative to the font size, making up weight the font cannot reach.
    pub(crate) embolden: f32,
    /// Weight units the font itself provides beyond its own weight (axis, sibling or named
    /// instance), without widening; negative when lighter.
    pub(crate) gained: f32,
}

/// Fonts kept per face for other optical sizes; a few sizes are in use at a time.
const OPTICAL_FONTS: usize = 8;

mod methods;
mod select;

pub(crate) use select::*;

/// `font` at the normalized coordinates `coords`.
pub(crate) fn instance(font: &Font, coords: &[i16]) -> Font {
    if coords.iter().all(|&c| c == 0) {
        return font.default_instance();
    }
    let coords = coords.iter().map(|&c| F2Dot14::from_bits(c));
    font.instance_builder().normalized_coords(coords).build()
}

/// The normalized coordinates of the instance `at` builds.
fn coords(at: InstanceBuilder) -> Vec<i16> {
    at.build().normalized_coords().iter().map(|c| c.to_bits()).collect()
}

/// Opens font `index` of `data`, a file or a collection.
pub(crate) fn open_font(data: &Arc<FontData>, index: u32) -> Option<Font> {
    let shared: Arc<dyn AsRef<[u8]> + Send + Sync> = data.clone();
    Font::new(shared, index)
}

/// The number of fonts in `data`: 1 for a file of one font, 0 if it is neither a font nor a
/// collection.
pub(crate) fn font_count(data: &[u8]) -> u32 {
    match FileRef::new(data) {
        Ok(FileRef::Font(_)) => 1,
        Ok(FileRef::Collection(collection)) => collection.len(),
        Err(_) => 0,
    }
}

/// The fonts of `data` with their indices.
pub(crate) fn fonts(data: &Arc<FontData>) -> impl Iterator<Item = (u32, Font)> + '_ {
    let count = font_count(data);
    (0..count).filter_map(|index| Some((index, open_font(data, index)?)))
}

/// The glyph of `c` in `font`; 0 when it lacks it.
pub(crate) fn glyph(font: &Font, c: char) -> u16 {
    font.charmap().map_unicode(c).map_or(0, |glyph| glyph.to_u32() as u16)
}

/// Whether the font at `index` of `data` has the table `tag`.
pub(super) fn has_table(data: &[u8], index: u32, tag: &[u8; 4]) -> bool {
    let font = skrifa::raw::FontRef::from_index(data, index);
    font.is_ok_and(|font| font.table_data(Tag::new(tag)).is_some())
}

/// The name `id` of `font`, in English where it has one.
pub(crate) fn name(font: &Font, id: NameId) -> Option<String> {
    let name = font.names().get(id)?.english_or_first()?;
    Some(name.name().chars().collect())
}

/// Every name `id` of `font`, in each language it is given in.
#[cfg(any(not(target_vendor = "apple"), test))]
pub(crate) fn names(font: &Font, id: NameId) -> Vec<String> {
    let Some(name) = font.names().get(id) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for localized in name.iter() {
        let text: String = localized.name().chars().collect();
        let text = text.trim();
        if !text.is_empty() {
            found.push(text.to_owned());
        }
    }
    found
}

/// The typographic family name of `font`, which groups all weights, else its family name.
pub(crate) fn family(font: &Font) -> Option<String> {
    name(font, NameId::TYPOGRAPHIC_FAMILY_NAME).or_else(|| name(font, NameId::FAMILY_NAME))
}

pub(super) fn weight_range(font: &Font) -> Option<(f32, f32)> {
    let axis = font.axes().get_by_tag(WGHT)?;
    Some((axis.min_value(), axis.max_value()))
}

/// Returns the widening that makes up the part of `wanted` the font did not reach.
fn embolden(wanted: f32, reached: f32) -> f32 {
    (wanted - reached).max(0.0) / BOLD_STEP * crate::text::BOLD_RATIO
}

pub(crate) enum FontData {
    Mapped(memmap2::Mmap),
    /// Unused on Windows, where others cannot modify mapped files.
    #[cfg_attr(not(unix), allow(dead_code))]
    Owned(Vec<u8>),
    /// From [`FontSpec::Bytes`](crate::FontSpec::Bytes).
    BuiltIn(&'static [u8]),
}

impl AsRef<[u8]> for FontData {
    fn as_ref(&self) -> &[u8] {
        self
    }
}

impl std::ops::Deref for FontData {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            FontData::Mapped(map) => map,
            FontData::Owned(bytes) => bytes,
            FontData::BuiltIn(bytes) => bytes,
        }
    }
}

/// Identity of a font file's contents.
#[derive(PartialEq)]
pub(super) struct Source {
    pub(super) path: PathBuf,
    len: u64,
    modified: Option<SystemTime>,
}

/// Font file contents in use, shared across weights, sizes and windows. Weak; dead entries go on
/// the next load.
pub(super) static LOADED: Mutex<Vec<(Source, Weak<FontData>)>> = Mutex::new(Vec::new());

/// Returns the contents of the font file `path`, or `None` if unreadable.
///
/// An unchanged file already in use yields the same copy. Touching a truncated mapping raises
/// SIGBUS, so Unix maps only files the current user cannot modify (see [`is_modifiable`]) and
/// reads the rest into memory.
pub(crate) fn load(path: &Path) -> Option<Arc<FontData>> {
    if let Some((_, data)) = built_ins().iter().find(|(known, _)| known == path) {
        return Some(Arc::clone(data));
    }
    let file = File::open(path).ok()?;
    let metadata = file.metadata().ok()?;
    let source = Source {
        path: path.to_owned(),
        len: metadata.len(),
        modified: metadata.modified().ok(),
    };
    let lock = || LOADED.lock().unwrap_or_else(PoisonError::into_inner);
    let in_use = |loaded: &[(Source, Weak<FontData>)]| {
        let (_, data) = loaded.iter().find(|(known, _)| *known == source)?;
        data.upgrade()
    };
    if let Some(data) = in_use(&lock()) {
        return Some(data);
    }
    // Read without holding the lock.
    let data = Arc::new(read(&file, &metadata)?);
    let mut loaded = lock();
    loaded.retain(|(_, data)| data.strong_count() > 0);
    // Another thread may have registered the same file.
    if let Some(data) = in_use(&loaded) {
        return Some(data);
    }
    loaded.push((source, Arc::downgrade(&data)));
    Some(data)
}

/// Fonts given as bytes, under the made-up paths that stand for them in a [`FontFile`].
static BUILT_IN: Mutex<Vec<(PathBuf, Arc<FontData>)>> = Mutex::new(Vec::new());

/// Returns the fonts given as bytes so far.
pub(super) fn built_ins() -> Vec<(PathBuf, Arc<FontData>)> {
    BUILT_IN.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Registers `bytes` and returns the [`FontFile`] that [`load`] maps back to them.
pub(crate) fn built_in(bytes: &'static [u8]) -> FontFile {
    // No file can have this path, and equal slices share it.
    let path = PathBuf::from(format!("\0built-in/{:p}/{}", bytes.as_ptr(), bytes.len()));
    let mut fonts = BUILT_IN.lock().unwrap_or_else(PoisonError::into_inner);
    if !fonts.iter().any(|(known, _)| *known == path) {
        fonts.push((path.clone(), Arc::new(FontData::BuiltIn(bytes))));
    }
    FontFile::first(path)
}

fn read(file: &File, metadata: &Metadata) -> Option<FontData> {
    #[cfg(unix)]
    if modifiable(metadata) {
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut &*file, &mut bytes).ok()?;
        return Some(FontData::Owned(bytes));
    }
    #[cfg(not(unix))]
    let _ = metadata;
    map(file).map(FontData::Mapped)
}

/// Group and other write bits (`S_IWGRP | S_IWOTH`).
#[cfg(unix)]
const WRITABLE_BY_OTHERS: u32 = 0o022;

#[cfg(unix)]
// `unsafe_code` is allowed only for `libc::geteuid`.
#[allow(unsafe_code)]
fn modifiable(metadata: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    // SAFETY: `geteuid` takes no arguments, accesses no memory and always succeeds.
    let user = unsafe { libc::geteuid() };
    is_modifiable(metadata.uid(), metadata.mode(), user)
}

/// Returns whether a file may be modified while in use.
///
/// True if the current user owns it, or group or others can write. Files of root or another
/// account count as stable: only an administrator or that account (such as the one that downloads
/// system fonts) can change them. When running as root, non-root files count as modifiable.
#[cfg(unix)]
pub(super) fn is_modifiable(owner: u32, mode: u32, user: u32) -> bool {
    let by_owner = owner != 0 && (owner == user || user == 0);
    by_owner || mode & WRITABLE_BY_OTHERS != 0
}

#[allow(unsafe_code)]
fn map(file: &File) -> Option<memmap2::Mmap> {
    // SAFETY: `file` is a valid handle held by the caller and the mapping is read-only. The
    // contents must not change while mapped: Unix maps only files the current user cannot modify
    // (see `load`), and Windows forbids modifying a mapped file. An administrator or system
    // account truncating it still causes SIGBUS, a limit inherent to memory mapping.
    unsafe { memmap2::Mmap::map(file) }.ok()
}

#[cfg(test)]
mod tests;
