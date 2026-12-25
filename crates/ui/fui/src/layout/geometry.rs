//! 布局几何辅助：轴、尺寸限制、对齐偏移、绝对定位、边距与浮层锚点计算。

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Axis {
    X,
    Y,
}

#[derive(Default)]
pub(super) struct PairWidths {
    pub(super) label: f32,
    pub(super) value: f32,
    pub(super) label_min: f32,
    pub(super) value_min: f32,
    pub(super) gap: f32,
}

/// Float origin kept inside the window, then moved by `(dx, dy)`; only the size of `rect` is
/// used.
pub(super) fn float_origin(
    place: Place,
    at_pointer: bool,
    rect: Rect,
    (dx, dy): (f32, f32),
    window: Rect,
) -> (f32, f32) {
    let (w, h) = (rect.w, rect.h);
    let (x, y) = match place {
        Place::Fill => return (window.x + dx, window.y + dy),
        Place::Edge(side) => {
            let (x, y) = match side {
                Side::Right => (window.x + window.w - w, window.y),
                Side::Bottom => (window.x, window.y + window.h - h),
                Side::Left | Side::Top => (window.x, window.y),
            };
            return (x + dx, y + dy);
        }
        Place::At(x, y) if at_pointer => {
            // A menu opens away from its point, up or left when down or right runs short, so the
            // pointer stays on the corner it was opened from.
            let flip = |v: f32, len: f32, start: f32, size: f32| {
                if v + len > start + size - FLOAT_GAP && v - len >= start + FLOAT_GAP {
                    v - len
                } else {
                    v
                }
            };
            (
                flip(x, w, window.x, window.w),
                flip(y, h, window.y, window.h),
            )
        }
        Place::At(x, y) => (x, y),
        Place::Center => (
            window.x + (window.w - w) / 2.0,
            window.y + (window.h - h) / 2.0,
        ),
        Place::Below(anchor) => beside(anchor, Side::Bottom, Align::Start, (w, h), window),
        Place::Anchored {
            anchor,
            side,
            align,
        } => beside(anchor, side, align, (w, h), window),
    };
    let clamp = |v: f32, len: f32, start: f32, size: f32| {
        v.min(start + size - FLOAT_GAP - len).max(start + FLOAT_GAP)
    };
    (
        clamp(x, w, window.x, window.w) + dx,
        clamp(y, h, window.y, window.h) + dy,
    )
}

/// The room a float on `place` may take before it is sized: the taller side of its anchor, or the
/// whole window where the place names no side.
pub(crate) fn float_room(place: Place, window: Rect) -> f32 {
    let (above, below) = match place {
        Place::Below(anchor)
        | Place::Anchored {
            anchor,
            side: Side::Top | Side::Bottom,
            ..
        } => (anchor.y - window.y, window.bottom() - anchor.bottom()),
        _ => return window.h,
    };
    above.max(below)
}

/// Origin of a float `(w, h)` on `side` of `anchor`, or on the opposite side when only that one
/// has room in `window`.
pub(super) fn beside(
    anchor: Rect,
    side: Side,
    align: Align,
    (w, h): (f32, f32),
    window: Rect,
) -> (f32, f32) {
    // Along the side: from the anchor's start `from`, `len` long, for a float `size` long.
    let along = |from: f32, len: f32, size: f32| match align {
        Align::Center => from + (len - size) / 2.0,
        Align::End => from + len - size,
        _ => from,
    };
    // Across it: `before` the anchor's start if asked and there is room, or after its end.
    let across = |start: f32, end: f32, size: f32, (low, high): (f32, f32), before: bool| {
        let (room_ahead, room_behind) = (start - low, high - end);
        let needed = size + 2.0 * FLOAT_GAP;
        let ahead = match (room_ahead >= needed, room_behind >= needed) {
            (true, true) => before,
            (true, false) => true,
            (false, true) => false,
            // Neither side holds it: the roomier one, which the clamp then presses inside.
            (false, false) => room_ahead > room_behind,
        };
        match ahead {
            true => start - FLOAT_GAP - size,
            false => end + FLOAT_GAP,
        }
    };
    match side {
        Side::Top | Side::Bottom => {
            let rows = (window.y, window.bottom());
            let y = across(anchor.y, anchor.bottom(), h, rows, side == Side::Top);
            (along(anchor.x, anchor.w, w), y)
        }
        Side::Left | Side::Right => {
            let columns = (window.x, window.right());
            let x = across(anchor.x, anchor.right(), w, columns, side == Side::Left);
            (x, along(anchor.y, anchor.h, h))
        }
    }
}

pub(super) fn limits(style: &Style, axis: Axis) -> (f32, f32) {
    match axis {
        Axis::X => (style.min_width, style.max_width),
        Axis::Y => (style.min_height, style.max_height),
    }
}

