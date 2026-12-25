//! 路径记录、圆弧近似与圆角矩形轮廓。

use super::*;

/// A 2D vector path in logical pixels: subpaths of lines, Bézier curves and circular arcs.
///
/// [`Path::clear`] keeps its buffers, so a path kept across frames is rebuilt without allocating.
/// A path reaching more than 8,000,000 physical pixels from the origin is not drawn.
///
/// # Examples
///
/// ```
/// # use fui_render::{Color, FillRule, Path};
/// # fui_render::doctest::frame(|frame| {
/// let mut path = Path::new();
/// path.move_to(20.0, 60.0)
///     .quad_to(60.0, 10.0, 100.0, 60.0)
///     .close();
/// let clip = frame.bounds();
/// frame.fill_path(&path, FillRule::NonZero, Color::hex(0x2563eb), clip);
/// # });
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Path {
    verbs: Vec<Verb>,
    points: Vec<Point>,
    /// A subpath is open: segments continue it instead of starting one.
    open: bool,
}

impl Path {
    /// An empty path.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Path;
    /// assert!(Path::new().is_empty());
    /// ```
    #[must_use]
    pub const fn new() -> Path {
        Path {
            verbs: Vec::new(),
            points: Vec::new(),
            open: false,
        }
    }

    /// Empties the path, keeping its buffers.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Path;
    /// let mut path = Path::new();
    /// path.move_to(0.0, 0.0).line_to(10.0, 10.0);
    /// path.clear();
    /// assert!(path.is_empty());
    /// ```
    pub fn clear(&mut self) {
        self.verbs.clear();
        self.points.clear();
        self.open = false;
    }

    /// Whether nothing was added since it was made or cleared.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Path;
    /// let mut path = Path::new();
    /// path.move_to(1.0, 2.0);
    /// assert!(!path.is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.verbs.is_empty()
    }

    /// Starts a subpath at `(x, y)`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Path;
    /// let mut path = Path::new();
    /// path.move_to(10.0, 20.0).line_to(40.0, 20.0);
    /// ```
    pub fn move_to(&mut self, x: f32, y: f32) -> &mut Self {
        self.verbs.push(Verb::MoveTo);
        self.points.push(Point::new(x, y));
        self.open = true;
        self
    }

    /// Adds a line to `(x, y)`, or starts a subpath there when none is open.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Path;
    /// let mut path = Path::new();
    /// path.move_to(0.0, 0.0).line_to(20.0, 10.0);
    /// ```
    pub fn line_to(&mut self, x: f32, y: f32) -> &mut Self {
        if !self.open {
            return self.move_to(x, y);
        }
        self.verbs.push(Verb::LineTo);
        self.points.push(Point::new(x, y));
        self
    }

    /// Adds a quadratic Bézier curve through control point `(cx, cy)` to `(x, y)`. With no
    /// subpath open, one starts at the control point.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Path;
    /// let mut path = Path::new();
    /// path.move_to(0.0, 20.0).quad_to(20.0, 0.0, 40.0, 20.0);
    /// ```
    pub fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) -> &mut Self {
        if !self.open {
            self.move_to(cx, cy);
        }
        self.verbs.push(Verb::QuadTo);
        self.points.extend([Point::new(cx, cy), Point::new(x, y)]);
        self
    }

    /// Adds a cubic Bézier curve through control points `(c1x, c1y)` and `(c2x, c2y)` to
    /// `(x, y)`. With no subpath open, one starts at the first control point.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Path;
    /// let mut path = Path::new();
    /// path.move_to(0.0, 20.0)
    ///     .cubic_to(10.0, 0.0, 30.0, 40.0, 40.0, 20.0);
    /// ```
    pub fn cubic_to(
        &mut self,
        c1x: f32,
        c1y: f32,
        c2x: f32,
        c2y: f32,
        x: f32,
        y: f32,
    ) -> &mut Self {
        if !self.open {
            self.move_to(c1x, c1y);
        }
        self.verbs.push(Verb::CurveTo);
        let (c1, c2) = (Point::new(c1x, c1y), Point::new(c2x, c2y));
        self.points.extend([c1, c2, Point::new(x, y)]);
        self
    }

    /// Adds a circular arc around `center` from angle `from` to `to`, in radians: 0 points right
    /// and, as y points down, a growing angle turns clockwise. A line joins it to an open
    /// subpath; otherwise a subpath starts where it does.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::f32::consts::PI;
    /// # use fui_render::Path;
    /// let mut path = Path::new();
    /// path.arc((30.0, 30.0), 16.0, -PI, 0.0);
    /// ```
    pub fn arc(&mut self, center: (f32, f32), radius: f32, from: f32, to: f32) -> &mut Self {
        let len = self.verbs.len();
        push_arc(
            &mut self.verbs,
            &mut self.points,
            center,
            radius,
            from,
            to,
            self.open,
            false,
        );
        self.open |= self.verbs.len() > len;
        self
    }

    /// Closes the open subpath with a line back to its start.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Path;
    /// let mut path = Path::new();
    /// path.move_to(0.0, 0.0).line_to(20.0, 0.0).line_to(10.0, 20.0).close();
    /// ```
    pub fn close(&mut self) -> &mut Self {
        if self.open {
            self.verbs.push(Verb::Close);
            self.open = false;
        }
        self
    }

    /// Adds the outline of `rect` rounded by `radius`, one or per corner, as a closed subpath.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Path;
    /// # use fui_render::Rect;
    /// // A tab: only the top corners rounded.
    /// let mut tab = Path::new();
    /// tab.rounded_rect(Rect::new(0.0, 0.0, 80.0, 30.0), [6.0, 6.0, 0.0, 0.0]);
    /// ```
    pub fn rounded_rect(&mut self, rect: Rect, radius: impl Into<Corners>) -> &mut Self {
        push_rounded_rect(rect, radius.into(), &mut self.verbs, &mut self.points);
        self.open = false;
        self
    }

    pub(crate) fn data(&self) -> (&[Point], &[Verb]) {
        (&self.points, &self.verbs)
    }
}

