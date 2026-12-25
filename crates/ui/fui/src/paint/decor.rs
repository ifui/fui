//! 装饰绘制：外描边、圆环、边框（实线/虚线/刻度）、悬停与焦点轮廓，以及勾选框、单选框和开关的指示器。

use super::*;

pub(super) fn paint_inset_ring(frame: &mut Frame<'_>, style: &Style, rect: Rect, clip: Rect) {
    if let Some((w, color)) = style.ring {
        let middle = boxed(style, rect, frame.scale()).inset(w / 2.0, w / 2.0);
        let path = Stroke::rounded_rect(middle, style.radius.map(|r| (r - w / 2.0).max(0.0)));
        frame.stroke(&path, w, color, clip);
    }
}

/// Whether node `i` draws its ring inside: where the edge of what it is shown in would cut it, the
/// window's, as around a window button in its corner, or a scroll area's, and there is room for
/// it, which a thin line has not.
pub(super) fn ring_inside(ctx: &Context, i: usize) -> bool {
    let node = &ctx.tree.nodes[i];
    let Some((w, _)) = node.style.ring else {
        return false;
    };
    let window = ctx.tree.nodes[0].rect;
    // What clips its parent's children; a floating node escapes that.
    let shown = match node.parent {
        parent if parent == NONE || node.float.is_some() => window,
        parent => window.intersect(ctx.clips[parent as usize]),
    };
    // Where it is laid out, which drawing may shift while scrolling.
    let t = ctx.tree.transform_of(i);
    let laid = t.rect(node.rect);
    let w = w * t.scale;
    let outer = laid.inset(-w, -w);
    let room = laid.w >= 4.0 * w && laid.h >= 4.0 * w;
    let cut = outer.x < shown.x
        || outer.y < shown.y
        || outer.right() > shown.right()
        || outer.bottom() > shown.bottom();
    room && cut
}

/// Paints the shadow and, unless it goes `inside`, the ring around the box.
pub(super) fn decorate_outer(
    frame: &mut Frame<'_>,
    style: &Style,
    rect: Rect,
    clip: Rect,
    inside: bool,
) {
    let radius = style.radius;
    let opaque = style.background.is_some_and(|c| c.a >= 1.0);
    if let Some(shadow) = style.visible_shadow()
        && let Some(caster) = shadow.caster(rect)
    {
        // Keep the original box clear even if it has no background.
        let covered = Some(frame.covered(rect, radius));
        let radii = shadow.caster_radii(rect, radius);
        frame.within(clip, |f| {
            f.shadow(caster, radii, shadow.blur, 0.0, shadow.color, covered)
        });
    }
    if let Some((w, color)) = style.ring.filter(|_| !inside) {
        let outer = Rect::new(rect.x - w, rect.y - w, rect.w + 2.0 * w, rect.h + 2.0 * w);
        if opaque || radius.max() <= 0.0 {
            // Skipping the box is enough: an opaque fill covers its corners next.
            let covered = frame.covered(rect, radius);
            let around = radius.map(|r| r + w);
            frame.within(clip, |f| f.rect_except(outer, around, color, covered));
        } else {
            // One path, so a translucent ring has no darker seams where its parts meet.
            let middle = rect.inset(-w / 2.0, -w / 2.0);
            let path = Stroke::rounded_rect(middle, radius.map(|r| r + w / 2.0));
            frame.stroke(&path, w, color, clip);
        }
    }
}

/// Paints a border inside `rect` within an active outer rounded clip, leaving the inner rounded
/// area untouched so its inner edge antialiases directly onto the clipped children.
pub(super) fn paint_clipped_border(
    frame: &mut Frame<'_>,
    rect: Rect,
    radius: Corners,
    width: f32,
    color: Color,
    clip: Rect,
) {
    let inner = rect.inset(width, width);
    if inner.w <= 0.0 || inner.h <= 0.0 {
        frame.rect_clipped(rect, 0.0, color, clip);
        return;
    }
    let covered = frame.covered(inner, 0.0);
    frame.within(clip, |f| {
        f.rect_except(rect, 0.0, color, covered);
        f.round_corners(inner, radius.map(|r| (r - width).max(0.0)), color);
    });
}

