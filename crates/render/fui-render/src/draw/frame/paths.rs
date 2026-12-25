//! 路径、渐变、多边形与阴影绘制。

use super::*;

impl Frame<'_> {
    /// Draws lines, circles and arcs with a pen `width` logical pixels wide.
    ///
    /// Icon-sized sets are cached as coverage masks, with the same result as direct stroking.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Stroke};
    /// # fui_render::doctest::frame(|frame| {
    /// use std::f32::consts::PI;
    ///
    /// let shapes = [
    ///     Stroke::Line(10.0, 10.0, 50.0, 10.0),
    ///     Stroke::Circle(30.0, 40.0, 12.0),
    ///     Stroke::Arc(80.0, 40.0, 12.0, -PI, 0.0),
    /// ];
    /// let clip = frame.bounds();
    /// frame.stroke(&shapes, 2.0, Color::hex(0x18181b), clip);
    /// # });
    /// ```
    pub fn stroke(&mut self, shapes: &[Stroke], width: f32, color: Color, clip: Rect) {
        let color = self.faded(color);
        if color.a <= 0.0 || width.is_nan() || width <= 0.0 {
            return;
        }

        let (clip, shift) = (self.clip(clip), self.shift);
        let bounds = stroke_area(shapes, width, self.scale)
            .map_or(clip, |area| area.translate(shift).intersect(clip));
        self.settle(bounds);
        match self.strokes.get(shapes, width, self.scale, &mut self.scratch.vector) {
            // Stroke coverage is linear: no text gamma.
            Some((area, mask)) => {
                (self.canvas).coverage(area.translate(shift), mask, color.argb(), clip);
            }
            None => {
                let vector = &mut self.scratch.vector;
                (self.canvas).stroke(shapes, width, self.scale, shift, color.argb(), clip, vector);
            }
        }
    }

    /// Fills `path` (logical pixels) with `color` inside `clip`, using `rule`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, FillRule, Path};
    /// # fui_render::doctest::frame(|frame| {
    /// let mut path = Path::new();
    /// path.move_to(10.0, 50.0).quad_to(50.0, 10.0, 90.0, 50.0).close();
    /// let clip = frame.bounds();
    /// frame.fill_path(&path, FillRule::NonZero, Color::hex(0x2563eb), clip);
    /// # });
    /// ```
    pub fn fill_path(&mut self, path: &Path, rule: FillRule, color: Color, clip: Rect) {
        self.draw_path(path.data(), (0.0, 0.0), Paint::Fill(rule), color, clip);
    }

    /// Strokes `path` (logical pixels) with `style` and `color` inside `clip`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, LineCap, LineJoin, Path, StrokeStyle};
    /// # fui_render::doctest::frame(|frame| {
    /// let mut path = Path::new();
    /// path.move_to(10.0, 30.0).cubic_to(30.0, 10.0, 70.0, 50.0, 90.0, 30.0);
    /// let style = StrokeStyle::new(2.0).cap(LineCap::Round).join(LineJoin::Round);
    /// let clip = frame.bounds();
    /// frame.stroke_path(&path, style, Color::hex(0x18181b), clip);
    /// # });
    /// ```
    pub fn stroke_path(&mut self, path: &Path, style: StrokeStyle<'_>, color: Color, clip: Rect) {
        self.draw_path(path.data(), (0.0, 0.0), Paint::Stroke(style), color, clip);
    }

    /// Strokes the outline of `rect` rounded by `radius` (one or per corner) with `style` and
    /// `color` inside `clip`, as one closed path: dashes run on around the corners.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect, StrokeStyle};
    /// # fui_render::doctest::frame(|frame| {
    /// // A dashed drop zone.
    /// let zone = Rect::new(10.0, 10.0, 200.0, 80.0);
    /// let dashes = [6.0, 4.0];
    /// let style = StrokeStyle::new(1.5).dash(&dashes, 0.0);
    /// frame.stroke_rounded(zone, 8.0, style, Color::hex(0xa1a1aa), frame.bounds());
    /// # });
    /// ```
    pub fn stroke_rounded(
        &mut self,
        rect: Rect,
        radius: impl Into<Corners>,
        style: StrokeStyle<'_>,
        color: Color,
        clip: Rect,
    ) {
        let color = self.faded(color);
        if color.a <= 0.0 || rect.w < 0.0 || rect.h < 0.0 {
            return;
        }
        let vector = &mut self.scratch.vector;
        let (mut verbs, mut points) = (take(&mut vector.verbs), take(&mut vector.points));
        verbs.clear();
        points.clear();
        push_rounded_rect(rect, radius.into(), &mut verbs, &mut points);
        let data = (points.as_slice(), verbs.as_slice());
        let ink = Ink::Color(color.argb());
        self.raster_path(data, (0.0, 0.0), Paint::Stroke(style), ink, clip);
        let vector = &mut self.scratch.vector;
        (vector.verbs, vector.points) = (verbs, points);
    }

    /// Fills `path` (logical pixels) inside `clip`, using `rule`, with a gradient of `stops` laid
    /// out over `area` as `shape`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, ColorStop, FillRule, GradientShape, Path, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// // The area under a curve, fading downward.
    /// let mut path = Path::new();
    /// path.move_to(0.0, 80.0).quad_to(50.0, 0.0, 100.0, 60.0).line_to(100.0, 80.0).close();
    /// let blue = Color::hex(0x2563eb);
    /// let fade = [ColorStop::new(blue.alpha(0.4), 0.0), ColorStop::new(blue.alpha(0.0), 1.0)];
    /// let (down, area) = (GradientShape::Linear(180.0), Rect::new(0.0, 0.0, 100.0, 80.0));
    /// frame.fill_path_gradient(&path, FillRule::NonZero, down, &fade, area, frame.bounds());
    /// # });
    /// ```
    pub fn fill_path_gradient(
        &mut self,
        path: &Path,
        rule: FillRule,
        shape: GradientShape,
        stops: &[ColorStop],
        area: Rect,
        clip: Rect,
    ) {
        let paint = Paint::Fill(rule);
        self.draw_path_gradient(path.data(), (0.0, 0.0), paint, (shape, stops, area), clip);
    }

    /// Fills `rect`, rounded by `radius` (one or per corner), with a gradient of `stops` laid out
    /// over it as `shape`, inside `clip`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, ColorStop, GradientShape, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// let banner = Rect::new(10.0, 10.0, 200.0, 60.0);
    /// let sky = [
    ///     ColorStop::new(Color::hex(0x2563eb), 0.0),
    ///     ColorStop::new(Color::hex(0x7c3aed), 1.0),
    /// ];
    /// frame.fill_gradient(banner, 8.0, GradientShape::Linear(135.0), &sky, frame.bounds());
    /// # });
    /// ```
    pub fn fill_gradient(
        &mut self,
        rect: Rect,
        radius: impl Into<Corners>,
        shape: GradientShape,
        stops: &[ColorStop],
        clip: Rect,
    ) {
        if rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }
        let ramp = self.ramp(stops);
        if !clear(&ramp) {
            let area = self.area(rect);
            let clip = self.clip(clip);
            self.settle(area.intersect(clip));
            let radii = self.physical(radius.into());
            let shade = self.shade(&ramp, shape, rect);
            self.canvas.shade_rect(area, radii, shade, clip);
        }
        self.scratch.ramp = ramp;
    }

    /// The color table of `stops` at the frame's opacity, in the reused buffer; put it back after.
    pub(super) fn ramp(&mut self, stops: &[ColorStop]) -> Vec<Fine> {
        let mut ramp = take(&mut self.scratch.ramp);
        gradient::ramp(stops, |c| self.faded(c), &mut ramp);
        ramp
    }

    /// `ramp` laid out over `rect` (logical pixels) as `shape`.
    pub(super) fn shade<'r>(
        &self,
        ramp: &'r [Fine],
        shape: GradientShape,
        rect: Rect,
    ) -> Shade<'r> {
        let area = self.area(rect);
        let s = self.scale;
        // Unshifted and unrounded.
        let exact = Rect::new(rect.x * s, rect.y * s, rect.w * s, rect.h * s);
        Shade {
            ramp,
            layout: Layout::new(shape, exact),
            shift: self.shift,
            origin: (area.x0, area.y0),
        }
    }

    /// Paints the path `data` moved by `offset` logical pixels.
    pub(crate) fn draw_path(
        &mut self,
        data: (&[zeno::Point], &[zeno::Verb]),
        offset: (f32, f32),
        paint: Paint<'_>,
        color: Color,
        clip: Rect,
    ) {
        let color = self.faded(color);
        if color.a > 0.0 {
            self.raster_path(data, offset, paint, Ink::Color(color.argb()), clip);
        }
    }

    /// Paints the path `data` moved by `offset` logical pixels with a gradient of `stops` laid out
    /// over `area`, moved too, as `shape`.
    pub(crate) fn draw_path_gradient(
        &mut self,
        data: (&[zeno::Point], &[zeno::Verb]),
        offset: (f32, f32),
        paint: Paint<'_>,
        (shape, stops, area): (GradientShape, &[ColorStop], Rect),
        clip: Rect,
    ) {
        let area = Rect::new(area.x + offset.0, area.y + offset.1, area.w, area.h);
        let ramp = self.ramp(stops);
        if !clear(&ramp) {
            let shade = self.shade(&ramp, shape, area);
            self.raster_path(data, offset, paint, Ink::Shade(shade), clip);
        }
        self.scratch.ramp = ramp;
    }

    pub(super) fn raster_path(
        &mut self,
        data: (&[zeno::Point], &[zeno::Verb]),
        offset: (f32, f32),
        paint: Paint<'_>,
        ink: Ink<'_>,
        clip: Rect,
    ) {
        let thin = |s: StrokeStyle<'_>| s.width().is_nan() || s.width() <= 0.0;
        if matches!(paint, Paint::Stroke(s) if thin(s)) {
            return;
        }
        let s = self.scale;
        // Taken from the scratch buffers while a path with dots is drawn from them.
        let vector = &mut self.scratch.vector;
        let (mut verbs, mut points) = (take(&mut vector.verbs), take(&mut vector.points));
        let dotted =
            matches!(paint, Paint::Stroke(_)) && with_dots(data, s, &mut verbs, &mut points);
        let data = if dotted {
            (points.as_slice(), verbs.as_slice())
        } else {
            data
        };
        self.raster(data, offset, paint, ink, clip);
        let vector = &mut self.scratch.vector;
        (vector.verbs, vector.points) = (verbs, points);
    }

    pub(super) fn raster(
        &mut self,
        data: (&[zeno::Point], &[zeno::Verb]),
        offset: (f32, f32),
        paint: Paint<'_>,
        ink: Ink<'_>,
        clip: Rect,
    ) {
        let s = self.scale;
        let (clip_px, shift) = (self.clip(clip), self.shift);
        let transform = zeno::Transform::new(s, 0.0, 0.0, s, offset.0 * s, offset.1 * s);
        let vector = &mut self.scratch.vector;
        let style = paint.to_zeno(s, &mut vector.dashes, data.0);
        let Some(bounds) = raster_bounds(data, style, transform, &mut vector.zeno) else {
            return;
        };
        let Some(visible) = self.canvas.visible(bounds.translate(shift), clip_px) else {
            return;
        };
        self.settle(visible);
        let vector = &mut self.scratch.vector;
        let style = paint.to_zeno(s, &mut vector.dashes, data.0);
        let (zeno, mask) = (&mut vector.zeno, &mut vector.mask);
        let canvas = &mut self.canvas;
        rasterize_to_canvas(
            canvas, data, style, transform, shift, ink, visible, zeno, mask,
        );
    }

    /// Fills the convex polygon `points` (logical pixels) with antialiased edges.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Color;
    /// # fui_render::doctest::frame(|frame| {
    /// // A triangle pointing down.
    /// let clip = frame.bounds();
    /// frame.polygon(&[(10.0, 10.0), (30.0, 10.0), (20.0, 22.0)], Color::hex(0x71717a), clip);
    /// # });
    /// ```
    pub fn polygon(&mut self, points: &[(f32, f32)], color: Color, clip: Rect) {
        let color = self.faded(color);
        if color.a <= 0.0 {
            return;
        }
        let s = self.scale;
        let (clip, shift) = (self.clip(clip), self.shift);
        let scaled = &mut self.scratch.points;
        scaled.clear();
        scaled.extend(points.iter().map(|&(x, y)| (x * s, y * s)));
        // Only glyphs under the polygon, not under all of the clip, are drawn before it.
        let none = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let (x0, y0, x1, y1) = scaled.iter().fold(none, |(x0, y0, x1, y1), &(x, y)| {
            (x0.min(x), y0.min(y), x1.max(x), y1.max(y))
        });
        // Kept where moving it cannot overflow.
        let px = |v: f32| v.clamp(-1e9, 1e9) as i32;
        let area = IRect {
            x0: px(x0.floor()),
            y0: px(y0.floor()),
            x1: px(x1.ceil()),
            y1: px(y1.ceil()),
        };
        self.settle(area.translate(shift).intersect(clip));
        let Scratch {
            points: scaled,
            cover,
            ..
        } = &mut *self.scratch;
        self.canvas.polygon(scaled, shift, color.argb(), clip, cover);
    }

    /// Draws a soft shadow of a rounded rectangle, moved down by `offset` and spread by `blur`
    /// (logical pixels).
    ///
    /// Pixels in `covered` ([`Frame::covered`]), hidden by the card on top, are skipped.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// let panel = Rect::new(40.0, 40.0, 200.0, 100.0);
    /// frame.shadow(panel, 10.0, 16.0, 4.0, Color::hex(0x000000).alpha(0.12), None);
    /// frame.rounded(panel, 10.0, Color::hex(0xffffff));
    /// # });
    /// ```
    pub fn shadow(
        &mut self,
        rect: Rect,
        radius: impl Into<Corners>,
        blur: f32,
        offset: f32,
        color: Color,
        covered: Option<Covered>,
    ) {
        let color = self.faded(color);
        if color.a <= 0.0 {
            return;
        }
        let area = self.area(Rect::new(rect.x, rect.y + offset, rect.w, rect.h));
        let clip = self.limit;
        let reach = pixel((blur * self.scale).ceil()) + 1;
        let spread = IRect {
            x0: area.x0 - reach,
            y0: area.y0 - reach,
            x1: area.x1 + reach,
            y1: area.y1 + reach,
        };
        self.settle(spread.intersect(clip));
        let radii = self.physical(radius.into());
        self.canvas.shadow(area, radii, blur * self.scale, color.argb(), clip, covered);
    }
}
