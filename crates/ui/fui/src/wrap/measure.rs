//! 文本度量：按字节范围测量宽度，按字素截断，并处理全角标点跨接缝时的挤压。

use std::ops::Range;

use unicode_segmentation::{GraphemeCursor, UnicodeSegmentation};

use super::layout::Paragraphs;
use super::line::{glue, units};

/// Measures byte ranges of the text being wrapped, and says where a line must not break.
///
/// A plain `FnMut(&str) -> f32` measures the text of each range on its own.
pub(crate) trait Measure {
    /// Returns the width of `text[range]` on one line.
    fn width(&mut self, text: &str, range: Range<usize>) -> f32;

    /// Returns whether a line must not break before byte `at` of the text.
    fn glued(&self, _at: usize) -> bool {
        false
    }

    /// Whether adjacent ranges must be measured together rather than adding widths at a seam.
    fn whole_line(&self) -> bool {
        false
    }
}

impl<F: FnMut(&str) -> f32> Measure for F {
    fn width(&mut self, text: &str, range: Range<usize>) -> f32 {
        self(&text[range])
    }
}

/// Measures a display label with its font. Tracked text measures the actual candidate line,
/// including gaps across words and the paragraph direction used when drawing it.
pub(crate) struct LabelMeasure<'a> {
    fonts: &'a fui_render::FontSystem,
    font: fui_render::Font,
    paragraphs: Paragraphs<'a>,
}

impl<'a> LabelMeasure<'a> {
    pub(crate) fn new(
        fonts: &'a fui_render::FontSystem,
        font: fui_render::Font,
        text: &'a str,
    ) -> Self {
        Self {
            fonts,
            font,
            paragraphs: Paragraphs::new(text),
        }
    }
}

impl Measure for LabelMeasure<'_> {
    fn width(&mut self, text: &str, range: Range<usize>) -> f32 {
        let slice = &text[range.clone()];
        if self.whole_line() {
            self.fonts.measure_line(self.font, slice, self.paragraphs.dir(range.start))
        } else {
            self.fonts.measure(self.font, slice)
        }
    }

    fn whole_line(&self) -> bool {
        self.font.letter_spacing != 0.0
    }
}

/// Returns the end of the bytes of `text[range]` kept when truncating them to `width`, without
/// trailing spaces.
pub(crate) fn truncate(
    text: &str,
    range: Range<usize>,
    width: f32,
    width_of: &mut impl Measure,
) -> usize {
    if width_of.whole_line() {
        let start = range.start;
        let end = fit_graphemes(text, range, width, width_of);
        return trim_end(text, start..end).end;
    }
    let mut used = 0.0;
    let mut end = range.start;
    let mut prev = None;
    let tabbed = text[range.clone()].contains('\t');
    for (at, g) in text[range.clone()].grapheme_indices(true) {
        let here = range.start + at..range.start + at + g.len();
        used = if tabbed {
            width_of.width(text, range.start..here.end)
        } else {
            let seam = prev.map_or(0.0, |prev| joint(text, prev, here.clone(), width_of));
            used + width_of.width(text, here.clone()) + seam
        };
        if used > width {
            break;
        }
        end = here.end;
        prev = Some(here);
    }
    range.start + text[range.start..end].trim_end_matches(BLANK).len()
}

/// Finds a fitting prefix between ordered candidates. Probe outward first so a narrow line does
/// not shape most of a long paragraph. Only a candidate actually measured to fit is returned.
pub(super) fn fit_boundary(limit: usize, mut fits: impl FnMut(usize) -> bool) -> usize {
    let (mut lo, mut hi) = (0, limit.min(1));
    while lo < hi && fits(hi) {
        lo = hi;
        hi = hi.saturating_mul(2).min(limit);
    }
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if fits(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// Finds a measured prefix ending at a grapheme boundary, without storing every byte offset.
pub(super) fn fit_graphemes(
    text: &str,
    range: Range<usize>,
    width: f32,
    measure: &mut impl Measure,
) -> usize {
    let slice = &text[range.clone()];
    let mut cursor = GraphemeCursor::new(0, slice.len(), true);
    let mut boundary = |mut at: usize| {
        while !slice.is_char_boundary(at) {
            at -= 1;
        }
        cursor.set_cursor(at);
        if cursor.is_boundary(slice, 0) == Ok(true) {
            at
        } else {
            cursor.prev_boundary(slice, 0).ok().flatten().unwrap_or(0)
        }
    };
    let offset = fit_boundary(slice.len(), |at| {
        let end = range.start + boundary(at);
        measure.width(text, trim_end(text, range.start..end)) <= width
    });
    range.start + boundary(offset)
}

/// Returns how much wider (usually negative) `a` and `b` are joined than measured apart.
///
/// Full-width punctuation is squeezed across the seam (see `fui-render`). Measured only when both
/// sides are punctuation it squeezes; otherwise 0.
pub(super) fn joint(
    text: &str,
    a: Range<usize>,
    b: Range<usize>,
    width_of: &mut impl Measure,
) -> f32 {
    let punct = fui_render::squeezable;
    let (Some(p), Some(n)) = (
        text[a.clone()].chars().next_back(),
        text[b.clone()].chars().next(),
    ) else {
        return 0.0;
    };
    if !punct(p) || !punct(n) {
        return 0.0;
    }
    let (from, to) = (a.end - p.len_utf8(), b.start + n.len_utf8());
    let whole = width_of.width(text, from..to);
    whole - width_of.width(text, from..a.end) - width_of.width(text, b.start..to)
}

/// Returns the single-line width (widest paragraph) and minimum width (widest unbreakable part).
/// Leading indent counts with the first word.
pub(crate) fn measure(text: &str, mut width_of: impl Measure) -> (f32, f32) {
    let (mut widest_line, mut widest_unit) = (0.0f32, 0.0f32);
    let whole = width_of.whole_line();
    let mut base = 0;
    for paragraph in text.split('\n') {
        let (mut line, mut indent) = (0.0, Some(0.0));
        let mut prev: Option<Range<usize>> = None;
        let mut units = units(paragraph, base).peekable();
        while let Some(unit) = units.next() {
            let unit = glue(unit, &mut units, &width_of);
            if !whole && let Some(prev) = prev.replace(unit.clone()) {
                line += joint(text, prev, unit.clone(), &mut width_of);
            }
            let trimmed = trim_end(text, unit.clone());
            let full = width_of.width(text, unit.clone());
            let visible = if trimmed == unit {
                full
            } else {
                width_of.width(text, trimmed.clone())
            };
            match indent {
                // Still in the leading spaces.
                Some(lead) if visible == 0.0 => indent = Some(lead + full),
                Some(lead) => {
                    let first = if whole && lead > 0.0 {
                        width_of.width(text, base..trimmed.end)
                    } else {
                        lead + visible
                    };
                    widest_unit = widest_unit.max(first);
                    indent = None;
                }
                None => widest_unit = widest_unit.max(visible),
            }
            line += full;
        }
        if whole || paragraph.contains('\t') {
            line = width_of.width(text, base..base + paragraph.len());
        }
        widest_line = widest_line.max(line);
        base += paragraph.len() + 1;
    }
    (widest_line, widest_unit)
}

/// What a line may end in without counting toward its width.
pub(super) const BLANK: [char; 2] = [' ', '\t'];

/// `range` without its trailing spaces and tabs.
pub(super) fn trim_end(text: &str, range: Range<usize>) -> Range<usize> {
    range.start..range.start + text[range].trim_end_matches(BLANK).len()
}
