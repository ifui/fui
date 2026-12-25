//! Flex layout: fits content bottom-up, distributes space top-down, then places.
//!
//! Nodes are stored in preorder, so subtrees are contiguous. Buffers are reused across frames.

use fui_render::Rect;

use crate::style::{Align, Direction, Sizing, Style};

/// How a node floating above other content is positioned.
///
/// # Examples
///
/// ```
/// # use fui::{Place, Style};
/// # fui::doctest::show(move |ui| {
/// let more = ui.button("More").response();
/// let surface = ui.theme().surface;
/// ui.overlay(Place::Below(more.rect())).style(Style::column().p(8).bg(surface)).children(|ui| {
///     ui.text("Shown below the button");
/// });
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// 4 logical pixels below the rectangle, left-aligned; above it if only that side has room.
    Below(Rect),
    /// 4 logical pixels from `side` of the rectangle `anchor`, on the opposite side if only that
    /// one has room. Along that side it starts where the rectangle starts, is centered on it or
    /// ends where it ends, as `align` is [`Align::Start`], [`Align::Center`] or [`Align::End`];
    /// any other alignment is the start.
    Anchored {
        /// The rectangle to stay beside, in window logical pixels.
        anchor: Rect,
        /// The side of it to appear on.
        side: Side,
        /// Where along that side.
        align: Align,
    },
    /// Top left at `(x, y)`, in window logical pixels.
    At(f32, f32),
    /// In the middle of the window.
    Center,
    /// Filling the window.
    Fill,
    /// Against `side` of the window, with no gap, starting at the window's top or left.
    Edge(Side),
}

/// A side of a rectangle, for what appears beside it.
///
/// # Examples
///
/// ```
/// # use fui::Side;
/// # fui::doctest::show(move |ui| {
/// let help = ui.button("Help").response();
/// ui.popover(&help).side(Side::Right).children(|ui| {
///     ui.text("Shown to the right of the button");
/// });
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    /// Above.
    Top,
    /// To the right.
    Right,
    /// Below.
    #[default]
    Bottom,
    /// To the left.
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Pin {
    /// Distances from the parent's right and top.
    Right { right: f32, top: f32 },
    /// Distances from the parent's left and bottom.
    Bottom { left: f32, bottom: f32 },
}

impl Pin {
    fn origin(self, parent: Rect, size: Rect) -> (f32, f32) {
        match self {
            Pin::Right { right, top } => (parent.right() - right - size.w, parent.y + top),
            Pin::Bottom { left, bottom } => (parent.x + left, parent.bottom() - bottom - size.h),
        }
    }
}

/// Gap from a float to its anchor and the window edges, in logical pixels.
pub(crate) const FLOAT_GAP: f32 = 4.0;

pub(crate) const NONE: u32 = u32::MAX;

/// Bounds of a subtree scale factor; values outside are clamped, and non-positive or non-finite
/// values fall back to 1.
pub(crate) const MIN_SCALE: f32 = 0.05;
pub(crate) const MAX_SCALE: f32 = 16.0;

/// Keeps a subtree scale factor finite and within [`MIN_SCALE`]..=[`MAX_SCALE`].
pub(crate) fn sanitize_scale(factor: f32) -> f32 {
    if factor.is_finite() && factor > 0.0 {
        factor.clamp(MIN_SCALE, MAX_SCALE)
    } else {
        1.0
    }
}

/// Replaces a non-finite translation offset with 0.
pub(crate) fn sanitize_translate(offset: f32) -> f32 {
    if offset.is_finite() { offset } else { 0.0 }
}

/// Replaces a non-positive or non-finite grid track stretch weight with 1.
fn sanitize_weight(weight: f32) -> f32 {
    if weight.is_finite() && weight > 0.0 {
        weight
    } else {
        1.0
    }
}

/// An axis-aligned 2D scale and translation mapping local logical coordinates to another space:
/// `x' = x * scale + x_offset`, `y' = y * scale + y_offset`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Transform {
    pub(crate) scale: f32,
    pub(crate) x: f32,
    pub(crate) y: f32,
}

impl Default for Transform {
    fn default() -> Transform {
        Transform::IDENTITY
    }
}

impl Transform {
    pub(crate) const IDENTITY: Transform = Transform {
        scale: 1.0,
        x: 0.0,
        y: 0.0,
    };

    pub(crate) fn is_identity(self) -> bool {
        self.scale == 1.0 && self.x == 0.0 && self.y == 0.0
    }

    pub(crate) fn point(self, (x, y): (f32, f32)) -> (f32, f32) {
        (self.x + x * self.scale, self.y + y * self.scale)
    }

    pub(crate) fn inverse_point(self, (x, y): (f32, f32)) -> (f32, f32) {
        ((x - self.x) / self.scale, (y - self.y) / self.scale)
    }

    pub(crate) fn rect(self, rect: Rect) -> Rect {
        Rect::new(
            self.x + rect.x * self.scale,
            self.y + rect.y * self.scale,
            rect.w * self.scale,
            rect.h * self.scale,
        )
    }

