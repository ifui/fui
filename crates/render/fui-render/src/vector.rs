//! 2D vector paths and stroke styles rasterized through `zeno`.
//!
//! [`Path`] records subpaths of lines, Bézier curves and circular arcs. [`Frame::fill_path`] and
//! [`Frame::stroke_path`] rasterize them into the frame with antialiasing, using the same
//! `zeno` stroker that draws icons and [`Stroke`](crate::Stroke) shapes.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::hash::{Hash, Hasher};

use zeno::{self, Origin, Point, Transform, Vector, Verb};

use crate::cache::FxHasher;
use crate::draw::canvas::{Canvas, IRect, Ink, Stroke, stroke_area};
use crate::geometry::pixel;
use crate::gradient::{ColorStop, GradientShape};
use crate::{Color, Corners, Frame, Rect};

/// The most dashes a path is stroked with: about as many as a frame's worth of time allows.
const MAX_DASHES: f32 = 100_000.0;

/// How far from the origin, in physical pixels, a path is drawn: beyond, the rasterizer's fixed
/// point overflows, drawing nothing on some processors and something on others.
const MAX_COORDINATE: f32 = 8_000_000.0;

/// How overlapping subpaths determine what is inside a filled [`Path`].
///
/// # Examples
///
/// ```
/// # use fui_render::{Color, FillRule, Path};
/// # fui_render::doctest::frame(|frame| {
/// let mut path = Path::new();
/// path.move_to(10.0, 10.0)
///     .line_to(90.0, 10.0)
///     .line_to(90.0, 70.0)
///     .line_to(10.0, 70.0)
///     .close()
///     .move_to(30.0, 25.0)
///     .line_to(70.0, 25.0)
///     .line_to(70.0, 55.0)
///     .line_to(30.0, 55.0)
///     .close();
/// let clip = frame.bounds();
/// frame.fill_path(&path, FillRule::EvenOdd, Color::hex(0x2563eb), clip);
/// # });
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum FillRule {
    /// Non-zero winding rule: a point is inside if its net winding count is non-zero.
    #[default]
    NonZero,
    /// Even-odd rule: a point is inside if a ray from it crosses an odd number of edges.
    EvenOdd,
}

impl FillRule {
    pub(crate) fn to_zeno(self) -> zeno::Fill {
        match self {
            FillRule::NonZero => zeno::Fill::NonZero,
            FillRule::EvenOdd => zeno::Fill::EvenOdd,
        }
    }
}

/// The shape drawn at the open ends of a stroked [`Path`].
///
/// A subpath of no length has only its two ends: with round caps it draws as a dot, with square
/// ones as a square, and with butt ones not at all.
///
/// # Examples
///
/// ```
/// # use fui_render::{LineCap, StrokeStyle};
/// let style = StrokeStyle::new(3.0).cap(LineCap::Round);
/// assert_eq!(style.width(), 3.0);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LineCap {
    /// Flat end flush with the endpoint.
    #[default]
    Butt,
    /// Semicircle extending half the stroke width past the endpoint.
    Round,
    /// Square extending half the stroke width past the endpoint.
    Square,
}

impl LineCap {
    pub(crate) fn to_zeno(self) -> zeno::Cap {
        match self {
            LineCap::Butt => zeno::Cap::Butt,
            LineCap::Round => zeno::Cap::Round,
            LineCap::Square => zeno::Cap::Square,
        }
    }
}

/// The shape drawn where two segments meet in a stroked [`Path`].
///
/// # Examples
///
/// ```
/// # use fui_render::{LineJoin, StrokeStyle};
/// let style = StrokeStyle::new(2.0).join(LineJoin::Round);
/// assert_eq!(style.width(), 2.0);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LineJoin {
    /// Sharp corner extended until the outer edges meet, or beveled beyond the miter limit.
    #[default]
    Miter,
    /// Circular arc joining the outer edges.
    Round,
    /// Flat chamfer connecting the outer edges directly.
    Bevel,
}

impl LineJoin {
    pub(crate) fn to_zeno(self) -> zeno::Join {
        match self {
            LineJoin::Miter => zeno::Join::Miter,
            LineJoin::Round => zeno::Join::Round,
            LineJoin::Bevel => zeno::Join::Bevel,
        }
    }
}

