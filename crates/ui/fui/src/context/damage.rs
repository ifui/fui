//! Render hints and partial redraw: finds changed areas by comparing node paint between frames.

use std::ops::Range;

use fui_render::{Color, GradientShape, Rect, Renderer};

use super::text::union;
use super::{Context, exact_scale};
use crate::element::Content;
use crate::id::Id;
use crate::layout::NONE;
use crate::paint::{boxed, pixels, round_half_up};
use crate::theme::Theme;

mod hash;
mod moved;
mod paint;

/// Maximum number of base rects.
const BASE_LIMIT: usize = 256;
/// Maximum number of individual non-base rects tracked before collapsing into a union bound. The
/// list holds as many from the start, so that frames do not allocate as their number varies.
pub(super) const NON_BASE_LIMIT: usize = 512;

/// About how many times more a shadow costs to draw than to copy, per pixel. On the reference
/// machine, the shadows of a 6K feed of cards draw in 6.8 ms, and its pixels copy in 0.76 ms.
const SHADOW_COST: f32 = 8.0;

/// 前后帧的绘制与滚动记录，用于比较并找出需要重绘的区域。
pub(crate) struct PaintCache {
    /// 随背景填充一起绘制的矩形。
    pub(crate) base: Vec<(Rect, Color)>,
    /// 每个节点的背景是否已计入 `base`。
    pub(crate) based: Vec<bool>,
    /// 子树是否还可能向 `base` 添加内容。
    pub(super) chain: Vec<bool>,
    /// `declare_hints` 中已见的零层非背景绘制矩形。
    pub(super) non_base: Vec<Rect>,
    /// 每个节点本帧的绘制记录。
    pub(super) paints: Vec<Paint>,
    /// 上一帧的绘制记录。
    pub(super) painted: Vec<Paint>,
    /// 本帧的滚动区域记录。
    pub(super) scrolled: Vec<Scrolled>,
    /// 上一帧的滚动区域记录。
    pub(super) scrolled_before: Vec<Scrolled>,
    /// 上次整帧绘制时的主题、窗口尺寸与缩放。
    pub(super) painted_with: Option<(Theme, (f32, f32), f32)>,
}

impl Default for PaintCache {
    fn default() -> Self {
        Self {
            base: Vec::new(),
            based: Vec::new(),
            chain: Vec::new(),
            non_base: Vec::with_capacity(NON_BASE_LIMIT),
            paints: Vec::new(),
            painted: Vec::new(),
            scrolled: Vec::new(),
            scrolled_before: Vec::new(),
            painted_with: None,
        }
    }
}

/// What a node paints in a frame, compared with the next frame to find what changed.
#[derive(Clone, Copy)]
pub(super) struct Paint {
    /// Where it paints.
    ink: Rect,
    /// Where it draws; see [`crate::layout::Tree::drawn`].
    drawn: ((f32, f32), (i32, i32)),
    /// Hash of what it paints, wherever it is.
    look: u64,
    /// Hash of what it paints and where.
    hash: u64,
    parent: u32,
    /// Pinned to its parent, as a scrollbar is, so it does not move with scrolled content.
    pinned: bool,
}

/// A scroll area as drawn, to find whether only its content moved since the last frame.
#[derive(Clone, Copy)]
pub(super) struct Scrolled {
    id: Id,
    /// Its node and the end of its subtree.
    nodes: (u32, u32),
    rect: Rect,
    clip: Rect,
    /// Across and down, in whole physical pixels.
    offset: (i32, i32),
    /// The look of its own node.
    look: u64,
}

/// A scroll area whose content moved by whole physical pixels since the last frame.
struct Moved {
    /// Its subtree now and in the last frame.
    now: Range<usize>,
    before: Range<usize>,
    clip: Rect,
    /// In logical pixels, and in physical ones to compare positions.
    by: (f32, f32),
    by_px: (i32, i32),
}