/// The minimum wins. A size that is not a number, as from a division by zero, counts as none.
pub(super) fn clamp(style: &Style, axis: Axis, v: f32) -> f32 {
    let (lo, hi) = limits(style, axis);
    let v = if v.is_finite() { v } else { 0.0 };
    v.min(hi).max(lo)
}

pub(super) fn grower(node: &Node, axis: Axis) -> Option<f32> {
    match sizing_of(node, axis) {
        Sizing::Grow(w) if w > 0.0 && !node.frozen && !node.detached() => Some(w),
        _ => None,
    }
}

pub(super) fn sizing_of(node: &Node, axis: Axis) -> Sizing {
    match axis {
        Axis::X => node.style.width,
        Axis::Y => node.style.height,
    }
}

/// `None` for a stack, where both axes behave as cross axes.
pub(super) fn main_axis(direction: Direction) -> Option<Axis> {
    match direction {
        Direction::Row => Some(Axis::X),
        Direction::Column => Some(Axis::Y),
        Direction::Stack => None,
    }
}

/// Start offset for `free` space among `count` children.
pub(super) fn offset(align: Align, free: f32, count: u32) -> f32 {
    match align {
        Align::Start | Align::Between | Align::Stretch | Align::Baseline => 0.0,
        Align::Center => free / 2.0,
        Align::End => free,
        // Half on each side of each child.
        Align::Around => free / (2 * count.max(1)) as f32,
        Align::Evenly => free / (count + 1) as f32,
    }
}

/// Extra distance between children when spreading `free`.
pub(super) fn spread(align: Align, free: f32, count: u32) -> f32 {
    match align {
        Align::Between if count > 1 => free / (count - 1) as f32,
        Align::Around if count > 0 => free / count as f32,
        Align::Evenly => free / (count + 1) as f32,
        _ => 0.0,
    }
}

pub(super) fn get(rect: Rect, axis: Axis) -> f32 {
    match axis {
        Axis::X => rect.w,
        Axis::Y => rect.h,
    }
}

pub(super) fn set(rect: &mut Rect, axis: Axis, value: f32) {
    match axis {
        Axis::X => rect.w = value,
        Axis::Y => rect.h = value,
    }
}

/// The margins of `style` before and after along `axis`.
pub(super) fn margins(style: &Style, axis: Axis) -> (f32, f32) {
    let m = style.margin;
    match axis {
        Axis::X => (m.left, m.right),
        Axis::Y => (m.top, m.bottom),
    }
}

/// The space a node takes in its parent along `axis`: its size and its margins.
pub(super) fn outer(node: &Node, axis: Axis) -> f32 {
    let (before, after) = margins(&node.style, axis);
    get(node.rect, axis) + before + after
}

/// The size of an absolute node along `axis` in its parent's box of length `len`.
pub(super) fn absolute_size(node: &Node, axis: Axis, len: f32) -> f32 {
    let (before, after) = margins(&node.style, axis);
    let (near, far) = insets(&node.style, axis);
    let between = len - before - after - near.unwrap_or(0.0) - far.unwrap_or(0.0);
    let size = get(node.rect, axis);
    match sizing_of(node, axis) {
        Sizing::Percent(p) => len * p,
        Sizing::Grow(_) => between,
        Sizing::Fit if near.is_some() && far.is_some() => between,
        Sizing::Fit if axis == Axis::X && node.shrink => size.min(between).max(node.min_w),
        Sizing::Fit | Sizing::Fixed(_) => size,
    }
}

/// Where an absolute node starts along `axis` in its parent's box from `start` of length `len`:
/// from the side it is set against, else aligned, then moved by its offset.
pub(super) fn absolute_start(node: &Node, axis: Axis, start: f32, len: f32) -> f32 {
    let (before, after) = margins(&node.style, axis);
    let (near, far) = insets(&node.style, axis);
    let (align, shift) = match axis {
        Axis::X => (node.style.justify_self, node.style.offset.0),
        Axis::Y => (node.style.align_self, node.style.offset.1),
    };
    let size = get(node.rect, axis);
    let at = match (near, far) {
        (Some(near), _) => start + near + before,
        (None, Some(far)) => start + len - far - after - size,
        (None, None) => {
            let free = (len - size - before - after).max(0.0);
            start + before + offset(align.unwrap_or(Align::Start), free, 1)
        }
    };
    at + shift
}

/// Where an absolute node goes in its parent's box `parent`.
pub(super) fn absolute_origin(node: &Node, parent: Rect) -> (f32, f32) {
    (
        absolute_start(node, Axis::X, parent.x, parent.w),
        absolute_start(node, Axis::Y, parent.y, parent.h),
    )
}

/// The distances of an absolute `style` from its parent's edges before and after along `axis`.
pub(super) fn insets(style: &Style, axis: Axis) -> (Option<f32>, Option<f32>) {
    let i = style.inset;
    match axis {
        Axis::X => (i.left, i.right),
        Axis::Y => (i.top, i.bottom),
    }
}
