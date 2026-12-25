//! 断行与截断算法：按 Unicode 断点切分不可断单元，处理行首禁则、制表符和超长单元。

use std::iter::Peekable;
use std::ops::Range;

use unicode_segmentation::{GraphemeCursor, UnicodeSegmentation};

use super::breaks;
use super::measure::{BLANK, Measure, fit_boundary, fit_graphemes, joint, trim_end, truncate};

/// Characters that may not begin a line: closing brackets and quotes, the punctuation that follows
/// what it closes, small kana and marks that sit on the character before them.
fn no_break_before(c: char) -> bool {
    matches!(c,
        ')' | ']' | '}' | '\u{00BB}' | '\u{203A}' | '\u{2019}' | '\u{201D}'
        | '\u{3001}'..='\u{3002}' | '\u{3005}'                              // 、。々
        | '\u{3009}' | '\u{300B}' | '\u{300D}' | '\u{300F}' | '\u{3011}'    // 〉》」』】
        | '\u{3015}' | '\u{3017}' | '\u{3019}' | '\u{301B}'                 // 〕〗〙〛
        | '\u{301C}' | '\u{301E}'..='\u{301F}'                              // 〜〞〟
        | '\u{3041}' | '\u{3043}' | '\u{3045}' | '\u{3047}' | '\u{3049}'    // ぁぃぅぇぉ
        | '\u{3063}' | '\u{3083}' | '\u{3085}' | '\u{3087}' | '\u{308E}'    // っゃゅょゎ
        | '\u{3095}'..='\u{3096}' | '\u{309B}'..='\u{309E}'                 // ゕゖ゛゜ゝゞ
        | '\u{30A1}' | '\u{30A3}' | '\u{30A5}' | '\u{30A7}' | '\u{30A9}'    // ァィゥェォ
        | '\u{30C3}' | '\u{30E3}' | '\u{30E5}' | '\u{30E7}' | '\u{30EE}'    // ッャュョヮ
        | '\u{30F5}'..='\u{30F6}' | '\u{30FB}'..='\u{30FC}'                 // ヵヶ・ー
        | '\u{30FD}'..='\u{30FE}'                                           // ヽヾ
        | '\u{FF01}' | '\u{FF09}' | '\u{FF0C}'..='\u{FF0E}'                 // ！），．
        | '\u{FF1A}'..='\u{FF1B}' | '\u{FF1F}'                              // ：；？
        | '\u{FF3D}' | '\u{FF5D}'                                           // ］｝
        | '\u{FF61}' | '\u{FF63}'..='\u{FF65}'                              // ｡｣､･
    )
}

/// The end of the first grapheme of `range` that shows ink, if one does.
fn first_ink(text: &str, range: Range<usize>) -> Option<usize> {
    text[range.clone()]
        .grapheme_indices(true)
        .find(|(_, g)| !g.trim().is_empty())
        .map(|(at, g)| range.start + at + g.len())
}

/// Moves a break at `at` back over the marks that may not start a line, so that each stays with
/// the character it closes. It moves no further back than `least`, the end of the line's first
/// visible grapheme, which a line keeps.
fn break_before_marks(text: &str, least: usize, at: usize) -> usize {
    let mut cursor = GraphemeCursor::new(at, text.len(), true);
    let mut cut = at;
    while cut > least && text[cut..].chars().next().is_some_and(no_break_before) {
        match cursor.prev_boundary(text, 0) {
            Ok(Some(prev)) if prev >= least => cut = prev,
            _ => break,
        }
    }
    cut
}

/// Extends `unit` over the units after it that `measure` keeps on its line.
pub(super) fn glue(
    mut unit: Range<usize>,
    rest: &mut Peekable<impl Iterator<Item = Range<usize>>>,
    measure: &impl Measure,
) -> Range<usize> {
    while let Some(next) = rest.next_if(|next| measure.glued(next.start)) {
        unit.end = next.end;
    }
    unit
}

/// Passes each line's byte range, without trailing spaces or `\n`, to `line`.
///
/// Returns the line count, at least 1. Leading indent stays with the first visible character.
pub(crate) fn break_lines(
    text: &str,
    width: f32,
    mut width_of: impl Measure,
    line: impl FnMut(Range<usize>),
) -> usize {
    wrap_lines(text, width, &mut width_of, true, usize::MAX, line)
}

/// As [`break_lines`], but passing at most `max` lines. When visible text follows the last one, it
/// is cut to leave `room` for an ellipsis, as [`truncate`] cuts, and this returns true.
pub(crate) fn clamp_lines(
    text: &str,
    width: f32,
    max: usize,
    room: f32,
    mut width_of: impl Measure,
    mut line: impl FnMut(Range<usize>),
) -> bool {
    let mut last = None;
    wrap_lines(text, width, &mut width_of, true, max, |r| {
        if let Some(before) = last.replace(r) {
            line(before);
        }
    });
    let last = last.unwrap_or(0..0);
    if text[last.end..].trim().is_empty() {
        line(last);
        return false;
    }
    // The rest of its paragraph, cut to fit with the ellipsis.
    let end = text[last.start..].find('\n').map_or(text.len(), |n| last.start + n);
    let cut = truncate(text, last.start..end, width - room, &mut width_of);
    line(last.start..cut);
    true
}

/// As [`break_lines`], but keeping each line's trailing spaces, which still do not count toward its
/// width, so that the caret, a selection and input method text can sit among or after them.
pub(super) fn break_editable_lines(
    text: &str,
    width: f32,
    mut width_of: impl Measure,
    line: impl FnMut(Range<usize>),
) -> usize {
    wrap_lines(text, width, &mut width_of, false, usize::MAX, line)
}