    pub(crate) fn inverse_rect(self, rect: Rect) -> Rect {
        Rect::new(
            (rect.x - self.x) / self.scale,
            (rect.y - self.y) / self.scale,
            rect.w / self.scale,
            rect.h / self.scale,
        )
    }
}

/// A column of two-child rows sharing a label column, or the row itself.
#[derive(Debug, Clone, Copy)]
pub(crate) enum PairLayout {
    None,
    List { stacked: bool },
    Row,
}

#[derive(Debug, Clone)]
pub(crate) struct Node {
    pub(crate) style: Style,
    /// Leaf content size in logical pixels, without padding.
    pub(crate) content: (f32, f32),
    pub(crate) parent: u32,
    first: u32,
    last: u32,
    next: u32,
    pub(crate) end: u32,
    /// Scroll offsets across and down, in whole physical pixels.
    pub(crate) scroll: (i32, i32),
    /// Scrolls across its direction too: its content does not size it either way.
    pub(crate) both_axes: bool,
    /// Scrolls content across, as a table does.
    pub(crate) pans: bool,
    /// Narrower than its content where there is no room for it.
    pub(crate) yields: bool,
    pub(crate) pairs: PairLayout,
    pub(crate) rect: Rect,
    /// Content width and height without padding: along the layout direction all children with
    /// gaps, across it the widest.
    pub(crate) extent: (f32, f32),
    /// Sized during growth because its share broke its minimum or maximum.
    frozen: bool,
    /// May be narrower than its content: shrinkable text and non-fixed containers of it.
    shrink: bool,
    /// Minimum content width: widest unbreakable unit, or the ellipsis.
    min_content: f32,
    min_w: f32,
    /// Floating: takes no space in the parent.
    pub(crate) float: Option<Place>,
    /// A float at a point such as the pointer: it opens up or left of the point when down or right
    /// runs short, so the point stays on a corner.
    pub(crate) at_pointer: bool,
    /// Pinned: takes no space and does not scroll.
    pub(crate) pin: Option<Pin>,
    /// Ends the line before it in a row that wraps. It is also absolute, so takes no space.
    pub(crate) breaks: bool,
    line: u32,
    /// Content top to first baseline; negative without text.
    baseline: f32,
    /// Index in [`Tree::child_transforms`], or [`NONE`] when children share the parent's space.
    pub(crate) child_transform: u32,
    /// Range `(start, len)` in [`Tree::grid_weights`] for column stretch factors, or `(0, 0)`.
    col_weights: (u32, u32),
    /// Range `(start, len)` in [`Tree::grid_weights`] for row stretch factors, or `(0, 0)`.
    row_weights: (u32, u32),
}

impl Node {
    pub(crate) fn clips_x(&self) -> bool {
        self.style.clip || matches!(self.pairs, PairLayout::List { .. })
    }

    /// Clips a rectangle to this node alone, before applying any ancestor clips.
    pub(crate) fn clip_rect(&self, rect: Rect) -> Rect {
        if self.style.clip {
            rect.intersect(self.rect)
        } else if self.clips_x() {
            rect.intersect(Rect::new(self.rect.x, rect.y, self.rect.w, rect.h))
        } else {
            rect
        }
    }

    /// Where its content draws when it draws in `rect`: `rect` without its padding.
    pub(crate) fn content_in(&self, rect: Rect) -> Rect {
        let pad = self.style.padding;
        let (w, h) = (rect.w - pad.left - pad.right, rect.h - pad.top - pad.bottom);
        Rect::new(rect.x + pad.left, rect.y + pad.top, w, h)
    }

    /// Takes no space in its parent: floating, pinned or absolute.
    fn detached(&self) -> bool {
        self.float.is_some() || self.pin.is_some() || self.style.absolute
    }

    fn wraps(&self) -> bool {
        self.style.wrap && self.style.direction == Direction::Row
    }
}

/// Physical pixels a scroll area's content scrolls by before it is laid out again where it draws;
/// see [`Tree::drawn`].
const SCROLL_BLOCK: i32 = 1 << 16;

#[derive(Default)]
pub(crate) struct Tree {
    pub(crate) nodes: Vec<Node>,
    open: Vec<u32>,
    /// Where each node draws: its top left corner as if nothing scrolled, in logical pixels, and
    /// the whole physical pixels its scroll areas move it by. `rect` is both put together, so
    /// scrolled content covers the same pixels, moved, at any scale, and they can be copied.
    pub(crate) drawn: Vec<((f32, f32), (i32, i32))>,
    /// Per-container child transforms, indexed by [`Node::child_transform`].
    pub(crate) child_transforms: Vec<Transform>,
    /// Accumulated local-to-window transform per node; empty when no container transforms its
    /// children.
    pub(crate) transforms: Vec<Transform>,
    /// Sanitized grid column and row stretch weights, referenced by node ranges.
    grid_weights: Vec<f32>,
}

pub(crate) use geometry::float_room;
use geometry::*;

mod distribution;
mod flow_pass;
mod geometry;
mod placement;
mod tree_ops;

#[cfg(test)]
mod tests;