impl Context {
    /// Declares areas needing no background fill: large opaque canvases and base rects.
    pub(super) fn declare_hints(&mut self, renderer: &mut Renderer) {
        let n = self.tree.nodes.len();
        self.paint.base.clear();
        self.paint.based.clear();
        self.paint.chain.clear();
        self.paint.non_base.clear();
        let mut non_base_overflow: Option<Rect> = None;
        let mut base_area = 0.0;
        let (w, h) = renderer.logical_size();
        let window = Rect::new(0.0, 0.0, w, h);
        let scale = self.scale;
        for i in 0..n {
            let node = &self.tree.nodes[i];
            // Overlays draw on higher layers; invisible subtrees draw nothing.
            if self.layers[i] != 0 || self.opacities[i] <= 0.0 {
                self.paint.chain.push(false);
                self.paint.based.push(false);
                continue;
            }
            let style = &node.style;
            let has_content = !matches!(self.elements[i], Content::Box | Content::Rule);
            let empty = style.background.is_none_or(|c| c.a <= 0.0)
                && style.gradient.is_none()
                && style.border.is_none()
                && !style.has_outset()
                && self.opacities[i] >= 1.0;
            let plain = style.background.is_some_and(|c| c.a >= 1.0)
                && style.gradient.is_none()
                && style.radius.max() == 0.0
                && style.border.is_none()
                && !style.has_outset()
                && self.opacities[i] >= 1.0;
            let parent_ok = node.parent == NONE || self.paint.chain[node.parent as usize];
            let drawn = |r: Rect| match self.elements[i] {
                Content::Rule => crate::paint::rule(r, scale),
                _ => r,
            };
            // Only the visible part in scroll areas, and where scrolled content draws.
            let rect = match self.tree.drawn[i] {
                (_, (0, 0)) => drawn(node.rect).intersect(self.clips[i]),
                ((x, y), (dx, dy)) => {
                    let unscrolled = Rect::new(x, y, node.rect.w, node.rect.h);
                    let (x0, y0, x1, y1) = pixels(drawn(unscrolled), scale);
                    let c = self.clips_px[i];
                    let (x0, y0) = ((x0 + dx).max(c.0), (y0 + dy).max(c.1));
                    let (x1, y1) = ((x1 + dx).min(c.2), (y1 + dy).min(c.3));
                    let size = ((x1 - x0) as f32 / scale, (y1 - y0) as f32 / scale);
                    Rect::new(x0 as f32 / scale, y0 as f32 / scale, size.0, size.1)
                }
            }
            .intersect(window);
            let visible_rect = visible(rect);
            // A base rect is drawn before everything: over what is drawn before it, it would end up
            // under it instead.
            let over = |r: Rect| visible(r.intersect(rect));
            // Asked last: it looks through what is drawn before, and few nodes get this far.
            let blocked = || {
                visible_rect
                    && (non_base_overflow.is_some_and(over)
                        || self.paint.non_base.iter().any(|&r| over(r)))
            };
            let t = self.tree.transform_of(i);
            let transformed = !t.is_identity();
            let take = parent_ok && plain && !transformed && i != 0 && !blocked();
            let rounded_clip = style.clip && style.radius.max() > 0.0;
            let has_child_transform = node.child_transform != NONE;
            self.paint.chain.push(
                parent_ok
                    && !has_content
                    && !rounded_clip
                    && !has_child_transform
                    && !transformed
                    && (empty || take),
            );
            self.paint.based.push(take);
            if take
                && visible_rect
                && let Some(color) = style.background
            {
                self.paint.base.push((rect, color));
                base_area += rect.w * rect.h;
            }
            if has_content || (!take && !empty) {
                let ink = self.reach(i, self.text_pad(i)).intersect(window);
                if visible(ink) {
                    if self.paint.non_base.last().is_some_and(|&prev| contains(prev, ink)) {
                        // Already covered by the previous non-base container.
                    } else if self.paint.non_base.len() < NON_BASE_LIMIT {
                        self.paint.non_base.push(ink);
                    } else {
                        non_base_overflow = Some(match non_base_overflow {
                            Some(u) => union(u, ink),
                            None => ink,
                        });
                    }
                }
            }
        }
        // Too many base rects cost more than drawing them one by one.
        if self.paint.base.len() > BASE_LIMIT {
            self.paint.base.clear();
            self.paint.based.iter_mut().for_each(|b| *b = false);
            base_area = 0.0;
        }

        // Faded, transformed or rounded-clipped content cannot skip the background fill safely.
        let cover = (self.opaque.iter().map(|&i| i as usize))
            .filter(|&i| {
                self.opacities[i] >= 1.0
                    && self.tree.transform_of(i).is_identity()
                    && !self.under_rounded_clip(i)
            })
            .map(|i| self.tree.nodes[i].rect.intersect(self.clips[i]).intersect(window))
            .max_by(|a, b| (a.w * a.h).total_cmp(&(b.w * b.h)));
        match cover {
            Some(rect) if rect.w * rect.h > base_area => {
                self.paint.base.clear();
                self.paint.based.iter_mut().for_each(|b| *b = false);
                renderer.cover_next_frame(rect);
            }
            _ => renderer.base_next_frame(&self.paint.base),
        }
    }

