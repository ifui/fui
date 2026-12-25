//! `Element` 的无障碍选项：标签、描述、角色、数值与范围。

use super::*;

impl<'u, 'a, W: Widget> Element<'u, 'a, W> {
    /// Names the widget for assistive technology without drawing anything.
    ///
    /// For a control whose label is separate. A control in [`Ui::field`] is already named.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut volume = 40.0;
    /// # fui::doctest::show(move |ui| {
    /// ui.row().gap(8).children(|ui| {
    ///     ui.text("Volume");
    ///     ui.slider(&mut volume, 0.0..=100.0).aria_label("Volume");
    /// });
    /// # });
    /// ```
    pub fn aria_label(mut self, text: impl Display) -> Self {
        self.label = Some(self.ui.push_text(text));
        self
    }

    /// Tells assistive technology more about the widget than its name does, such as what a
    /// setting changes, without drawing anything. It takes the place of the tooltip there, and
    /// the error of a [field](Ui::field) takes its place.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut sync = true;
    /// # fui::doctest::show(move |ui| {
    /// ui.switch(&mut sync, "Sync").aria_description("Keeps this folder up to date");
    /// # });
    /// ```
    pub fn aria_description(mut self, text: impl Display) -> Self {
        self.aria_description = Some(self.ui.push_text(text));
        self
    }

    /// What assistive technology is told the widget is, for a widget drawn on a
    /// [canvas](Ui::canvas) or built from others. A canvas given a role, a name or a value is
    /// described as an image unless given another role.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::accesskit::Role;
    /// # fui::doctest::show(move |ui| {
    /// # struct Gauge;
    /// # impl fui::Widget for Gauge {
    /// #     fn show(self, ui: &mut fui::Ui<'_>) -> fui::Response { ui.canvas(80, 16).paint(|_| {}) }
    /// # }
    /// ui.add(Gauge).aria_role(Role::Meter).aria_label("Disk").aria_range(0.4, 0.0, 1.0);
    /// # });
    /// ```
    pub fn aria_role(mut self, role: accesskit::Role) -> Self {
        self.role = Some(role);
        self
    }

    /// The value assistive technology reads, as text: "3 of 5 stars", "Monday 4 March".
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::accesskit::Role;
    /// # let stars = 3;
    /// # fui::doctest::show(move |ui| {
    /// # struct Rating;
    /// # impl fui::Widget for Rating {
    /// #     fn show(self, ui: &mut fui::Ui<'_>) -> fui::Response { ui.canvas(100, 20).paint(|_| {}) }
    /// # }
    /// ui.add(Rating).aria_role(Role::Slider).aria_value(format_args!("{stars} of 5 stars"));
    /// # });
    /// ```
    pub fn aria_value(mut self, text: impl Display) -> Self {
        self.value = Some(self.ui.push_text(text));
        self
    }

    /// A numeric value between `min` and `max`, for sliders, meters and progress. Assistive
    /// technology steps it with the arrow keys, so handle those while focused.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::accesskit::Role;
    /// # fui::doctest::show(move |ui| {
    /// # struct Rating;
    /// # impl fui::Widget for Rating {
    /// #     fn show(self, ui: &mut fui::Ui<'_>) -> fui::Response { ui.canvas(100, 20).paint(|_| {}) }
    /// # }
    /// ui.add(Rating).aria_role(Role::Slider).aria_label("Quality").aria_range(3.0, 0.0, 5.0);
    /// # });
    /// ```
    pub fn aria_range(mut self, value: f64, min: f64, max: f64) -> Self {
        self.range = Some((value, min, max, None));
        self
    }
}
