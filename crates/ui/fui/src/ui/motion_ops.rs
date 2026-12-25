//! 声明式动画、弹簧与吸附。

use super::*;

impl<'a> Ui<'a> {
    /// Returns a value easing towards `target` (0–1) over the theme's motion duration, per `key`.
    ///
    /// Requests redraws until it arrives.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Rect;
    /// # let mut open = false;
    /// # fui::doctest::show(move |ui| {
    /// ui.checkbox(&mut open, "Expand");
    /// let t = ui.animate("bar", if open { 1.0 } else { 0.0 });
    /// ui.canvas(200, 8).paint(|p| {
    ///     let accent = p.theme().accent;
    ///     p.rect(Rect::new(0.0, 0.0, 200.0 * t, 8.0), accent);
    /// });
    /// # });
    /// ```
    pub fn animate(&mut self, key: impl Hash, target: f32) -> f32 {
        let id = self.parent.with(("animate", key));
        self.ctx.animate(id, 0, target)
    }

    /// Like [`Ui::animate`], with its own duration and curve.
    ///
    /// A change across the whole range, 0 to 1, takes `motion.seconds`; a shorter one takes
    /// less. A theme with `motion` 0 turns it off too.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Motion, Rect};
    /// # let mut open = false;
    /// # fui::doctest::show(move |ui| {
    /// ui.checkbox(&mut open, "Show panel");
    /// let slide = Motion::new(0.18).cubic_bezier(0.2, 0.0, 0.0, 1.0);
    /// let t = ui.animate_with("panel", if open { 1.0 } else { 0.0 }, slide);
    /// ui.canvas(200, 8).paint(|p| {
    ///     let accent = p.theme().accent;
    ///     p.rect(Rect::new(0.0, 0.0, 200.0 * t, 8.0), accent);
    /// });
    /// # });
    /// ```
    pub fn animate_with(&mut self, key: impl Hash, target: f32, motion: Motion) -> f32 {
        let id = self.parent.with(("animate", key));
        self.ctx.animate_with(id, 0, target, motion)
    }

    /// Moves a value toward `target` with a critically damped spring, keeping its velocity when
    /// the target changes. A new key starts at `target`; a theme with `motion` 0 snaps to it.
    ///
    /// The value is a scalar in whatever units the caller uses, such as logical pixels. Redraws
    /// are requested only until it settles.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Rect;
    /// # let mut selected = 0;
    /// # fui::doctest::show(move |ui| {
    /// let target = 60.0 * selected as f32;
    /// let x = ui.spring("marker", target);
    /// ui.canvas(200, 8).paint(|p| {
    ///     let accent = p.theme().accent;
    ///     p.rect(Rect::new(x, 0.0, 8.0, 8.0), accent);
    /// });
    /// # });
    /// ```
    pub fn spring(&mut self, key: impl Hash, target: f32) -> f32 {
        self.spring_with(key, target, Spring::critically_damped())
    }

    /// Like [`Ui::spring`], with its own [`Spring`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Rect, Spring};
    /// # let mut open = false;
    /// # fui::doctest::show(move |ui| {
    /// ui.checkbox(&mut open, "Show details");
    /// let spring = Spring::critically_damped().frequency(30.0);
    /// let y = ui.spring_with("details", if open { 0.0 } else { -40.0 }, spring);
    /// ui.canvas(200, 8).paint(|p| {
    ///     let accent = p.theme().accent;
    ///     p.rect(Rect::new(0.0, y + 40.0, 200.0, 8.0), accent);
    /// });
    /// # });
    /// ```
    pub fn spring_with(&mut self, key: impl Hash, target: f32, spring: Spring) -> f32 {
        let id = self.parent.with(("spring", key));
        self.ctx.spring_with(id, target, spring)
    }

    /// Places the spring under `key` at `value`, at rest, clearing its velocity. Use it when a
    /// custom widget takes over direct manipulation, then call [`Ui::spring`] again when it
    /// lets go.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Rect;
    /// # let mut dragging = false;
    /// # let pointer_x = 40.0;
    /// # fui::doctest::show(move |ui| {
    /// let x = if dragging {
    ///     ui.snap_spring("marker", pointer_x)
    /// } else {
    ///     ui.spring("marker", 60.0)
    /// };
    /// ui.canvas(200, 8).paint(|p| {
    ///     let accent = p.theme().accent;
    ///     p.rect(Rect::new(x, 0.0, 8.0, 8.0), accent);
    /// });
    /// # });
    /// ```
    pub fn snap_spring(&mut self, key: impl Hash, value: f32) -> f32 {
        let id = self.parent.with(("spring", key));
        self.ctx.snap_spring(id, value);
        value
    }
}