    /// Declares old and new paint rects of changed nodes and returns the declared area. A theme or
    /// window size change redraws everything, as does a renderer that draws the frame whole.
    pub(super) fn declare_damage(&mut self, renderer: &mut Renderer) -> f32 {
        self.paint.paints.clear();
        for i in 0..self.tree.nodes.len() {
            let paint = self.paint(i);
            self.paint.paints.push(paint);
        }
        self.paint.scrolled.clear();
        for &(id, node, _) in &self.scrollers {
            // An area scrolling both ways once, with both offsets.
            if self.paint.scrolled.last().is_some_and(|s| s.nodes.0 == node) {
                continue;
            }
            let n = &self.tree.nodes[node as usize];
            self.paint.scrolled.push(Scrolled {
                id,
                nodes: (node, n.end),
                rect: n.rect,
                clip: self.clips[node as usize],
                offset: n.scroll,
                look: self.paint.paints[node as usize].look,
            });
        }
        let (w, h) = renderer.logical_size();
        // The focus inspector draws over the frame wherever it likes: redraw all of it while it is
        // on, and once more when it is turned off, so that the outline leaves nothing behind.
        let inspected = self.inspector.inspect || self.inspector.inspected;
        if renderer.is_invalidated()
            || self.paint.painted_with != Some((self.theme, (w, h), self.scale))
            || inspected
        {
            if inspected {
                renderer.damage_next_frame(Rect::new(0.0, 0.0, w, h));
            }
            return w * h;
        }
        if let Some(moved) = self.moved_area(renderer) {
            return self.declare_moved(renderer, &moved);
        }

        let mut area = 0.0;
        let n = self.paint.paints.len().max(self.paint.painted.len());
        for i in 0..n {
            let (now, before) = (self.paint.paints.get(i), self.paint.painted.get(i));
            if let (Some(a), Some(b)) = (now, before)
                && a.hash == b.hash
            {
                continue;
            }
            // Count an unmoved rect once.
            let moved = before.filter(|b| now.is_none_or(|a| a.ink != b.ink));
            for entry in now.into_iter().chain(moved) {
                let rect = entry.ink;
                if rect.w > 0.0 && rect.h > 0.0 {
                    renderer.damage_next_frame(rect);
                    area += rect.w * rect.h;
                }
            }
        }
        if area == 0.0 {
            // Nothing changed: declare an empty area so only buffer rotation misses are redrawn.
            renderer.damage_next_frame(Rect::new(0.0, 0.0, 0.0, 0.0));
        }
        area
    }
}

fn visible(rect: Rect) -> bool {
    rect.w > 0.0 && rect.h > 0.0
}

/// Whether `inner` lies within `outer`.
fn contains(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.right() <= outer.right()
        && inner.bottom() <= outer.bottom()
}
