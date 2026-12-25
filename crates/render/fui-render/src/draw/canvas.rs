//! Pixel canvas: blending into an opaque `0xAARRGGBB` buffer.
//!
//! [`Canvas`] works in physical pixels; [`Stroke`] coordinates are logical pixels.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::geometry::pixel;
use crate::parallel;
use crate::text::glyphs::GlyphFormat;
use crate::vector::{VectorScratch, draw_strokes_direct};

mod layer;
mod shade;
mod wall;
mod wide;

pub(crate) use shade::{Ink, Shade};
pub(crate) use wall::{Tinted, Wall};

mod blending;
mod covered;
mod fills;
mod images;
mod shadows;
mod strokes;

use blending::*;
pub use covered::Covered;
use covered::uncovered;

/// A rectangle in physical pixels, half-open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IRect {
    pub(crate) x0: i32,
    pub(crate) y0: i32,
    pub(crate) x1: i32,
    pub(crate) y1: i32,
}

impl IRect {
    pub(crate) fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self {
            x0: x,
            y0: y,
            x1: x.saturating_add(w),
            y1: y.saturating_add(h),
        }
    }

    /// Moved by `(dx, dy)`.
    pub(crate) fn translate(self, (dx, dy): (i32, i32)) -> IRect {
        IRect {
            x0: self.x0 + dx,
            y0: self.y0 + dy,
            x1: self.x1 + dx,
            y1: self.y1 + dy,
        }
    }

    /// May return an empty rectangle.
    pub(crate) fn intersect(self, other: IRect) -> IRect {
        IRect {
            x0: self.x0.max(other.x0),
            y0: self.y0.max(other.y0),
            x1: self.x1.min(other.x1),
            y1: self.y1.min(other.y1),
        }
    }

    pub(crate) fn width(self) -> usize {
        (self.x1 - self.x0).max(0) as usize
    }

    pub(crate) fn is_empty(self) -> bool {
        self.x1 <= self.x0 || self.y1 <= self.y0
    }

    /// Bounding rectangle of both, ignoring empty ones.
    pub(crate) fn union(self, other: IRect) -> IRect {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        IRect {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }

    pub(crate) fn height(self) -> usize {
        (self.y1 - self.y0).max(0) as usize
    }

    /// Half the short side.
    pub(crate) fn max_radius(self) -> f32 {
        (self.width().min(self.height()) as f32 / 2.0).max(0.0)
    }

    pub(crate) fn pixels(self) -> usize {
        self.width().saturating_mul(self.height())
    }
}

pub(crate) struct Canvas<'a> {
    /// `0xAARRGGBB` pixels in rows.
    pub(crate) px: &'a mut [u32],
    pub(crate) width: usize,
    pub(crate) height: usize,
    /// Pixels per row, possibly more than `width`; the padding is never written.
    pub(crate) stride: usize,
    /// Writable area; all drawing is clipped to it.
    pub(crate) region: IRect,
    /// Canvas row of the first row in `px`; parallel bands start further down.
    pub(crate) top: usize,
    /// Maximum threads; 1 disables parallelism.
    pub(crate) threads: usize,
    /// Pixels keep their alpha; the ones of an opaque canvas are all `0xff`.
    pub(crate) alpha: bool,
}

impl<'a> Canvas<'a> {
    pub(crate) fn new(px: &'a mut [u32], width: usize, height: usize, stride: usize) -> Canvas<'a> {
        let region = IRect::new(0, 0, width as i32, height as i32);
        Canvas {
            px,
            width,
            height,
            stride,
            region,
            top: 0,
            threads: 1,
            alpha: false,
        }
    }

    pub(crate) fn limited(&mut self, region: IRect) -> Canvas<'_> {
        let region = region.intersect(self.region);
        Canvas {
            px: &mut *self.px,
            region,
            ..*self
        }
    }

