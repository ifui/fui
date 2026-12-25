//! `Ui` 上的装饰性容器：卡片、骨架屏与任意位置浮层。

use super::*;

impl<'a> Ui<'a> {
    /// A full-width column with the theme's card padding, gap, surface, border, radius and shadow.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.card().children(|ui| {
    ///     ui.heading("Storage");
    ///     ui.text("12 GB of 64 GB used");
    /// });
    /// # });
    /// ```
    pub fn card(&mut self) -> Container<'_, 'a> {
        let t = self.ctx.theme;
        let style = Style::column()
            .w_fill()
            .p(t.spacing * 2.0)
            .gap(t.spacing * 1.5)
            .bg(t.surface)
            .border(1, t.border)
            .rounded(t.radius_lg)
            .shadow(12, 2, t.shadow);
        Container::new(self, style, Mode::Plain)
    }

    /// A skeleton: a soft block that stands in for content still loading, and pulses while it
    /// waits. It is as wide as its container and one line of text high until sized, with the
    /// corners of a control; size and round it as any container.
    ///
    /// Declare it in place of the content, with about the same size, so that nothing moves when
    /// the content arrives. It redraws continuously, unless control feedback motion is off.
    ///
    /// # Examples
    ///
    /// ```
    /// # let loaded: Option<&str> = None;
    /// # fui::doctest::show(move |ui| {
    /// match loaded {
    ///     Some(name) => drop(ui.text(name)),
    ///     None => drop(ui.skeleton().w(160)),
    /// }
    /// // A round one for a picture.
    /// ui.skeleton().w(40).h(40).rounded_full();
    /// # });
    /// ```
    pub fn skeleton(&mut self) -> Container<'_, 'a> {
        let t = self.ctx.theme;
        // Between full and half strength and back, every two seconds.
        let strength = if t.motion_enabled(MotionEffect::Feedback) {
            let elapsed = self.elapsed().as_secs_f32();
            self.ctx.repaint = true;
            0.75 + 0.25 * (elapsed * std::f32::consts::PI).cos()
        } else {
            1.0
        };
        let color = t.secondary.alpha(t.secondary.a * strength);
        let line = self.glyph_height(t.font_size);
        let style = Style::default().w_fill().h(line).rounded(t.radius).bg(color);
        Container::new(self, style, Mode::Plain)
    }

    /// A floating layer positioned by `place`. It takes no space, is not clipped by its container,
    /// stays inside the window, and its widgets get the pointer first.
    /// Use [`Self::overlay_for`] when the placement should track a particular widget.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Place;
    /// # fui::doctest::show(move |ui| {
    /// ui.overlay(Place::At(16.0, 16.0)).p(8).bg_surface().children(|ui| {
    ///     ui.text("Above everything else");
    /// });
    /// # });
    /// ```
    ///
    /// The layer shows while you declare it. To fade it in and out, declare it for as long as an
    /// [animated](Ui::animate) value is above zero:
    ///
    /// ```
    /// # use fui::Place;
    /// # let open = true;
    /// # fui::doctest::show(move |ui| {
    /// let shown = ui.animate("hint", if open { 1.0 } else { 0.0 });
    /// if shown > 0.0 {
    ///     ui.overlay(Place::At(16.0, 16.0)).p(8).bg_surface().opacity(shown).children(|ui| {
    ///         ui.text("Fades in and out");
    ///     });
    /// }
    /// # });
    /// ```
    pub fn overlay(&mut self, place: Place) -> Container<'_, 'a> {
        Container::new(self, Style::column(), Mode::Overlay(place.into()))
    }

    /// Declares a floating container that follows `anchor`. `place` still sets its geometry:
    /// derive it from `anchor.rect()` in `App::ui`, even if the rectangle needs to be adjusted.
    /// If the widget moves or changes size during layout, the overlay is rebuilt in that frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Place;
    /// # fui::doctest::show(move |ui| {
    /// let help = ui.button("Help").response();
    /// let place = Place::Below(help.rect().inset(2.0, 0.0));
    /// ui.overlay_for(&help, place).p(8).bg_surface().children(|ui| {
    ///     ui.text("Use F1 for more help");
    /// });
    /// # });
    /// ```
    pub fn overlay_for(&mut self, anchor: &Response, place: Place) -> Container<'_, 'a> {
        Container::new(
            self,
            Style::column(),
            Mode::Overlay(place.following(anchor.id)),
        )
    }
}
