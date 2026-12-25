//! 容器字体与文字排版设置：字重、斜体、等宽、行高和禁用态。

use super::*;

impl<'u, 'a> Container<'u, 'a> {
    /// The weight of text and rich text inside, unless it sets its own: from the font's own weights, and a
    /// font without a heavier one gets wider strokes. The text of built-in widgets that have a
    /// weight of their own, such as headings and titles, keeps it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::FontWeight;
    /// # fui::doctest::show(move |ui| {
    /// ui.column().font_weight(FontWeight(650)).children(|ui| {
    ///     ui.text("Total");
    ///     ui.text("$120");
    /// });
    /// # });
    /// ```
    pub fn font_weight(mut self, weight: FontWeight) -> Self {
        self.font.weight = Some(weight);
        self
    }

    /// Weight 100 ([`FontWeight::THIN`]) for text inside; see
    /// [`font_weight`](Container::font_weight).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().font_thin().children(|ui| {
    ///     ui.text("Every line of this group");
    ///     ui.text("has the same weight.");
    /// });
    /// # });
    /// ```
    pub fn font_thin(self) -> Self {
        self.font_weight(FontWeight::THIN)
    }

    /// Weight 200 ([`FontWeight::EXTRA_LIGHT`]) for text inside; see
    /// [`font_weight`](Container::font_weight).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().font_extralight().children(|ui| {
    ///     ui.text("Every line of this group");
    ///     ui.text("has the same weight.");
    /// });
    /// # });
    /// ```
    pub fn font_extralight(self) -> Self {
        self.font_weight(FontWeight::EXTRA_LIGHT)
    }

    /// Weight 300 ([`FontWeight::LIGHT`]) for text inside; see
    /// [`font_weight`](Container::font_weight).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().font_light().children(|ui| {
    ///     ui.text("Every line of this group");
    ///     ui.text("has the same weight.");
    /// });
    /// # });
    /// ```
    pub fn font_light(self) -> Self {
        self.font_weight(FontWeight::LIGHT)
    }

    /// Weight 400 ([`FontWeight::NORMAL`]) for text inside; see
    /// [`font_weight`](Container::font_weight).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().font_normal().children(|ui| {
    ///     ui.text("Every line of this group");
    ///     ui.text("has the same weight.");
    /// });
    /// # });
    /// ```
    pub fn font_normal(self) -> Self {
        self.font_weight(FontWeight::NORMAL)
    }

    /// Weight 500 ([`FontWeight::MEDIUM`]) for text inside; see
    /// [`font_weight`](Container::font_weight).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().font_medium().children(|ui| {
    ///     ui.text("Every line of this group");
    ///     ui.text("has the same weight.");
    /// });
    /// # });
    /// ```
    pub fn font_medium(self) -> Self {
        self.font_weight(FontWeight::MEDIUM)
    }

    /// Weight 600 ([`FontWeight::SEMIBOLD`]) for text inside; see
    /// [`font_weight`](Container::font_weight).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().font_semibold().children(|ui| {
    ///     ui.text("Every line of this group");
    ///     ui.text("has the same weight.");
    /// });
    /// # });
    /// ```
    pub fn font_semibold(self) -> Self {
        self.font_weight(FontWeight::SEMIBOLD)
    }

    /// Weight 700 ([`FontWeight::BOLD`]) for text inside; see
    /// [`font_weight`](Container::font_weight).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().font_bold().children(|ui| {
    ///     ui.text("Every line of this group");
    ///     ui.text("has the same weight.");
    /// });
    /// # });
    /// ```
    pub fn font_bold(self) -> Self {
        self.font_weight(FontWeight::BOLD)
    }

    /// Weight 800 ([`FontWeight::EXTRA_BOLD`]) for text inside; see
    /// [`font_weight`](Container::font_weight).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().font_extrabold().children(|ui| {
    ///     ui.text("Every line of this group");
    ///     ui.text("has the same weight.");
    /// });
    /// # });
    /// ```
    pub fn font_extrabold(self) -> Self {
        self.font_weight(FontWeight::EXTRA_BOLD)
    }

    /// Weight 900 ([`FontWeight::BLACK`]) for text inside; see
    /// [`font_weight`](Container::font_weight).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().font_black().children(|ui| {
    ///     ui.text("Every line of this group");
    ///     ui.text("has the same weight.");
    /// });
    /// # });
    /// ```
    pub fn font_black(self) -> Self {
        self.font_weight(FontWeight::BLACK)
    }

    /// Italic text inside.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().italic().children(|ui| {
    ///     ui.text("A quotation");
    ///     ui.text("and its source");
    /// });
    /// # });
    /// ```
    pub fn italic(mut self) -> Self {
        self.font.italic = Some(true);
        self
    }

    /// Upright text inside, in place of the italic a container around gives.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().italic().children(|ui| {
    ///     ui.text("A quotation");
    ///     ui.row().not_italic().children(|ui| {
    ///         ui.text("Its source");
    ///     });
    /// });
    /// # });
    /// ```
    pub fn not_italic(mut self) -> Self {
        self.font.italic = Some(false);
        self
    }

    /// Monospaced font for text inside; short for `.font(FontKind::Mono)`.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().mono().children(|ui| {
    ///     ui.text("let x = 42;");
    ///     ui.text("let y = x + 1;");
    /// });
    /// # });
    /// ```
    pub fn mono(self) -> Self {
        self.font(FontKind::Mono)
    }

    /// The font of text inside: a built-in kind, or a stack registered with
    /// [`Options::fonts`](crate::Options::fonts).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::FontKind;
    /// # fui::doctest::show(move |ui| {
    /// ui.column().font(FontKind::Math).children(|ui| {
    ///     ui.text("∑ aᵢ ≤ ∫ f(x) dx");
    /// });
    /// # });
    /// ```
    pub fn font(mut self, font: FontKind) -> Self {
        self.font.kind = Some(font);
        self
    }

    /// The height of each line of the text and rich text inside, in logical pixels. Headings,
    /// titles and the text of built-in widgets keep their own.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().line_height(22).children(|ui| {
    ///     ui.heading("Release notes");
    ///     ui.text("Each line of this paragraph and the next is 22 pixels tall.");
    ///     ui.text("The heading keeps its own.");
    /// });
    /// # });
    /// ```
    pub fn line_height(mut self, height: impl Length) -> Self {
        // Grows with the text, so that lines do not overlap.
        self.line_height = Some(height.px() * self.ui.ctx.theme.text_scale);
        self
    }

    /// Disables every widget inside when true: dimmed, no pointer or keyboard, skipped by Tab.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut locked = true;
    /// # let mut name = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.checkbox(&mut locked, "Locked");
    /// ui.column().gap(8).disabled(locked).children(|ui| {
    ///     ui.text_input(&mut name).placeholder("Name");
    ///     ui.button("Save");
    /// });
    /// # });
    /// ```
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled |= disabled;
        self
    }
}
