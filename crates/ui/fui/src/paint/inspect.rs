//! 调试检查覆盖层：描出焦点节点的外框并显示其 id、角色与边界。

use super::*;

/// Outlines the focused widget and names it by id, role and bounds, over the frame it was drawn
/// in.
pub(crate) fn inspect(ctx: &Context, frame: &mut Frame<'_>) {
    let Some(id) = ctx.focus else {
        return;
    };
    let Some((rect, _)) = ctx.rects_of(id) else {
        return;
    };
    let clip = frame.bounds();
    let rect = rect.intersect(clip);
    if rect.w <= 0.0 || rect.h <= 0.0 {
        return;
    }
    let accent = ctx.theme.accent;
    let width = 1.5;
    for edge in [
        Rect::new(rect.x, rect.y, rect.w, width),
        Rect::new(rect.x, rect.bottom() - width, rect.w, width),
        Rect::new(rect.x, rect.y, width, rect.h),
        Rect::new(rect.right() - width, rect.y, width, rect.h),
    ] {
        frame.rect_clipped(edge, 0.0, accent, clip);
    }
    let role = ctx.role_of(id).map_or_else(|| "unknown".to_owned(), |role| format!("{role:?}"));
    let face = Font::ui(11.0);
    let m = frame.metrics(face);
    let text = format!(
        "{id:?} {role} {:.0}×{:.0} at {:.0},{:.0}",
        rect.w, rect.h, rect.x, rect.y
    );
    let text_width = frame.measure_line(face, &text, Direction::Ltr);
    let height = m.ascent + m.descent;
    let top = (rect.y - height - 4.0).max(clip.y);
    let band = Rect::new(rect.x, top, text_width + 6.0, height + 4.0);
    frame.rect_clipped(band, 3.0, ctx.theme.foreground, clip);
    frame.text_line(
        face,
        (rect.x + 3.0, top + 2.0 + m.ascent),
        &text,
        Direction::Ltr,
        ctx.theme.background,
        clip,
    );
}