/// Appends the geometry of `path`.
pub(super) fn copy(path: &Path) -> impl FnOnce(&mut Vec<Verb>, &mut Vec<Point>) + '_ {
    |verbs, points| {
        verbs.extend_from_slice(&path.verbs);
        points.extend_from_slice(&path.points);
    }
}

/// Appends a circular arc approximated with at most 4 cubic Bézier segments (max 90° each).
///
/// When `connect` is true, connects with `LineTo` from the current point; otherwise starts a new
/// subpath with `MoveTo`. When `close_full` is true and the arc covers a full turn, closes the
/// loop so stroked circles have no cap seam.
#[allow(clippy::too_many_arguments)]
pub(super) fn push_arc(
    verbs: &mut Vec<Verb>,
    points: &mut Vec<Point>,
    (cx, cy): (f32, f32),
    radius: f32,
    from: f32,
    to: f32,
    connect: bool,
    close_full: bool,
) {
    if !radius.is_finite() || radius < 0.0 || !from.is_finite() || !to.is_finite() {
        return;
    }
    if radius == 0.0 {
        let p = Point::new(cx, cy);
        if connect {
            verbs.push(Verb::LineTo);
            points.push(p);
        } else {
            verbs.push(Verb::MoveTo);
            points.push(p);
            verbs.push(Verb::LineTo);
            points.push(p);
        }
        return;
    }
    let mut span = to - from;
    let from = from.rem_euclid(TAU) % TAU;
    let full = span.abs() >= TAU - 1e-4;
    if full {
        span = if span >= 0.0 { TAU } else { -TAU };
    }
    let (s0, c0) = from.sin_cos();
    let start = Point::new(cx + radius * c0, cy + radius * s0);
    if connect {
        verbs.push(Verb::LineTo);
    } else {
        verbs.push(Verb::MoveTo);
    }
    points.push(start);

    if span == 0.0 {
        if !connect {
            verbs.push(Verb::LineTo);
            points.push(start);
        }
        return;
    }

    let segments = (span.abs() / FRAC_PI_2 - 1e-4).ceil().max(1.0) as usize;
    let step = span / segments as f32;
    let k = (4.0 / 3.0) * (step / 4.0).tan();

    let (mut sin0, mut cos0) = (s0, c0);
    let mut p0 = start;
    for i in 0..segments {
        let last = i + 1 == segments;
        let a1 = from + (i + 1) as f32 * step;
        let (sin1, cos1) = if full && last { (s0, c0) } else { a1.sin_cos() };
        let p3 = if full && last {
            start
        } else {
            Point::new(cx + radius * cos1, cy + radius * sin1)
        };
        let cp1 = Point::new(p0.x - k * radius * sin0, p0.y + k * radius * cos0);
        let cp2 = Point::new(p3.x + k * radius * sin1, p3.y - k * radius * cos1);
        verbs.push(Verb::CurveTo);
        points.push(cp1);
        points.push(cp2);
        points.push(p3);
        (sin0, cos0, p0) = (sin1, cos1, p3);
    }
    if full && close_full {
        verbs.push(Verb::Close);
    }
}

/// Appends the outline of `rect` rounded by `radius`, each capped at half the short side, as one
/// closed subpath, starting where the top left corner ends.
pub(crate) fn push_rounded_rect(
    rect: Rect,
    radius: Corners,
    verbs: &mut Vec<Verb>,
    points: &mut Vec<Point>,
) {
    let limit = (rect.w.min(rect.h) / 2.0).max(0.0);
    let [tl, tr, br, bl] = radius.to_array().map(|r| r.clamp(0.0, limit));
    let (x0, y0, x1, y1) = (rect.x, rect.y, rect.right(), rect.bottom());
    let quarter = std::f32::consts::FRAC_PI_2;
    verbs.push(Verb::MoveTo);
    points.push(Point::new(x0 + tl, y0));
    for (r, (cx, cy), from, (x, y)) in [
        (tr, (x1 - tr, y0 + tr), -quarter, (x1 - tr, y0)),
        (br, (x1 - br, y1 - br), 0.0, (x1, y1 - br)),
        (bl, (x0 + bl, y1 - bl), quarter, (x0 + bl, y1)),
        (tl, (x0 + tl, y0 + tl), 2.0 * quarter, (x0, y0 + tl)),
    ] {
        verbs.push(Verb::LineTo);
        points.push(Point::new(x, y));
        if r > 0.0 {
            push_arc(
                verbs,
                points,
                (cx, cy),
                r,
                from,
                from + quarter,
                true,
                false,
            );
        }
    }
    verbs.push(Verb::Close);
}
