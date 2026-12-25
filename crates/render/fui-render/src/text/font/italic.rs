//! 斜体候选的查找与斜体槽位的派生。

use super::*;

impl Fonts {
    /// Returns the slot for the own italic of the font in `slot`, unmapped unless a family asked
    /// before; `None` when no candidate is found.
    pub(super) fn italic_of(&mut self, slot: u8) -> Option<u8> {
        if let Some(&(italic, _)) = self.italics.iter().find(|(_, upright)| *upright == slot) {
            return Some(italic);
        }
        let Some(Slot::Ready(loaded)) = self.slots.get(slot as usize) else {
            return None;
        };
        let (file, shift) = loaded.origin.clone()?;
        let candidates = italic_candidates(&file, &loaded.face);
        if candidates.is_empty() || self.slots.len() >= usize::from(u8::MAX) {
            return None;
        }
        let italic = self.slots.len() as u8;
        self.slots.push(Slot::Pending(Choices::files(candidates), shift));
        self.italics.push((italic, slot));
        Some(italic)
    }

    /// Maps the italic of `family` on first use and returns whether it has one.
    ///
    /// An italic whose advances differ from the upright ones is dropped, so that characters stay
    /// in their cells; the upright glyphs are slanted instead.
    pub(super) fn load_italic(&mut self, family: usize) -> bool {
        let entry = &self.families[family];
        let (Some(italic), false) = (entry.italic, entry.italic_checked) else {
            return entry.italic.is_some();
        };
        let upright = entry.primary;
        self.ensure_loaded(italic);

        let width = |face: &Face| {
            let advance = face.font().glyph_metrics().h_advance(face.glyph('0').into());
            advance / face.units_per_em()
        };
        let kept = match (self.face(upright), self.face(italic)) {
            (Some(regular), Some(slanted)) => (width(regular) - width(slanted)).abs() <= 0.005,
            _ => false,
        };
        let entry = &mut self.families[family];
        entry.italic_checked = true;
        if !kept {
            entry.italic = None;
            return false;
        }
        self.fill_ascii(family, true);
        true
    }
}

/// Returns the italic candidates of `file`, opened as `face`, by priority.
///
/// Common names next to the file come first, costing only a few `stat` calls:
/// `X-Regular.ttf` to `X-Italic.ttf`, `X[wght].ttf` to `X-Italic[wght].ttf`, `consola.ttf` to
/// `consolai.ttf`, and `Menlo-Regular` to `Menlo-Italic` in a `.ttc` collection. The system is
/// asked by family name only when none exists.
pub(crate) fn italic_candidates(file: &FontFile, face: &Face) -> Vec<FontFile> {
    let mut out = Vec::new();
    let path = &file.path;
    let (Some(stem), Some(ext)) = (
        path.file_stem().and_then(|s| s.to_str()),
        path.extension().and_then(|s| s.to_str()),
    ) else {
        return out;
    };

    if ext.eq_ignore_ascii_case("ttc") {
        let postscript = file.postscript.clone().or_else(|| postscript_name(face.font()));
        if let Some(name) = postscript {
            let base = name.strip_suffix("-Regular").unwrap_or(&name);
            out.push(FontFile {
                path: path.clone(),
                postscript: Some(format!("{base}-Italic")),
                index: None,
            });
        }
    } else {
        let mut names = Vec::new();
        if stem.contains("Regular") {
            names.push(stem.replacen("Regular", "Italic", 1));
        }
        if let Some((name, axes)) = stem.split_once('[') {
            names.push(format!("{name}-Italic[{axes}"));
        }
        for suffix in ["Italic", "-Italic", "-Oblique", "i"] {
            names.push(format!("{stem}{suffix}"));
        }
        out.extend(
            names
                .into_iter()
                .map(|name| path.with_file_name(format!("{name}.{ext}")))
                .filter(|p| p.is_file())
                .map(FontFile::first),
        );
    }

    if out.is_empty()
        && let Some(family) = face::name(face.font(), NameId::FAMILY_NAME)
        && let Some(found) = crate::text::font_path::resolve_face(&family, false, true)
        && found.italic
    {
        out.push(found.file);
    }
    out
}
