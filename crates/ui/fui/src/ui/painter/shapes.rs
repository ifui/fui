//! 画布的基础图形绘制：矩形、圆角、渐变、路径与图标笔画入队。

use super::*;

impl<'p> Painter<'p> {
    /// Fills a rectangle.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Rect;
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(100, 20).paint(|p| {
    ///     let accent = p.theme().accent;
    ///     p.rect(Rect::new(0.0, 8.0, 100.0, 4.0), accent);
    /// });
    /// # });
    /// ```
    pub fn rect(&mut self, rect: Rect, color: Color) {
        self.cmds.push(Cmd::Rect {
            rect,
            color,
            radius: 0.0,
        });
    }

    /// Fills a rectangle rounded by `radius`, one or per corner ([`Corners`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Rect;
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(140, 24).paint(|p| {
    ///     let accent = p.theme().accent;
    ///     p.rounded(Rect::new(0.0, 0.0, 60.0, 24.0), 12.0, accent);
    ///     // Only the top corners rounded.
    ///     p.rounded(Rect::new(80.0, 0.0, 60.0, 24.0), [8.0, 8.0, 0.0, 0.0], accent);
    /// });
    /// # });
    /// ```
    pub fn rounded(&mut self, rect: Rect, radius: impl Into<Corners>, color: Color) {
        let radius = radius.into();
        let [first, rest @ ..] = radius.to_array();
        if rest.iter().all(|&r| r == first) {
            self.cmds.push(Cmd::Rect {
                rect,
                color,
                radius: first,
            });
        } else {
            let drawn = self.paths.fill_rounded(rect, radius, color);
            self.push_path(drawn);
        }
    }

    /// Fills a rectangle rounded by `radius`, one or per corner, with a gradient of `stops` laid
    /// out over it as `shape`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{ColorStop, GradientShape, Rect};
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(160, 40).paint(|p| {
    ///     let accent = p.theme().accent;
    ///     let fade = [ColorStop::new(accent, 0.0), ColorStop::new(accent.alpha(0.0), 1.0)];
    ///     let bar = Rect::new(0.0, 0.0, 160.0, 40.0);
    ///     p.fill_gradient(bar, 8.0, GradientShape::Linear(90.0), &fade);
    /// });
    /// # });
    /// ```
    pub fn fill_gradient(
        &mut self,
        rect: Rect,
        radius: impl Into<Corners>,
        shape: GradientShape,
        stops: &[ColorStop],
    ) {
        let drawn = (self.paths).fill_rounded_gradient(rect, radius.into(), (shape, stops));
        self.push_path(drawn);
    }

    /// Draws a line `width` wide with round ends.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(100, 20).paint(|p| {
    ///     let border = p.theme().border_strong;
    ///     p.line((0.0, 10.0), (100.0, 10.0), 1.0, border);
    /// });
    /// # });
    /// ```
    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), width: f32, color: Color) {
        self.cmds.push(Cmd::Line {
            from,
            to,
            width,
            color,
        });
    }

    /// Draws a circle outline `width` wide.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(24, 24).paint(|p| {
    ///     let accent = p.theme().accent;
    ///     p.circle((12.0, 12.0), 9.0, 2.0, accent);
    /// });
    /// # });
    /// ```
    pub fn circle(&mut self, center: (f32, f32), radius: f32, width: f32, color: Color) {
        self.cmds.push(Cmd::Circle {
            center,
            radius,
            width,
            color,
        });
    }

    /// Fills `path` with `color`, inside by `rule`. Its coordinates are from the canvas's top
    /// left.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{FillRule, Path};
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(120, 60).paint(|p| {
    ///     let mut path = Path::new();
    ///     path.move_to(10.0, 50.0).quad_to(60.0, 5.0, 110.0, 50.0).close();
    ///     let accent = p.theme().accent;
    ///     p.fill_path(&path, FillRule::NonZero, accent);
    /// });
    /// # });
    /// ```
    pub fn fill_path(&mut self, path: &Path, rule: FillRule, color: Color) {
        let drawn = self.paths.fill(path, rule, color);
        self.push_path(drawn);
    }

    /// Fills `path` using `rule` with a gradient of `stops` laid out over `area` as `shape`.
    /// Coordinates are from the canvas's top left.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{ColorStop, FillRule, GradientShape, Path, Rect};
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(120, 60).paint(|p| {
    ///     // The area under a curve, fading downward.
    ///     let mut area = Path::new();
    ///     area.move_to(0.0, 60.0).quad_to(60.0, 0.0, 120.0, 40.0).line_to(120.0, 60.0).close();
    ///     let accent = p.theme().accent;
    ///     let fade = [ColorStop::new(accent.alpha(0.4), 0.0), ColorStop::new(accent.alpha(0.0), 1.0)];
    ///     let (down, bounds) = (GradientShape::Linear(180.0), Rect::new(0.0, 0.0, 120.0, 60.0));
    ///     p.fill_path_gradient(&area, FillRule::NonZero, down, &fade, bounds);
    /// });
    /// # });
    /// ```
    pub fn fill_path_gradient(
        &mut self,
        path: &Path,
        rule: FillRule,
        shape: GradientShape,
        stops: &[ColorStop],
        area: Rect,
    ) {
        let drawn = self.paths.fill_gradient(path, rule, (shape, stops), area);
        self.push_path(drawn);
    }

    /// Strokes `path` with `style` and `color`. Its coordinates are from the canvas's top left.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{LineCap, Path, StrokeStyle};
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(120, 60).paint(|p| {
    ///     let mut path = Path::new();
    ///     path.move_to(10.0, 30.0).cubic_to(40.0, 5.0, 80.0, 55.0, 110.0, 30.0);
    ///     let dashes = [8.0, 4.0];
    ///     let style = StrokeStyle::new(2.0).cap(LineCap::Round).dash(&dashes, 0.0);
    ///     let accent = p.theme().accent;
    ///     p.stroke_path(&path, style, accent);
    /// });
    /// # });
    /// ```
    pub fn stroke_path(&mut self, path: &Path, style: StrokeStyle<'_>, color: Color) {
        let drawn = self.paths.stroke(path, style, color);
        self.push_path(drawn);
    }

    pub(super) fn push_path(&mut self, (index, hash): (u32, u64)) {
        *self.replay_path = Some(PathList::draw);
        let hash = [hash as u32, (hash >> 32) as u32];
        self.cmds.push(Cmd::Path { index, hash });
    }
}