/// Paints the box's decorations, but its ring if that goes `inside`, over what the node draws.
pub(super) fn decorate(frame: &mut Frame<'_>, style: &Style, rect: Rect, clip: Rect, inside: bool) {
    let radius = style.radius;
    let opaque = style.background.is_some_and(|c| c.a >= 1.0);
    let scale = frame.scale();
    let rect = boxed(style, rect, scale);
    let border = style.border.map(|(w, color)| (line_width(w, scale), color));
    decorate_outer(frame, style, rect, clip, inside);
    let solid = border.filter(|_| style.border_style == BorderStyle::Solid);
    match (solid, style.background) {
        // Opaque: fill with the border color, then inside, so the inner edge antialiases into it.
        (Some((w, border)), Some(bg)) if opaque => {
            frame.rect_clipped(rect, radius, border, clip);
            frame.rect_clipped(rect.inset(w, w), radius.map(|r| (r - w).max(0.0)), bg, clip);
        }
        (Some((w, border)), bg) => {
            if let Some(bg) = bg {
                frame.rect_clipped(rect, radius, bg, clip);
            }
            if radius.max() > 0.0 {
                outline(frame, rect, radius, w, border, clip);
            } else {
                let covered = frame.covered(rect.inset(w, w), 0.0);
                frame.within(clip, |f| f.rect_except(rect, 0.0, border, covered));
            }
        }
        (None, Some(bg)) => frame.rect_clipped(rect, radius, bg, clip),
        (None, None) => {}
    }
    if let Some(gradient) = style.gradient {
        let w = solid_width(style, scale);
        let inner = radius.map(|r| (r - w).max(0.0));
        let (stops, n) = gradient.stops();
        frame.fill_gradient(rect.inset(w, w), inner, gradient.shape, &stops[..n], clip);
    }
    if let Some((w, color)) = border.filter(|_| solid.is_none()) {
        paint_broken_border(frame, rect, radius, (w, color, style.border_style), clip);
    }
}

/// The width of a solid border, which a gradient stays inside; dashes and dots are drawn over it.
pub(super) fn solid_width(style: &Style, scale: f32) -> f32 {
    match (style.border, style.border_style) {
        (Some((w, _)), BorderStyle::Solid) => line_width(w, scale),
        _ => 0.0,
    }
}

/// Draws a dashed or dotted border inside `rect`, its pattern stretched to fit the edges evenly.
pub(super) fn paint_broken_border(
    frame: &mut Frame<'_>,
    rect: Rect,
    radius: Corners,
    (width, color, kind): (f32, Color, BorderStyle),
    clip: Rect,
) {
    let middle = rect.inset(width / 2.0, width / 2.0);
    if width <= 0.0 || middle.w <= 0.0 || middle.h <= 0.0 {
        return;
    }
    let limit = middle.w.min(middle.h) / 2.0;
    let radius = radius.map(|r| (r - width / 2.0).clamp(0.0, limit));
    let arcs: f32 = radius.to_array().iter().sum();
    let length = 2.0 * (middle.w + middle.h) - (2.0 - std::f32::consts::FRAC_PI_2) * arcs;
    let (period, cap) = match kind {
        BorderStyle::Dotted => (2.0 * width, LineCap::Round),
        _ => (6.0 * width, LineCap::Butt),
    };
    // A whole number of periods, so the pattern does not break where the outline starts.
    let period = length / (length / period).round().max(1.0);
    let dashes = match kind {
        BorderStyle::Dotted => [0.0, period],
        _ => [period / 2.0, period / 2.0],
    };
    let style = StrokeStyle::new(width).cap(cap).dash(&dashes, 0.0);
    frame.stroke_rounded(middle, radius, style, color, clip);
}

/// Strokes `width` inside a rounded rect, leaving the inside clear, each pixel once so that a
/// translucent border has no darker seams: the sides between the corners, and in each corner's
/// square an arc, or a square rounded outside where the radius is under `width`. The squares end
/// on whole physical pixels, where the sides start.
fn outline(
    frame: &mut Frame<'_>,
    rect: Rect,
    radius: Corners,
    width: f32,
    color: Color,
    clip: Rect,
) {
    let limit = (rect.w / 2.0).min(rect.h / 2.0);
    if width >= limit {
        return frame.rect_clipped(rect, radius, color, clip);
    }
    let radius = radius.map(|r| r.clamp(0.0, limit));
    let scale = frame.scale();
    // Toward the corner, so that a side takes over before its arc ends.
    let (before, after) = (
        |v: f32| (v * scale).floor() / scale,
        |v: f32| (v * scale).ceil() / scale,
    );
    // A quarter of a physical pixel, so a clip on a pixel edge rounds to it.
    let nudge = 0.25 / scale;
    let (x0, y0, x1, y1) = (rect.x, rect.y, rect.right(), rect.bottom());
    let [tl, tr, br, bl] = radius.to_array();
    let reach = |r: f32| r.max(width);
    let (left, right) = (before(x0 + reach(tl)), after(x1 - reach(tr)));
    let (left_b, right_b) = (before(x0 + reach(bl)), after(x1 - reach(br)));
    let (top, bottom) = (before(y0 + reach(tl)), after(y1 - reach(bl)));
    let (top_r, bottom_r) = (before(y0 + reach(tr)), after(y1 - reach(br)));
    for edge in [
        Rect::new(left, y0, right - left, width),
        Rect::new(left_b, y1 - width, right_b - left_b, width),
        Rect::new(x0, top, width, bottom - top),
        Rect::new(x1 - width, top_r, width, bottom_r - top_r),
    ] {
        frame.rect_clipped(edge, 0.0, color, clip);
    }
    let quarter = std::f32::consts::FRAC_PI_2;
    let out = width + 1.0;
    // Each corner: its radius, the arc's center and start, and its square, reaching outward.
    for (r, (cx, cy), from, (a, b, c, d), corner) in [
        (
            tl,
            (x0 + tl, y0 + tl),
            -2.0 * quarter,
            (x0 - out, y0 - out, left, top),
            0,
        ),
        (
            tr,
            (x1 - tr, y0 + tr),
            -quarter,
            (right, y0 - out, x1 + out, top_r),
            1,
        ),
        (
            br,
            (x1 - br, y1 - br),
            0.0,
            (right_b, bottom_r, x1 + out, y1 + out),
            2,
        ),
        (
            bl,
            (x0 + bl, y1 - bl),
            quarter,
            (x0 - out, bottom, left_b, y1 + out),
            3,
        ),
    ] {
        let square = Rect::new(
            a + nudge,
            b + nudge,
            c - a - 2.0 * nudge,
            d - b - 2.0 * nudge,
        );
        let square = clip.intersect(square);
        if r >= width {
            let arc = Stroke::Arc(cx, cy, r - width / 2.0, from, from + quarter);
            frame.stroke(&[arc], width, color, square);
        } else {
            // All border: the square of the corner, rounded on its outer corner only.
            let mut radii = [0.0; 4];
            radii[corner] = r;
            frame.rect_clipped(rect, radii, color, square);
        }
    }
}

