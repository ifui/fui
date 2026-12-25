//! 数字输入框的构建器：步长、小数位、步进按钮位置与尺寸。

use super::*;

impl<N: Num> Element<'_, '_, NumberInput<'_, N>> {
    /// The step of the arrow keys and buttons, by default 1. Non-positive steps are ignored.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut zoom = 100_u32;
    /// # fui::doctest::show(move |ui| {
    /// ui.number_input(&mut zoom, 10..=400).step(10);
    /// # });
    /// ```
    pub fn step(self, step: N) -> Self {
        self.with(|n| {
            if step > N::from_f64(0.0) {
                n.step = step;
            }
        })
    }

    /// Decimal places for floats, by default 0 with a whole step and 2 otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut rate = 1.25_f64;
    /// # fui::doctest::show(move |ui| {
    /// ui.number_input(&mut rate, 0.0..=10.0).step(0.25).decimals(2);
    /// # });
    /// ```
    pub fn decimals(self, decimals: usize) -> Self {
        self.with(|n| n.decimals = Some(decimals))
    }

    /// Puts the − and + buttons before the field. They are after it by default.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut count = 1_u32;
    /// # fui::doctest::show(move |ui| {
    /// ui.number_input(&mut count, 1..=9).steppers_start();
    /// # });
    /// ```
    pub fn steppers_start(self) -> Self {
        self.with(|n| n.steppers = Steppers::Start)
    }

    /// Puts the − and + buttons after the field. This is the default.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut count = 1_u32;
    /// # fui::doctest::show(move |ui| {
    /// ui.number_input(&mut count, 1..=9).steppers_end();
    /// # });
    /// ```
    pub fn steppers_end(self) -> Self {
        self.with(|n| n.steppers = Steppers::End)
    }

    /// Puts the − button before the field and the + button after it.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut count = 1_u32;
    /// # fui::doctest::show(move |ui| {
    /// ui.number_input(&mut count, 1..=9).steppers_around();
    /// # });
    /// ```
    pub fn steppers_around(self) -> Self {
        self.with(|n| n.steppers = Steppers::Around)
    }

    /// Omits the − and + buttons; Up and Down still step the value.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut count = 1_u32;
    /// # fui::doctest::show(move |ui| {
    /// ui.number_input(&mut count, 1..=9).no_steppers();
    /// # });
    /// ```
    pub fn no_steppers(self) -> Self {
        self.with(|n| n.steppers = Steppers::None)
    }

    /// The small size.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut count = 1_u32;
    /// # fui::doctest::show(move |ui| {
    /// ui.number_input(&mut count, 1..=9).small().w(64);
    /// # });
    /// ```
    pub fn small(self) -> Self {
        self.with(|n| n.size = Size::Small)
    }

    /// The large size.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut count = 1_u32;
    /// # fui::doctest::show(move |ui| {
    /// ui.number_input(&mut count, 1..=9).large();
    /// # });
    /// ```
    pub fn large(self) -> Self {
        self.with(|n| n.size = Size::Large)
    }

    /// The width; a plain length is a fixed width.
    ///
    /// A fixed width or [`Sizing::Fit`] sizes the value field. Other rules size the whole widget,
    /// the field taking the space beside the buttons.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut age = 30_u8;
    /// # fui::doctest::show(move |ui| {
    /// ui.number_input(&mut age, 0..=120).w(80);
    /// # });
    /// ```
    pub fn w(self, width: impl Into<Sizing>) -> Self {
        let width = width.into();
        self.with(|n| n.width = width)
    }

    /// Takes the remaining width. This is the default.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().w_fill().gap(8).children(|ui| {
    ///     ui.text("Name");
    ///     ui.number_input(&mut 1_u32, 0..=9).w_fill();
    /// });
    /// # });
    /// ```
    pub fn w_fill(self) -> Self {
        self.w(Sizing::FILL)
    }
}