    /// Moves the pixels in `rect` by `(dx, dy)`. Pixels moved past `rect` are dropped, and those
    /// it leaves behind keep their old values for the caller to redraw.
    pub(crate) fn move_rect(&mut self, rect: IRect, (dx, dy): (i32, i32), seam: &mut Vec<u32>) {
        let rect = rect.intersect(IRect::new(0, 0, self.width as i32, self.height as i32));
        // Where the pixels land within `rect`.
        let to = IRect {
            x0: rect.x0 + dx.max(0),
            y0: rect.y0 + dy.max(0),
            x1: rect.x1 + dx.min(0),
            y1: rect.y1 + dy.min(0),
        };
        if to.is_empty() || (dx, dy) == (0, 0) {
            return;
        }
        let (stride, x0, width) = (self.stride, to.x0 as usize, to.width());
        let rows = to.y0 as usize..to.y1 as usize;
        if dx == 0 {
            let columns = (x0, width);
            if parallel::move_rows(
                self.px,
                stride,
                self.threads,
                columns,
                rows.clone(),
                dy,
                seam,
            ) {
                return;
            }
        }
        let from_x = (to.x0 - dx) as usize;
        let mut copy = |y: usize| {
            let from = (y as isize - dy as isize) as usize * stride + from_x;
            self.px.copy_within(from..from + width, y * stride + x0);
        };
        // Rows that are read later are written last.
        if dy > 0 {
            rows.rev().for_each(&mut copy);
        } else {
            rows.for_each(&mut copy);
        }
    }

    pub(crate) fn shape(&self) -> Shape {
        Shape {
            width: self.width,
            height: self.height,
            stride: self.stride,
            region: self.region,
            alpha: self.alpha,
        }
    }

