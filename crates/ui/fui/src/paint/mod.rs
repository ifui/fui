//! Draws the layout tree in preorder.
//!
//! 绘制入口与遍历调度：按图层预序访问节点，处理裁剪、变换、透明度和圆角裁剪容器，并定义主题着色用的 `Ink`。

mod decor;
mod geometry;
mod inspect;
mod node;
mod replay;

use decor::{
    decorate_outer, paint_broken_border, paint_clipped_border, paint_inset_ring, ring_inside,
    solid_width,
};
use node::paint_node;

use std::hash::{Hash, Hasher};

use fui_render::{
    Color, Corners, Direction, Font, Frame, LineCap, PathList, Rect, Stroke, StrokeStyle,
};

use crate::app::App;
use crate::context::Context;
use crate::element::{Cmd, Content, ReplayPath};
use crate::layout::NONE;
use crate::style::{BorderStyle, Style};
use crate::theme::Theme;
use crate::ui::Shapes;

/// What painting reads from a theme. Everything else is resolved into styles while building, so
/// damage compares these for a node built under a scoped theme.
pub(crate) struct Ink {
    foreground: Color,
    muted_foreground: Color,
    surface: Color,
    border_strong: Color,
    accent: Color,
    accent_hover: Color,
    accent_foreground: Color,
    pub(crate) ring: Color,
    pub(crate) selection: Color,
    radius_sm: f32,
}

impl Ink {
    pub(crate) fn of(theme: &Theme) -> Ink {
        Ink {
            foreground: theme.foreground,
            muted_foreground: theme.muted_foreground,
            surface: theme.surface,
            border_strong: theme.border_strong,
            accent: theme.accent,
            accent_hover: theme.accent_hover,
            accent_foreground: theme.accent_foreground,
            ring: theme.ring,
            selection: theme.selection,
            radius_sm: theme.radius_sm,
        }
    }
}

impl Hash for Ink {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let colors = [
            self.foreground,
            self.muted_foreground,
            self.surface,
            self.border_strong,
            self.accent,
            self.accent_hover,
            self.accent_foreground,
            self.ring,
            self.selection,
        ];
        for c in colors {
            [c.r, c.g, c.b, c.a].map(f32::to_bits).hash(h);
        }
        self.radius_sm.to_bits().hash(h);
    }
}

pub(crate) use geometry::*;
pub(crate) use inspect::inspect;

use decor::{check, decorate, radio, switch};
use replay::replay;

pub(crate) fn paint<A: App>(ctx: &Context, frame: &mut Frame<'_>, app: &mut A) {
    // Base rects go first; the renderer skips them when filling the background.
    if !ctx.paint.base.is_empty() {
        frame.base(&ctx.paint.base);
    }
    // Floating layers stack in declaration order.
    for layer in 0..=ctx.top_layer {
        paint_layer(ctx, frame, app, layer);
    }
}

fn paint_layer<A: App>(ctx: &Context, frame: &mut Frame<'_>, app: &mut A, layer: u16) {
    paint_range(ctx, frame, app, layer, 0, ctx.tree.nodes.len());
}

fn paint_range<A: App>(
    ctx: &Context,
    frame: &mut Frame<'_>,
    app: &mut A,
    layer: u16,
    mut i: usize,
    end: usize,
) {
    while i < end {
        if ctx.layers[i] != layer {
            i += 1;
            continue;
        }
        let node = &ctx.tree.nodes[i];
        let seen = ctx.reach(i, 0.0);
        if seen.w <= 0.0 || seen.h <= 0.0 || ctx.opacities[i] <= 0.0 {
            // An invisible clipping container hides its whole subtree.
            i = if node.style.clip || ctx.opacities[i] <= 0.0 {
                node.end as usize
            } else {
                i + 1
            };
            continue;
        }
        let has_inner = i + 1 < node.end as usize || !matches!(ctx.elements[i], Content::Box);
        let rounded = node.style.clip && node.style.radius.max() > 0.0;
        if rounded && has_inner {
            // Its children are drawn inside its corners, so they are not visited on their own.
            paint_rounded_clip(ctx, frame, app, layer, i);
            i = node.end as usize;
            continue;
        }
        // A partial redraw skips what it cannot reach; the children are visited on their own.
        if !frame.damaged(seen.inset(-2.0, -2.0)) {
            i += 1;
            continue;
        }
        in_place(ctx, frame, i, |frame, rect, clip| {
            paint_node(ctx, frame, app, i, rect, clip, true);
        });
        i += 1;
    }
}

