//! 富文本段落绘制：run 背景与焦点环、选区、按视觉分组绘制字形、下划线与删除线，以及省略号。

use super::*;

/// The parts of a paragraph [`paint`] draws.
pub(crate) struct Paint<'c> {
    pub(crate) theme: &'c Ink,
    pub(crate) strings: &'c str,
    pub(crate) runs: &'c [Run],
    pub(crate) pieces: &'c [Piece],
}

/// Draws a paragraph of runs whose content box is `inner`.
pub(crate) fn paint(
    frame: &mut Frame<'_>,
    p: &Paint<'_>,
    content: &Content,
    inner: Rect,
    clip: Rect,
) {
    let Content::Rich {
        text,
        font,
        color,
        lines,
        selection,
        metrics: lb,
        ellipsis,
        ..
    } = content
    else {
        return;
    };
    let m = frame.metrics(*font);
    let selected = (text.start + selection.start, text.start + selection.end);
    let top = first_top(inner, lines.len(), lb.line);
    let row_top = |row: u32| top + row as f32 * lb.advance;
    let baseline =
        |frame: &Frame<'_>, row: u32| crate::paint::baseline_of(frame, row_top(row), &m, lb.line);
    // Backgrounds and rings of runs cover the glyphs, not the room around them.
    let box_of = |piece: &Piece| {
        let (x0, x1) = piece.span();
        let top = row_top(piece.row) + lb.glyph_top();
        Rect::new(inner.x + x0, top, x1 - x0, lb.glyphs)
    };
    for piece in p.pieces {
        let look = &p.runs[piece.run as usize].look;
        if let Some(bg) = look.background {
            let rect = box_of(piece);
            let r = look.radius.min(rect.h / 2.0);
            // A run broken across lines is square where it breaks.
            let (left, right) = (piece.pads.0 > 0.0, piece.pads.1 > 0.0);
            let (l, rr) = (if left { r } else { 0.0 }, if right { r } else { 0.0 });
            frame.rect_clipped(rect, [l, rr, rr, l], bg, clip);
        }
        let lo = selected.0.max(piece.text.0);
        let hi = selected.1.min(piece.text.1);
        if lo < hi {
            let s = &p.strings[piece.range()];
            let range = (lo - piece.text.0) as usize..(hi - piece.text.0) as usize;
            let (bands, n) = match s {
                "\t" => ([(0.0, piece.w); crate::paint::SPANS], 1),
                _ => crate::paint::spans(frame, look.font, s, piece.dir(), range),
            };
            for &(x1, x2) in &bands[..n] {
                let band = Rect::new(inner.x + piece.x + x1, row_top(piece.row), x2 - x1, lb.line);
                frame.rect_clipped(band, 0.0, p.theme.selection, clip);
            }
        }
    }
    // Neighbouring pieces that were shaped together are drawn together, so that letters joined
    // across a style change keep their joined forms; each is still drawn in its own color.
    let mut i = 0;
    while i < p.pieces.len() {
        let piece = &p.pieces[i];
        let look = &p.runs[piece.run as usize].look;
        let mut end = i + 1;
        while end < p.pieces.len() {
            let prev = &p.pieces[end - 1];
            let next = &p.pieces[end];
            let joins = prev.grouped && next.grouped && next.row == prev.row;
            if !joins {
                break;
            }
            end += 1;
        }
        let group = &p.pieces[i..end];
        let y = baseline(frame, piece.row);
        if group.len() == 1 {
            let s = &p.strings[piece.range()];
            let x = inner.x + piece.x;
            frame.text_line(look.font, (x, y), s, piece.dir(), look.color, clip);
        } else {
            // The group was shaped as one line, so each run shows its own color over its own
            // bytes of it: letters joined across a style change keep their joined forms, and
            // every run is placed exactly where that line puts it.
            let lo = group.iter().map(|q| q.text.0).min().unwrap_or(0);
            let hi = group.iter().map(|q| q.text.1).max().unwrap_or(0);
            let span = &p.strings[lo as usize..hi as usize];
            // In visual order, each range ends at the next drawing origin, even when
            // punctuation shares space across a color change.
            let mut x = inner.x + piece.x;
            for q in group {
                let at = (q.text.0 - lo) as usize..(q.text.1 - lo) as usize;
                let color = p.runs[q.run as usize].look.color;
                x = frame.text_line_in(look.font, (x, y), (span, at), piece.dir(), color, clip);
            }
        }
        i = end;
    }
    for piece in p.pieces {
        let look = &p.runs[piece.run as usize].look;
        let y = baseline(frame, piece.row);
        let x = inner.x + piece.x;
        let rm = frame.metrics(look.font);
        let thickness = (look.font.size / 14.0).max(1.0);
        let scale = frame.scale();
        if look.underline > 0.0 {
            let under = Rect::new(x, y + (rm.descent * 0.4).max(1.0), piece.w, thickness);
            frame.rect_clipped(
                rule(under, scale),
                0.0,
                look.color.alpha(look.color.a * look.underline),
                clip,
            );
        }
        if look.line_through {
            let mid = y - rm.x_height / 2.0 - thickness / 2.0;
            let through = rule(Rect::new(x, mid, piece.w, thickness), scale);
            frame.rect_clipped(through, 0.0, look.color, clip);
        }
    }
    for piece in p.pieces {
        let run = &p.runs[piece.run as usize];
        if run.ring > 0.0 {
            // A link has no padding of its own: leave a little room beside its text.
            let gap = if run.look.pad > 0.0 { 0.0 } else { RING_GAP };
            let rect = box_of(piece).inset(-gap, 0.0);
            let w = crate::style::FOCUS_RING;
            let ring = p.theme.ring.alpha(p.theme.ring.a * run.ring);
            let radius = run.look.radius.min(rect.h / 2.0) + w / 2.0;
            let path = Stroke::rounded_rect(rect.inset(-w / 2.0, -w / 2.0), radius);
            frame.stroke(&path, w, ring, clip);
        }
    }
    if let Some(x) = *ellipsis {
        let y = baseline(frame, lines.len().saturating_sub(1) as u32);
        frame.text(*font, (inner.x + x, y), crate::wrap::ELLIPSIS, *color, clip);
    }
}