/// The edge of a checkbox or radio: stronger under the pointer, then the accent as it fills.
fn choice_edge(theme: &Ink, on: f32, hover: f32) -> Color {
    let off = theme.border_strong.mix(theme.muted_foreground, 0.5 * hover);
    off.mix(theme.accent.mix(theme.accent_hover, hover), on)
}

/// `checked` (0–1) fades in the fill and mark.
pub(super) fn check(
    frame: &mut Frame<'_>,
    theme: &Ink,
    rect: Rect,
    clip: Rect,
    (checked, mixed, hover): (f32, f32, f32),
) {
    let r = theme.radius_sm;
    frame.rect_clipped(rect, r, choice_edge(theme, checked, hover), clip);
    let fill = theme.accent.mix(theme.accent_hover, hover);
    frame.rect_clipped(
        rect.inset(1.0, 1.0),
        r - 1.0,
        theme.surface.mix(fill, checked),
        clip,
    );
    if checked > 0.0 {
        let (x, y, w, h) = (rect.x, rect.y, rect.w, rect.h);
        let mark = [
            Stroke::Line(x + 0.27 * w, y + 0.52 * h, x + 0.44 * w, y + 0.69 * h),
            Stroke::Line(x + 0.44 * w, y + 0.69 * h, x + 0.74 * w, y + 0.33 * h),
        ];
        let ink = theme.accent_foreground;
        if mixed < 1.0 {
            frame.stroke(&mark, 1.8, ink.alpha(checked * (1.0 - mixed)), clip);
        }
        if mixed > 0.0 {
            let dash = [Stroke::Line(
                x + 0.28 * w,
                y + 0.5 * h,
                x + 0.72 * w,
                y + 0.5 * h,
            )];
            frame.stroke(&dash, 1.8, ink.alpha(checked * mixed), clip);
        }
    }
}

/// `on` (0–1) fades in the fill and dot.
pub(super) fn radio(
    frame: &mut Frame<'_>,
    theme: &Ink,
    rect: Rect,
    clip: Rect,
    on: f32,
    hover: f32,
) {
    let r = rect.h / 2.0;
    frame.rect_clipped(rect, r, choice_edge(theme, on, hover), clip);
    let fill = theme.surface.mix(theme.accent.mix(theme.accent_hover, hover), on);
    frame.rect_clipped(rect.inset(1.0, 1.0), r - 1.0, fill, clip);
    if on > 0.0 {
        let d = rect.h * 0.38 * on;
        let dot = Rect::new(
            rect.x + (rect.w - d) / 2.0,
            rect.y + (rect.h - d) / 2.0,
            d,
            d,
        );
        frame.rect_clipped(dot, d / 2.0, theme.accent_foreground, clip);
    }
}

/// `on` (0–1) moves the knob and blends the track.
pub(super) fn switch(
    frame: &mut Frame<'_>,
    theme: &Ink,
    rect: Rect,
    clip: Rect,
    (on, hover, press): (f32, f32, f32),
    thumb: Color,
) {
    // The track deepens under the pointer.
    let off = theme.border_strong.mix(theme.muted_foreground, 0.3 * hover);
    let track = off.mix(theme.accent.mix(theme.accent_hover, hover), on);
    frame.rect_clipped(rect, rect.h / 2.0, track, clip);
    // Held, the knob stretches along its way, as if about to move.
    let d = rect.h - 4.0;
    let w = d + 4.0 * press;
    let knob = Rect::new(rect.x + 2.0 + on * (rect.w - 4.0 - w), rect.y + 2.0, w, d);
    frame.within(clip, |f| {
        f.shadow(knob, d / 2.0, 2.0, 1.0, Color::hex(0).alpha(0.18), None)
    });
    frame.rect_clipped(knob, d / 2.0, thumb, clip);
}