/// Runs `paint` for node `i` at its opacity, where it would be unscrolled, moved by the whole
/// physical pixels its scroll areas move it by, so that it covers the same pixels, moved, and they
/// can be copied. `paint` gets the rect to draw and the clip.
fn in_place(
    ctx: &Context,
    frame: &mut Frame<'_>,
    i: usize,
    paint: impl FnOnce(&mut Frame<'_>, Rect, Rect),
) {
    let run = |frame: &mut Frame<'_>| {
        let rect = ctx.tree.nodes[i].rect;
        let ((x, y), shift) = ctx.tree.drawn[i];
        let t = ctx.tree.transform_of(i);
        if !t.is_identity() {
            let w_scale = frame.scale();
            let eff_scale = w_scale * t.scale;
            let tx_px = t.x * w_scale + shift.0 as f32;
            let ty_px = t.y * w_scale + shift.1 as f32;
            let shift_x = round_half_up(tx_px) as i32;
            let shift_y = round_half_up(ty_px) as i32;
            let rem_x = (tx_px - shift_x as f32) / eff_scale;
            let rem_y = (ty_px - shift_y as f32) / eff_scale;
            let clip = ctx.clips_px[i];
            let (x0, y0, x1, y1) = clip;
            let local_rect = Rect::new(x + rem_x, y + rem_y, rect.w, rect.h);
            let within = Rect::new(
                (x0 - shift_x) as f32 / eff_scale,
                (y0 - shift_y) as f32 / eff_scale,
                (x1 - x0) as f32 / eff_scale,
                (y1 - y0) as f32 / eff_scale,
            );
            return frame.transformed(eff_scale, (shift_x, shift_y), clip, |f| {
                paint(f, local_rect, within)
            });
        }
        if shift == (0, 0) {
            return paint(frame, rect, ctx.clips[i]);
        }
        let clip = ctx.clips_px[i];
        // A custom area draws where the app knows it is, so its pixels are not copied.
        if matches!(ctx.elements[i], Content::Custom { .. }) {
            return frame.shifted((0, 0), clip, |f| paint(f, rect, ctx.clips[i]));
        }
        let s = frame.scale();
        let (x0, y0, x1, y1) = clip;
        let (dx, dy) = shift;
        let unscrolled = Rect::new(x, y, rect.w, rect.h);
        let within = Rect::new(
            (x0 - dx) as f32 / s,
            (y0 - dy) as f32 / s,
            (x1 - x0) as f32 / s,
            (y1 - y0) as f32 / s,
        );
        frame.shifted(shift, clip, |f| paint(f, unscrolled, within));
    };
    match ctx.opacities[i] {
        opacity if opacity < 1.0 => frame.with_opacity(opacity, run),
        _ => run(frame),
    }
}

/// Paints a clipping container with rounded corners and its subtree on `layer`: its shadow and
/// ring around it, then its background square and its children clipped to the corners, then its
/// border over them.
fn paint_rounded_clip<A: App>(
    ctx: &Context,
    frame: &mut Frame<'_>,
    app: &mut A,
    layer: u16,
    i: usize,
) {
    let node = &ctx.tree.nodes[i];
    let style = &node.style;
    let scale = frame.scale();
    let inside = ring_inside(ctx, i);
    if style.has_outset() {
        in_place(ctx, frame, i, |frame, rect, clip| {
            let rect = boxed(style, rect, frame.scale());
            decorate_outer(frame, style, rect, clip, inside)
        });
    }
    let border = style.border.filter(|&(w, c)| w > 0.0 && c.a > 0.0);
    let t = ctx.tree.transform_of(i);
    let (outer, radius, shift) = if t.is_identity() {
        let ((x, y), shift) = ctx.tree.drawn[i];
        let unscrolled = Rect::new(x, y, node.rect.w, node.rect.h);
        (boxed(style, unscrolled, scale), style.radius, shift)
    } else {
        let outer = boxed(style, t.rect(node.rect), scale);
        (outer, style.radius.map(|r| r * t.scale), (0, 0))
    };
    frame.within_rounded(outer, radius, shift, ctx.clips_px[i], |frame| {
        let filled = style.background.is_some() || style.gradient.is_some();
        if filled || !matches!(ctx.elements[i], Content::Box) {
            in_place(ctx, frame, i, |frame, rect, clip| {
                if let Some(bg) = style.background {
                    frame.rect_clipped(rect, 0.0, bg, clip);
                }
                if let Some(gradient) = style.gradient {
                    let w = solid_width(style, frame.scale());
                    let (stops, n) = gradient.stops();
                    let inner = rect.inset(w, w);
                    frame.fill_gradient(inner, 0.0, gradient.shape, &stops[..n], clip);
                }
                paint_node(ctx, frame, app, i, rect, clip, false);
            });
        }
        paint_range(ctx, frame, app, layer, i + 1, node.end as usize);
        if border.is_some() || inside {
            in_place(ctx, frame, i, |frame, rect, clip| {
                // Under a subtree scale the frame's scale is the display scale times it.
                let scale = frame.scale();
                if let Some((w, color)) = border {
                    let w = line_width(w, scale);
                    let rect = boxed(style, rect, scale);
                    match style.border_style {
                        BorderStyle::Solid => {
                            paint_clipped_border(frame, rect, style.radius, w, color, clip)
                        }
                        broken => {
                            paint_broken_border(frame, rect, style.radius, (w, color, broken), clip)
                        }
                    }
                }
                if inside {
                    paint_inset_ring(frame, style, rect, clip);
                }
            });
        }
    });
}