    /// A canvas over the rows `px` starting at row `top`, writable only there.
    pub(crate) fn band(px: &'a mut [u32], top: usize, shape: Shape) -> Canvas<'a> {
        let rows = px.len().div_ceil(shape.stride.max(1));
        let lines = IRect::new(0, top as i32, shape.width as i32, rows as i32);
        Canvas {
            px,
            width: shape.width,
            height: shape.height,
            stride: shape.stride,
            region: shape.region.intersect(lines),
            top,
            threads: 1,
            alpha: shape.alpha,
        }
    }

    /// Pixels of rows `from..to`.
    pub(crate) fn lines(&mut self, from: i32, to: i32) -> &mut [u32] {
        let start = (from as usize - self.top) * self.stride;
        let end = ((to as usize - self.top) * self.stride).min(self.px.len());
        &mut self.px[start.min(end)..end]
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Shape {
    width: usize,
    height: usize,
    stride: usize,
    region: IRect,
    alpha: bool,
}

/// Cost of blending a pixel relative to overwriting it, for sizing parallel work.
pub(crate) const BLEND_COST: usize = 8;

/// A basic stroke shape, in logical pixels.
///
/// A line of no length, or a circle too small to see, is a dot as wide as the stroke.
///
/// # Examples
///
/// ```
/// # use fui_render::{Color, Stroke};
/// # fui_render::doctest::frame(|frame| {
/// // A check mark.
/// let check = [Stroke::Line(4.0, 9.0, 8.0, 13.0), Stroke::Line(8.0, 13.0, 16.0, 5.0)];
/// let clip = frame.bounds();
/// frame.stroke(&check, 2.0, Color::hex(0x16a34a), clip);
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Stroke {
    /// A line segment from `(x0, y0)` to `(x1, y1)` with round ends.
    Line(f32, f32, f32, f32),
    /// A circle around `(x, y)` with radius `r`.
    Circle(f32, f32, f32),
    /// An arc of the circle around `(x, y)` with radius `r`, from the angle `from` to `to`
    /// (radians, `from < to`). The angles may be any number of turns around, as a spinner's
    /// grow: from 4π to 5π is the arc from 0 to π, and an arc of a turn or more is the circle.
    ///
    /// Angle 0 points right; screen y points down, so -π to 0 is the top half. The ends are round.
    Arc(f32, f32, f32, f32, f32),
}

impl Stroke {
    /// The same shape, with an arc starting within the first turn, which draws and caches alike.
    pub(crate) fn wrapped(self) -> Stroke {
        match self {
            Stroke::Arc(cx, cy, r, from, to) => {
                // `rem_euclid` can round up to a whole turn.
                let start = from.rem_euclid(TAU) % TAU;
                Stroke::Arc(cx, cy, r, start, start + (to - from))
            }
            other => other,
        }
    }

    /// Returns the outline of a rounded rectangle as four sides and four corner arcs.
    ///
    /// `radius` (logical pixels), one or per corner, should be at most half the short side of
    /// `rect`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect, Stroke};
    /// # fui_render::doctest::frame(|frame| {
    /// let outline = Stroke::rounded_rect(Rect::new(10.0, 10.0, 80.0, 40.0), 6.0);
    /// let clip = frame.bounds();
    /// frame.stroke(&outline, 1.5, Color::hex(0x71717a), clip);
    /// # });
    /// ```
    pub fn rounded_rect(rect: crate::Rect, radius: impl Into<crate::Corners>) -> [Stroke; 8] {
        let [tl, tr, br, bl] = radius.into().to_array();
        let (x, y) = (rect.x, rect.y);
        let (right, bottom) = (rect.right(), rect.bottom());
        [
            Stroke::Line(x + tl, y, right - tr, y),
            Stroke::Arc(right - tr, y + tr, tr, -FRAC_PI_2, 0.0),
            Stroke::Line(right, y + tr, right, bottom - br),
            Stroke::Arc(right - br, bottom - br, br, 0.0, FRAC_PI_2),
            Stroke::Line(right - br, bottom, x + bl, bottom),
            Stroke::Arc(x + bl, bottom - bl, bl, FRAC_PI_2, PI),
            Stroke::Line(x, bottom - bl, x, y + tl),
            Stroke::Arc(x + tl, y + tl, tl, -PI, -FRAC_PI_2),
        ]
    }

    /// (left, top, right, bottom) in logical pixels, without the pen width.
    fn bounds(self) -> (f32, f32, f32, f32) {
        match self {
            Stroke::Line(x0, y0, x1, y1) => (x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)),
            Stroke::Circle(cx, cy, r) | Stroke::Arc(cx, cy, r, ..) => {
                (cx - r, cy - r, cx + r, cy + r)
            }
        }
    }

    /// Physical pixels that may be covered: includes `half` the pen and 1 pixel of antialiasing.
    fn pixel_area(self, half: f32, scale: f32) -> IRect {
        let (left, top, right, bottom) = self.bounds();
        IRect {
            x0: pixel((left * scale - half - 1.0).floor()),
            y0: pixel((top * scale - half - 1.0).floor()),
            x1: pixel((right * scale + half + 1.0).ceil()),
            y1: pixel((bottom * scale + half + 1.0).ceil()),
        }
    }
}

/// Physical pixels the stroke may cover; `None` when `shapes` is empty.
pub(crate) fn stroke_area(shapes: &[Stroke], width: f32, scale: f32) -> Option<IRect> {
    let half = width * scale / 2.0;
    shapes.iter().map(|s| s.pixel_area(half, scale)).reduce(|a, b| IRect {
        x0: a.x0.min(b.x0),
        y0: a.y0.min(b.y0),
        x1: a.x1.max(b.x1),
        y1: a.y1.max(b.y1),
    })
}

/// Buffers owned by the renderer, so drawing stops allocating once they have grown.
#[derive(Default)]
pub(crate) struct Scratch {
    /// Polygon vertices in physical pixels.
    pub(crate) points: Vec<(f32, f32)>,
    /// Coverage of one polygon row.
    pub(crate) cover: Vec<f32>,
    /// Paths and masks of strokes and vector paths.
    pub(crate) vector: VectorScratch,
    /// Samples and rows of a capture blended scaled.
    pub(crate) layer: layer::LayerBuffers,
    /// Backdrop corner pixels saved around active rounded clips, stacked for nesting.
    pub(crate) corners: Vec<u32>,
    /// The colors of the gradient being drawn.
    pub(crate) ramp: Vec<crate::gradient::Fine>,
}

/// The radii `area` is rounded with, from the top left, clockwise, each at most half its shorter
/// side, and the squares of its corners, which do not overlap and are empty where square; `None`
/// if it is square.
pub(crate) fn corner_tiles(area: IRect, radii: [f32; 4]) -> Option<([f32; 4], [IRect; 4])> {
    if area.is_empty() {
        return None;
    }
    let limit = area.max_radius();
    let radii = radii.map(|r| match r.clamp(0.0, limit) {
        r if r > 0.5 => r,
        _ => 0.0,
    });
    if radii.iter().all(|&r| r <= 0.0) {
        return None;
    }
    let IRect { x0, y0, x1, y1 } = area;
    // Split at the middle, so that the corners of a circle of odd size do not overlap.
    let (mid_x, mid_y) = (x0 + (x1 - x0 + 1) / 2, y0 + (y1 - y0 + 1) / 2);
    let n = radii.map(|r| r.ceil() as i32);
    let tile = |x0, y0, x1, y1| IRect { x0, y0, x1, y1 };
    Some((
        radii,
        [
            tile(x0, y0, (x0 + n[0]).min(mid_x), (y0 + n[0]).min(mid_y)),
            tile((x1 - n[1]).max(mid_x), y0, x1, (y0 + n[1]).min(mid_y)),
            tile((x1 - n[2]).max(mid_x), (y1 - n[2]).max(mid_y), x1, y1),
            tile(x0, (y1 - n[3]).max(mid_y), (x0 + n[3]).min(mid_x), y1),
        ],
    ))
}

#[cfg(test)]
mod tests;
