//! 与屏幕相关的窗口操作：位置、尺寸、显示器列表与所在屏幕、最小化。

use super::*;

impl Ui<'_> {
    /// Returns where the window is on the screen: its top left corner, with the title bar, in
    /// logical pixels, as [`Options::position`] takes it. Keep it to open the window at the same
    /// place the next time. `None` where the system does not tell: on Wayland, the web and mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut saved = None;
    /// # fui::doctest::show(move |ui| {
    /// if let Some(position) = ui.window_position() {
    ///     saved = Some((position, ui.window_size()));
    /// }
    /// # });
    /// ```
    pub fn window_position(&self) -> Option<(f32, f32)> {
        self.ctx.position_read.set(true);
        self.ctx.window_position
    }

    /// Returns the screens, the main one among them, read when first asked for and again when
    /// screens are connected, removed or rearranged, or their work areas change. Empty where the
    /// system does not tell: on the web and mobile, and without a window.
    ///
    /// # Examples
    ///
    /// ```
    /// # let saved = (2400.0, 300.0);
    /// # fui::doctest::show(move |ui| {
    /// // Back from a screen that is no longer connected.
    /// let monitors = ui.monitors();
    /// let shown = monitors.iter().any(|m| m.work_area.contains(saved.0, saved.1));
    /// if !monitors.is_empty() && !shown {
    ///     ui.set_window_position(64, 64);
    /// }
    /// # });
    /// ```
    pub fn monitors(&self) -> &[Monitor] {
        self.screens().map_or(&[], |(monitors, _)| monitors)
    }

    /// Returns the screen the window is on, the one with most of it. `None` where
    /// [`monitors`](Self::monitors) is empty.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if let Some(monitor) = ui.window_monitor() {
    ///     let (w, h) = (monitor.work_area.w * 0.8, monitor.work_area.h * 0.8);
    ///     ui.set_window_size(w, h);
    /// }
    /// # });
    /// ```
    pub fn window_monitor(&self) -> Option<Monitor> {
        let bounds = platform::screens::bounds(&self.ctx.native.as_ref()?.current_monitor()?);
        let (monitors, physical) = self.screens()?;
        let at = physical.iter().position(|&b| b == bounds)?;
        monitors.get(at).copied()
    }

    /// The screens and their bounds in physical pixels, read once until they change.
    fn screens(&self) -> Option<&(Vec<Monitor>, Vec<Rect>)> {
        let window = self.ctx.native.as_ref()?;
        Some(self.ctx.monitors.get_or_init(|| platform::monitors(window)))
    }

    /// Moves the window after the frame, so that its top left corner is at (`x`, `y`) on the
    /// screen, in logical pixels. Ignored on Wayland, where a window cannot place itself, and on
    /// mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Move to the corner").clicked() {
    ///     ui.set_window_position(24, 24);
    /// }
    /// # });
    /// ```
    pub fn set_window_position(&mut self, x: impl Length, y: impl Length) {
        self.ctx.move_window = Some((x.px(), y.px()));
    }

    /// Resizes the window after the frame, so that its content is `width` × `height` logical
    /// pixels, within its minimum and maximum size. Ignored on mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut compact = false;
    /// # fui::doctest::show(move |ui| {
    /// if ui.checkbox(&mut compact, "Compact").changed() {
    ///     let (width, height) = if compact { (240, 120) } else { (560, 460) };
    ///     ui.set_window_size(width, height);
    /// }
    /// # });
    /// ```
    pub fn set_window_size(&mut self, width: impl Length, height: impl Length) {
        self.ctx.resize_window = Some((width.px(), height.px()));
    }

    /// Minimizes the window after the frame, as the minimize button of the system's title bar
    /// does. [`Self::focus_window`] brings it back. Ignored on the web and mobile, and for a window
    /// opened over another with [`Options::parent`], which minimizes with it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Minimize").clicked() {
    ///     ui.minimize_window();
    /// }
    /// # });
    /// ```
    pub fn minimize_window(&mut self) {
        self.ctx.minimize_window = true;
    }
}
