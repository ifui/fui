//! 换行排版度量：行框尺寸、段落方向缓存、对齐方式与省略号偏移。

use std::ops::Range;

/// Baseline distance of wrapped lines: 1.5 × `size`, at least `line`.
pub(crate) fn line_advance(line: f32, size: f32) -> f32 {
    (size * 1.5).max(line).round()
}

/// The vertical layout of a text's lines, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LineBox {
    /// Height of a line.
    pub(crate) line: f32,
    /// Distance from one line's top to the next.
    pub(crate) advance: f32,
    /// Height of the glyphs, centered in a line.
    pub(crate) glyphs: f32,
}

impl LineBox {
    /// Lines as tall as the font, with room between wrapped ones; or `line_height` each.
    pub(crate) fn new(m: &fui_render::Metrics, size: f32, line_height: Option<f32>) -> LineBox {
        let glyphs = (m.ascent + m.descent).ceil();
        let (line, advance) = match line_height {
            Some(height) => (height.max(0.0), height.max(0.0)),
            None => (glyphs, line_advance(glyphs, size)),
        };
        LineBox {
            line,
            advance,
            glyphs,
        }
    }

    /// Height of `lines` lines, at least one.
    pub(crate) fn height(&self, lines: usize) -> f32 {
        self.line + self.advance * lines.saturating_sub(1) as f32
    }

    /// Top of the glyphs in a line.
    pub(crate) fn glyph_top(&self) -> f32 {
        (self.line - self.glyphs) / 2.0
    }

    /// How far the glyphs reach past the first and last lines.
    pub(crate) fn overflow(&self) -> f32 {
        (-self.glyph_top()).max(0.0)
    }
}

impl std::hash::Hash for LineBox {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        [self.line, self.advance, self.glyphs].map(f32::to_bits).hash(h);
    }
}

pub(crate) const ELLIPSIS: &str = "…";

/// Direction of the paragraph containing byte `at`.
pub(crate) fn paragraph_dir(text: &str, at: usize) -> fui_render::Direction {
    Paragraphs::new(text).dir(at)
}

/// Caches the last paragraph's direction to avoid rescanning.
pub(crate) struct Paragraphs<'a> {
    text: &'a str,
    last: Option<(Range<usize>, fui_render::Direction)>,
}

impl<'a> Paragraphs<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Paragraphs { text, last: None }
    }

    /// The byte range of the paragraph containing byte `at`.
    pub(crate) fn range(&mut self, at: usize) -> Range<usize> {
        if let Some((range, _)) = &self.last
            && range.start <= at
            && at <= range.end
        {
            return range.clone();
        }
        let text = self.text;
        let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
        let end = text[at..].find('\n').map_or(text.len(), |i| at + i);
        let dir = fui_render::Direction::of(&text[start..end]);
        // The end position belongs to the paragraph too, even an empty one.
        self.last = Some((start..end, dir));
        start..end
    }

    pub(crate) fn dir(&mut self, at: usize) -> fui_render::Direction {
        self.range(at);
        self.last.as_ref().map_or(fui_render::Direction::Ltr, |&(_, dir)| dir)
    }
}

/// The longest paragraph whose rows are drawn in its context: shaped as one line, so that its
/// neighbours resolve their direction across the rows. A longer one draws each row on its own, so
/// that a huge paragraph is not shaped and cached as a single line.
pub(crate) const PARAGRAPH_LIMIT: usize = 4 * 1024;

/// Returns a line's offset within the `free` width. Right-to-left lines start on the right.
pub(crate) fn align_offset(
    align: crate::style::Align,
    free: f32,
    dir: fui_render::Direction,
) -> f32 {
    use crate::style::Align;
    match (align, dir.is_rtl()) {
        (Align::Center, _) => free / 2.0,
        // Other alignments act as start.
        (Align::End, false) => free,
        (Align::End, true) => 0.0,
        (_, true) => free,
        _ => 0.0,
    }
}

/// Offsets of the whole label line and its source text; an RTL ellipsis comes before the text.
///
/// `used` measures the line as drawn, and `marker` is the width of the ellipsis ending it, if any.
/// `used` is not called when the line starts at the left edge.
pub(crate) fn label_offsets(
    align: crate::style::Align,
    width: f32,
    dir: fui_render::Direction,
    used: impl FnOnce() -> f32,
    marker: f32,
) -> (f32, f32) {
    if align == crate::style::Align::Start && !dir.is_rtl() {
        return (0.0, 0.0);
    }
    let left = align_offset(align, (width - (used() + marker)).max(0.0), dir);
    (left, left + if dir.is_rtl() { marker } else { 0.0 })
}
