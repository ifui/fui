//! 圆角形状必然覆盖的矩形。

use super::*;

/// The pixels an opaque rounded rectangle is certain to cover completely.
///
/// Rows at least one radius from the top and bottom are covered whole, other rows lose one radius
/// on each side. Shadows, borders and scrims drawn beneath the rectangle can skip these pixels.
///
/// # Examples
///
/// ```
/// # use fui_render::{Color, Rect};
/// # fui_render::doctest::frame(|frame| {
/// let card = Rect::new(20.0, 20.0, 160.0, 80.0);
/// let covered = frame.covered(card, 8.0);
/// frame.shadow(card, 8.0, 12.0, 2.0, Color::hex(0x000000).alpha(0.1), Some(covered));
/// frame.rounded(card, 8.0, Color::hex(0xffffff));
/// # });
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Covered {
    area: IRect,
    /// Corner radii from the top left, clockwise, rounded up, at most half the short side.
    r: [i32; 4],
}

impl Covered {
    pub(crate) fn new(area: IRect, radii: [f32; 4]) -> Self {
        let limit = area.max_radius();
        Covered {
            area,
            r: radii.map(|r| r.clamp(0.0, limit).ceil() as i32),
        }
    }

    /// Covered half-open columns of row `y`, possibly empty.
    pub(super) fn span(self, y: i32) -> (i32, i32) {
        let a = self.area;
        let [tl, tr, br, bl] = self.r;
        // Within a corner's rows, skip its square; a row can be within both on its side.
        let inset = |top: i32, bottom: i32| {
            let top = if y < a.y0 + top { top } else { 0 };
            top.max(if y >= a.y1 - bottom { bottom } else { 0 })
        };
        if y < a.y0 || y >= a.y1 {
            (0, 0)
        } else {
            (a.x0 + inset(tl, bl), a.x1 - inset(tr, br))
        }
    }
}

/// Uncovered parts of row `y` of `v`: two spans, either possibly empty.
pub(super) fn uncovered(v: IRect, covered: Option<Covered>, y: i32) -> [(i32, i32); 2] {
    let Some((c0, c1)) = covered.map(|c| c.span(y)).filter(|(c0, c1)| c0 < c1) else {
        return [(v.x0, v.x1), (v.x1, v.x1)];
    };
    let left_end = c0.clamp(v.x0, v.x1);
    let right_start = c1.clamp(left_end, v.x1);
    [(v.x0, left_end), (right_start, v.x1)]
}
