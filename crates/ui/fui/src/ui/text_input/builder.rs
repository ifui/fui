//! 文本输入的外观与尺寸选项：占位符、宽度、高度、大小、控件尺寸与最小文本宽度。

use super::*;

impl Element<'_, '_, TextInput<'_>> {
    /// Text shown while empty.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut email = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut email).placeholder("name@example.com");
    /// # });
    /// ```
    pub fn placeholder(mut self, text: impl Display) -> Self {
        let range = self.ui.push_text(text);
        self.spec().placeholder = range;
        self
    }

    /// The width; a plain length is a fixed width.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut code = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut code).placeholder("Code").w(120);
    /// # });
    /// ```
    pub fn w(self, width: impl Into<Sizing>) -> Self {
        let width = width.into();
        self.with(|i| i.width = width)
    }

    /// Takes the remaining width (the default).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().w_fill().gap(8).children(|ui| {
    ///     ui.text("Name");
    ///     ui.text_input(&mut String::new()).w_fill();
    /// });
    /// # });
    /// ```
    pub fn w_fill(self) -> Self {
        self.w(Sizing::FILL)
    }

    /// The height of a [multiline](Self::multiline) input, instead of its rows; a plain length is
    /// a fixed height. [`max_rows`](Self::max_rows) no longer applies. A single-line input
    /// ignores it.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut notes = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.textarea(&mut notes).h(200);
    /// # });
    /// ```
    pub fn h(self, height: impl Into<Sizing>) -> Self {
        let height = height.into();
        self.with(|i| i.height = Some(height))
    }

    /// Makes a [multiline](Self::multiline) input take the remaining height, as an editor does in a
    /// window. The text scrolls when it is longer.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut body = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.column().fill().children(|ui| {
    ///     ui.textarea(&mut body).h_fill();
    ///     ui.text(format_args!("{} characters", body.chars().count())).text_sm().muted();
    /// });
    /// # });
    /// ```
    pub fn h_fill(self) -> Self {
        self.h(Sizing::FILL)
    }

    /// The theme's small control height and note font size.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut filter = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut filter).placeholder("Filter").small();
    /// # });
    /// ```
    pub fn small(self) -> Self {
        self.with(|i| i.size = Size::Small)
    }

    /// The theme's large control height.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut query = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut query).placeholder("Search everything").large();
    /// # });
    /// ```
    pub fn large(self) -> Self {
        self.with(|i| i.size = Size::Large)
    }

    /// The size of the widget this input belongs to.
    pub(crate) fn control_size(self, size: Size) -> Self {
        self.with(|i| i.size = size)
    }

    /// Room for text `width` wide, whatever room the input is given.
    pub(crate) fn min_text_width(self, width: f32) -> Self {
        self.with(|i| i.min_text = width)
    }
}