/// Parameters for stroking a [`Path`]: width, caps, joins, miter limit and dash pattern.
///
/// Lengths are in logical pixels.
///
/// # Examples
///
/// ```
/// # use fui_render::{Color, LineCap, LineJoin, Path, StrokeStyle};
/// # fui_render::doctest::frame(|frame| {
/// let mut path = Path::new();
/// path.move_to(10.0, 20.0).line_to(90.0, 20.0).line_to(90.0, 60.0);
/// let dashes = [8.0, 4.0];
/// let style = StrokeStyle::new(2.0)
///     .cap(LineCap::Round)
///     .join(LineJoin::Round)
///     .dash(&dashes, 0.0);
/// let clip = frame.bounds();
/// frame.stroke_path(&path, style, Color::hex(0x18181b), clip);
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrokeStyle<'a> {
    width: f32,
    cap: LineCap,
    join: LineJoin,
    miter_limit: f32,
    dashes: &'a [f32],
    dash_offset: f32,
}

impl Default for StrokeStyle<'static> {
    fn default() -> Self {
        Self::new(1.0)
    }
}

impl<'a> StrokeStyle<'a> {
    /// A solid stroke of `width` logical pixels with butt caps and miter joins.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::StrokeStyle;
    /// let style = StrokeStyle::new(2.5);
    /// assert_eq!(style.width(), 2.5);
    /// ```
    #[must_use]
    pub const fn new(width: f32) -> StrokeStyle<'static> {
        StrokeStyle {
            width,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            miter_limit: 4.0,
            dashes: &[],
            dash_offset: 0.0,
        }
    }

    /// Sets the end cap for open subpaths.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{LineCap, StrokeStyle};
    /// let style = StrokeStyle::new(2.0).cap(LineCap::Round);
    /// assert_eq!(style.width(), 2.0);
    /// ```
    #[must_use]
    pub const fn cap(mut self, cap: LineCap) -> Self {
        self.cap = cap;
        self
    }

    /// Sets the join between connected segments.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{LineJoin, StrokeStyle};
    /// let style = StrokeStyle::new(2.0).join(LineJoin::Bevel);
    /// assert_eq!(style.width(), 2.0);
    /// ```
    #[must_use]
    pub const fn join(mut self, join: LineJoin) -> Self {
        self.join = join;
        self
    }

    /// Sets the maximum ratio of miter length to half stroke width before falling back to a bevel.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{LineJoin, StrokeStyle};
    /// let style = StrokeStyle::new(2.0).join(LineJoin::Miter).miter_limit(6.0);
    /// assert_eq!(style.width(), 2.0);
    /// ```
    #[must_use]
    pub const fn miter_limit(mut self, limit: f32) -> Self {
        self.miter_limit = limit;
        self
    }

    /// Sets a repeating dash pattern (alternating drawn and gap lengths, in logical pixels)
    /// starting at `offset` along each subpath.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::StrokeStyle;
    /// let dashes = [6.0, 3.0];
    /// let style = StrokeStyle::new(1.5).dash(&dashes, 1.0);
    /// assert_eq!(style.width(), 1.5);
    /// ```
    #[must_use]
    pub const fn dash<'b>(self, dashes: &'b [f32], offset: f32) -> StrokeStyle<'b> {
        StrokeStyle {
            width: self.width,
            cap: self.cap,
            join: self.join,
            miter_limit: self.miter_limit,
            dashes,
            dash_offset: offset,
        }
    }

    /// Returns the stroke width in logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::StrokeStyle;
    /// assert_eq!(StrokeStyle::new(3.0).width(), 3.0);
    /// ```
    pub const fn width(&self) -> f32 {
        self.width
    }

    /// The stroke of `points` in physical pixels, dashes scaled into `scaled_dashes`.
    pub(crate) fn to_zeno<'b>(
        self,
        scale: f32,
        scaled_dashes: &'b mut Vec<f32>,
        points: &[Point],
    ) -> zeno::Stroke<'b> {
        let mut stroke = zeno::Stroke::new(self.width * scale);
        stroke.scale(false);
        stroke.cap(self.cap.to_zeno());
        stroke.join(self.join.to_zeno());
        stroke.miter_limit(self.miter_limit);
        // Dashing walks the whole path however little of it shows: too many dashes stroke solid.
        let period: f32 = self.dashes.iter().sum();
        let length =
            || -> f32 { points.windows(2).map(|p| (p[1].x - p[0].x).hypot(p[1].y - p[0].y)).sum() };
        if !self.dashes.is_empty() && length() / period <= MAX_DASHES {
            scaled_dashes.clear();
            scaled_dashes.extend(self.dashes.iter().map(|&d| d * scale));
            stroke.dash(scaled_dashes.as_slice(), self.dash_offset * scale);
        }
        stroke
    }
}

mod list;
mod path;
mod raster;
mod stroke;

pub(crate) use list::Paint;
pub use list::PathList;
pub use path::Path;
pub(crate) use path::push_rounded_rect;
pub(crate) use raster::{
    draw_strokes_direct, raster_bounds, rasterize_stroke_mask, rasterize_to_canvas,
};
pub(crate) use stroke::{VectorScratch, with_dots};