/// Wraps one tracked paragraph by measuring candidates as they will be drawn.
pub(super) fn wrap_tracked(
    text: &str,
    range: Range<usize>,
    width: f32,
    measure: &mut impl Measure,
    ends: &mut Vec<usize>,
    emit: &mut impl FnMut(Range<usize>) -> bool,
) -> bool {
    if measure.width(text, trim_end(text, range.clone())) <= width {
        return emit(range);
    }
    ends.clear();
    ends.extend(units(&text[range.clone()], range.start).map(|unit| unit.end));
    let mut start = range.start;
    while start < range.end {
        let next = ends.partition_point(|&end| end <= start);
        let candidates = &ends[next..];
        // Indent belongs to the first visible unit, never on a row of its own.
        let blanks = candidates.partition_point(|&end| trim_end(text, start..end).is_empty());
        let candidates = &candidates[blanks..];
        let count = fit_boundary(candidates.len(), |i| {
            measure.width(text, trim_end(text, start..candidates[i - 1])) <= width
        });
        let next = if count > 0 {
            candidates[count - 1]
        } else {
            let first = candidates.first().copied().unwrap_or(range.end);
            let fit = fit_graphemes(text, start..first, width, measure);
            let visible = text[start..first].trim_start_matches(BLANK);
            let ink = visible.graphemes(true).next().map_or(0, str::len);
            // A row keeps one visible grapheme, the first, and the indent before it.
            let least = first - visible.len() + ink;
            let keep = fit.max(least);
            let next = first - text[keep..first].trim_start_matches(BLANK).len();
            // A mark that may not start a row moves the row's end back with what it closes.
            break_before_marks(text, least, next)
        };
        if emit(start..next) {
            return true;
        }
        start = next;
    }
    false
}

/// Stops after `max` lines.
fn wrap_lines(
    text: &str,
    width: f32,
    width_of: &mut impl Measure,
    trim: bool,
    max: usize,
    mut line: impl FnMut(Range<usize>),
) -> usize {
    let mut lines = 0;
    // Returns whether `max` lines are out.
    let mut emit = |r: Range<usize>| {
        line(if trim { trim_end(text, r) } else { r });
        lines += 1;
        lines >= max
    };
    let whole = width_of.whole_line();
    let mut ends = Vec::new();
    let mut base = 0;
    for paragraph in text.split('\n') {
        let end = base + paragraph.len();
        if whole {
            if wrap_tracked(text, base..end, width, width_of, &mut ends, &mut emit) {
                return lines;
            }
            base = end + 1;
            continue;
        }
        // `ink`: the line has visible text. `prev`: its last unit.
        let (mut start, mut used, mut ink) = (base, 0.0f32, false);
        let mut prev: Option<Range<usize>> = None;
        // A tab reaches a stop from the start of its line, so with one, text is not measured unit
        // by unit but from `anchor`, `anchored` from that start: the line's own, or past a tab,
        // where a stop is.
        let tabbed = width.is_finite() && paragraph.contains('\t');
        let (mut anchor, mut anchored) = (base, 0.0f32);
        let mut units = units(paragraph, base).peekable();
        while let Some(unit) = units.next() {
            let unit = glue(unit, &mut units, &*width_of);
            let trimmed = trim_end(text, unit.clone());
            let alone = width_of.width(text, trimmed.clone());
            let mut visible = alone;
            let mut seam = prev
                .replace(unit.clone())
                .map_or(0.0, |prev| joint(text, prev, unit.clone(), width_of));
            if tabbed && !trimmed.is_empty() {
                let end = anchored + width_of.width(text, anchor..trimmed.end);
                (visible, seam) = (end - used, 0.0);
            }
            // Blanks alone, as a tab after another, hang at the end of the line.
            if ink && !trimmed.is_empty() && used + seam + visible > width {
                if emit(start..unit.start) {
                    return lines;
                }
                (start, used, ink, seam, visible) = (unit.start, 0.0, false, 0.0, alone);
                (anchor, anchored) = (start, 0.0);
            }
            if !ink && visible > 0.0 && used + visible > width {
                // Too wide alone: split by grapheme, keeping the indent with the first character.
                for (at, g) in text[unit.clone()].grapheme_indices(true) {
                    let at = unit.start + at;
                    let w = width_of.width(text, at..at + g.len());
                    let visible = !g.trim().is_empty();
                    if ink && visible && used + w > width {
                        // A mark that may not start a line moves the break back with what it
                        // closes, and comes down to the next line with it.
                        let least = first_ink(text, start..at).unwrap_or(at);
                        let cut = break_before_marks(text, least, at);
                        if emit(start..cut) {
                            return lines;
                        }
                        let moved = cut..at;
                        (start, used) = (cut, width_of.width(text, moved.clone()));
                        ink = first_ink(text, moved).is_some();
                    }
                    used += w;
                    ink |= visible;
                }
                (anchor, anchored) = (start, 0.0);
                continue;
            }
            let full = if tabbed {
                anchored + width_of.width(text, anchor..unit.end) - used
            } else if trimmed == unit {
                visible
            } else {
                width_of.width(text, unit.clone())
            };
            used += full + seam;
            ink |= visible > 0.0;
            if tabbed && text[..unit.end].ends_with('\t') {
                (anchor, anchored) = (unit.end, used);
            }
        }
        if emit(start..end) {
            return lines;
        }
        base = end + 1;
    }
    lines
}

/// Byte ranges of the unbreakable units of the paragraph `text`, each with its trailing spaces,
/// offset by `base`.
pub(super) fn units(text: &str, base: usize) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut start = 0;
    breaks::breaks(text).filter(|&at| at > 0).map(move |at| {
        let unit = base + start..base + at;
        start = at;
        unit
    })
}
