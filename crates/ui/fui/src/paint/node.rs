//! 单个节点的绘制：背景、内容（富文本、文本、输入框、勾选、单选、开关、绘图指令、图片、自定义绘制）与内描边。

use super::*;

pub(super) fn paint_node<A: App>(
    ctx: &Context,
    frame: &mut Frame<'_>,
    app: &mut A,
    i: usize,
    rect: Rect,
    clip: Rect,
    decorated: bool,
) {
    let theme = ctx.ink(i);
    let style = &ctx.tree.nodes[i].style;
    let visible = clip.intersect(rect);
    let decorated = decorated && !ctx.paint.based[i];
    let inside = decorated && ring_inside(ctx, i);
    if decorated {
        let drawn = match ctx.elements[i] {
            Content::Rule => rule(rect, frame.scale()),
            _ => rect,
        };
        decorate(frame, style, drawn, clip, inside);
    }

    let inner = ctx.tree.nodes[i].content_in(rect);
    match &ctx.elements[i] {
        Content::Box | Content::Rule => {}
        content @ Content::Rich { pieces, .. } => {
            let parts = crate::rich::Paint {
                theme,
                strings: &ctx.strings,
                runs: &ctx.runs,
                pieces: &ctx.pieces[pieces.start as usize..pieces.end as usize],
            };
            crate::rich::paint(frame, &parts, content, inner, clip);
        }
        Content::Text {
            text,
            font,
            color,
            lines,
            ellipsis,
            metrics,
            align,
            selection,
            ..
        } => {
            let face = *font;
            let whole = &ctx.strings[text.start as usize..text.end as usize];
            let mut paragraphs = crate::wrap::Paragraphs::new(whole);
            // Selection background of the line at byte `a` of `strings`, top left `(x, top)`.
            let selected = (text.start + selection.start, text.start + selection.end);
            let m = frame.metrics(face);
            let line = metrics.line;
            // Draws the line `(a, b)` of `strings` at `top` and `baseline`, ending with an
            // ellipsis if `ends`: at the text's end, so on the left for right-to-left.
            let mut draw = |frame: &mut Frame<'_>, (a, b): (u32, u32), top, baseline, ends| {
                let s = &ctx.strings[a as usize..b as usize];
                let para = paragraphs.range((a - text.start) as usize);
                let para = text.start as usize + para.start..text.start as usize + para.end;
                let dir = paragraphs.dir((a - text.start) as usize);
                // The row as part of its paragraph, when it lies in one and that is short enough:
                // it then keeps the order the rest of the paragraph gives its letters.
                let within = para.start <= a as usize && b as usize <= para.end;
                let row = match within && para.len() <= crate::wrap::PARAGRAPH_LIMIT {
                    true => Some((
                        &ctx.strings[para.clone()],
                        a as usize - para.start..b as usize - para.start,
                    )),
                    false => None,
                };
                let marker = match ends {
                    true => frame.measure(face, crate::wrap::ELLIPSIS),
                    false => 0.0,
                };
                let (left, text_left) = crate::wrap::label_offsets(
                    *align,
                    inner.w,
                    dir,
                    || match row.clone() {
                        Some(row) => frame.measure_row(face, row, dir),
                        None => match (face.letter_spacing != 0.0).then_some(dir) {
                            Some(dir) => frame.measure_line(face, s, dir),
                            None => frame.measure(face, s),
                        },
                    },
                    marker,
                );
                let text_left = inner.x + text_left;
                let ell = crate::wrap::ELLIPSIS;
                if ends && dir.is_rtl() {
                    frame.text(face, (inner.x + left, baseline), ell, *color, clip);
                }
                let (lo, hi) = (selected.0.max(a), selected.1.min(a + s.len() as u32));
                if lo < hi {
                    let (bands, n) = match row.clone() {
                        Some(row) => spans_row(
                            frame,
                            face,
                            row,
                            dir,
                            (lo as usize - para.start)..(hi as usize - para.start),
                        ),
                        None => spans(frame, face, s, dir, (lo - a) as usize..(hi - a) as usize),
                    };
                    for &(x1, x2) in &bands[..n] {
                        let band = Rect::new(text_left + x1, top, x2 - x1, line);
                        frame.rect_clipped(band, 0.0, theme.selection, clip);
                    }
                }
                let end = match row {
                    Some(row) => {
                        frame.text_row(face, (text_left, baseline), row, dir, *color, clip)
                    }
                    None => frame.text_line(face, (text_left, baseline), s, dir, *color, clip),
                };
                if ends && !dir.is_rtl() {
                    frame.text(face, (end, baseline), ell, *color, clip);
                }
            };
            let lines = &ctx.lines[lines.start as usize..lines.end as usize];
            if lines.len() <= 1 {
                let top = inner.y + (inner.h - line) / 2.0;
                let baseline = baseline_of(frame, top, &m, line);
                let first = lines.first().copied().unwrap_or((text.start, text.end));
                draw(frame, first, top, baseline, *ellipsis);
            } else {
                let advance = metrics.advance;
                let mut baseline = baseline_of(frame, inner.y, &m, line);
                let pad = (2.0 * ctx.scale / frame.scale()).max(2.0);
                for (i, &bytes) in lines.iter().enumerate() {
                    let top = inner.y + i as f32 * advance;
                    // A line outside what is redrawn goes without shaping.
                    let row = Rect::new(clip.x, top, clip.w, line);
                    if frame.damaged(row.inset(-pad, -pad)) {
                        draw(
                            frame,
                            bytes,
                            top,
                            baseline,
                            *ellipsis && i + 1 == lines.len(),
                        );
                    }
                    baseline += advance;
                }
            }
        }
        Content::Input {
            text,
            preedit,
            converting,
            selection,
            lines,
            highlights,
            caret_at,
            scroll,
            advance,
            placeholder,
            focused,
            caret,
            size,
            mono,
        } => {
            let area = clip.intersect(inner);
            let face = if *mono {
                Font::mono(*size)
            } else {
                Font::ui(*size)
            };
            let m = frame.metrics(face);
            let line = (m.ascent + m.descent).ceil();
            let color = if *placeholder {
                theme.muted_foreground
            } else {
                theme.foreground
            };
            let strings = &ctx.strings;
            let lines = &ctx.input_lines[lines.start as usize..lines.end as usize];
            let sel = text.start + selection.start..text.start + selection.end;
            let value = &strings[text.start as usize..text.end as usize];
            let mut paragraphs = crate::wrap::Paragraphs::new(value);
            for (i, &(a, b)) in lines.iter().enumerate() {
                let top = inner.y + i as f32 * advance - scroll.1;
                if top + line < area.y || top > area.bottom() {
                    continue;
                }
                let baseline = baseline_of(frame, top, &m, line);
                let s = &strings[a as usize..b as usize];
                let dir = paragraphs.dir((a - text.start) as usize);
                // A line starts where its direction puts it: flush left running left to right,
                // and inset from the left when right to left, as plain text is.
                let left = match dir.is_rtl() {
                    true => {
                        let used = frame.measure_line(face, s, dir);
                        crate::wrap::align_offset(
                            crate::style::Align::Start,
                            (inner.w - used).max(0.0),
                            dir,
                        )
                    }
                    false => 0.0,
                };
                let x0 = inner.x + left - scroll.0;
                let highlights = highlights.start as usize..highlights.end as usize;
                for (range, color) in &ctx.input_highlights[highlights] {
                    let (lo, hi) = (
                        (text.start + range.start).max(a),
                        (text.start + range.end).min(b),
                    );
                    if lo >= hi {
                        continue;
                    }
                    let (bands, n) =
                        spans(frame, face, s, dir, (lo - a) as usize..(hi - a) as usize);
                    for &(x1, x2) in &bands[..n] {
                        let band = Rect::new(x0 + x1, top, x2 - x1, line);
                        frame.rect_clipped(band, 0.0, *color, area);
                    }
                }
                // A selection crossing the line end extends, to include the newline.
                let (lo, hi) = (sel.start.max(a), sel.end.min(b));
                if *focused && !sel.is_empty() && (lo < hi || (sel.start <= b && sel.end > b)) {
                    let range = (lo.min(b) - a) as usize..(hi.max(lo) - a) as usize;
                    let (bands, n) = spans(frame, face, s, dir, range);
                    for &(x1, x2) in &bands[..n] {
                        let band = Rect::new(x0 + x1, top, x2 - x1, line);
                        frame.rect_clipped(band, 0.0, theme.selection, area);
                    }
                    if sel.end > b {
                        let tail = *size * 0.3;
                        let end = x0 + frame.caret_x(face, s, dir, s.len());
                        // The newline follows the line's last character: to its right running
                        // left to right, and to its left running right to left, where it must
                        // stay inside the text area rather than fall past its left edge.
                        let x = match dir.is_rtl() {
                            true => (end - tail).max(inner.x),
                            false => end,
                        };
                        let band = Rect::new(x, top, tail, line);
                        frame.rect_clipped(band, 0.0, theme.selection, area);
                    }
                }
                frame.text_line(face, (x0, baseline), s, dir, color, area);
                // A composition is underlined, the segment being converted more heavily.
                for (range, thickness) in [(preedit, 1.0), (converting, 2.0)] {
                    let (lo, hi) = (
                        (text.start + range.start).max(a),
                        (text.start + range.end).min(b),
                    );
                    if lo >= hi {
                        continue;
                    }
                    let (bands, n) =
                        spans(frame, face, s, dir, (lo - a) as usize..(hi - a) as usize);
                    for &(x1, x2) in &bands[..n] {
                        let underline = Rect::new(x0 + x1, baseline + 2.0, x2 - x1, thickness);
                        let underline = rule(underline, frame.scale());
                        frame.rect_clipped(underline, 0.0, theme.foreground, area);
                    }
                }
            }
            if *caret {
                let y = inner.y + caret_at.1;
                let bar = Rect::new(
                    inner.x + caret_at.0,
                    y + (line - m.ascent - m.descent) / 2.0,
                    1.5,
                    line,
                );
                frame.rect_clipped(rule(bar, frame.scale()), 0.0, theme.accent, area);
            }
        }
        Content::Check {
            checked,
            mixed,
            hover,
        } => check(frame, theme, rect, clip, (*checked, *mixed, *hover)),
        Content::Radio { on, hover } => radio(frame, theme, rect, clip, *on, *hover),
        Content::Switch {
            on,
            hover,
            press,
            thumb,
        } => switch(frame, theme, rect, clip, (*on, *hover, *press), *thumb),
        Content::Drawing { cmds, .. } => {
            let paths = (&ctx.paths, ctx.replay_path);
            for cmd in &ctx.cmds[cmds.start as usize..cmds.end as usize] {
                replay(frame, cmd, &ctx.strings, paths, (rect.x, rect.y), visible);
            }
        }
        Content::Image(bitmap) => {
            // Drawn smaller, the copy averaged to the size.
            let bitmap = ctx.images.get(bitmap, inner, frame.scale()).unwrap_or(bitmap);
            let (w, h) = bitmap.size();
            frame.pixels_scaled(inner, w, h, bitmap.rgba(), visible);
        }
        Content::Custom { key, .. } => {
            let key = *key;
            frame.within_damage(visible, |frame| app.paint(key, frame, rect));
        }
    }
    // Over what the node draws, such as a canvas's own hover fill.
    if inside {
        paint_inset_ring(frame, style, rect, clip);
    }
}
