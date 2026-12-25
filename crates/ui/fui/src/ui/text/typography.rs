//! 文本的字体排印构建器：字号、行高、字距、颜色、字重、斜体、等宽与数字对齐。

use super::*;

impl Element<'_, '_, Text> {
    /// The font size in logical pixels, at a text scale of 1: it grows with the window's text
    /// size as the theme's sizes do ([`Theme::text_size`](crate::Theme::text_size)).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Large text").text_size(20);
    /// # });
    /// ```
    pub fn text_size(self, size: impl Length) -> Self {
        let size = self.ui.ctx.theme.text_size(size);
        self.text_px(size)
    }

    /// The font size, already at the window's text size, such as a theme's.
    pub(crate) fn text_px(self, size: f32) -> Self {
        self.with(|t| t.spec.font.size = size)
    }

    /// The theme's small font size.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("PNG and JPG only").text_sm().muted();
    /// # });
    /// ```
    pub fn text_sm(self) -> Self {
        let small = self.ui.ctx.theme.font_size_sm;
        self.text_px(small)
    }

    /// The height of each line in logical pixels, with the glyphs centered in it. One line is
    /// this tall, and wrapped text this many times its number of lines.
    ///
    /// Without it, a line is as tall as the font and wrapped lines leave room between them.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("A paragraph whose lines are 20 pixels apart.").line_height(20);
    /// # });
    /// ```
    pub fn line_height(self, height: impl Length) -> Self {
        // Grows with the text, so that lines do not overlap.
        let height = height.px() * self.ui.ctx.theme.text_scale;
        self.with(|t| t.spec.line_height = Some(height))
    }

    /// Sets extra spacing between text units in logical pixels at a text scale of 1.
    /// Positive values open up the text. Negative values tighten it, limited to half the narrower
    /// unit's advance at each gap. Spacing follows the window's text scale. It is not added at
    /// either end of a line, and connected letters stay joined.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.heading("PROJECT STATUS").letter_spacing(1);
    /// # });
    /// ```
    pub fn letter_spacing(self, spacing: impl Length) -> Self {
        let spacing = spacing.px() * self.ui.ctx.theme.text_scale;
        self.with(|text| text.spec.font = text.spec.font.letter_spacing(spacing))
    }

    /// The text color.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let danger = ui.theme().danger;
    /// ui.text("Incorrect password").text_color(danger);
    /// # });
    /// ```
    pub fn text_color(self, color: Color) -> Self {
        self.with(|t| t.spec.color = color)
    }

    /// The secondary text color ([`Theme::muted_foreground`](crate::Theme::muted_foreground)).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Last synced 5 minutes ago").muted();
    /// # });
    /// ```
    pub fn muted(self) -> Self {
        let muted = self.ui.ctx.theme.muted_foreground;
        self.text_color(muted)
    }

    /// The weight of the strokes, from the font's own weights; a font without a heavier one gets
    /// wider strokes.
    ///
    /// Weights are distances from the regular weight of the app's fonts, which is
    /// [`FontWeight::NORMAL`] unless [`Options::fonts`](crate::Options::fonts) sets another.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::FontWeight;
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Total").font_weight(FontWeight::MEDIUM);
    /// ui.text("Total").font_weight(FontWeight(650));
    /// # });
    /// ```
    pub fn font_weight(self, weight: FontWeight) -> Self {
        self.with(|t| t.spec.font.weight = weight)
    }

    /// Weight 100 ([`FontWeight::THIN`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Hairline").font_thin();
    /// # });
    /// ```
    pub fn font_thin(self) -> Self {
        self.font_weight(FontWeight::THIN)
    }

    /// Weight 200 ([`FontWeight::EXTRA_LIGHT`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Extra light").font_extralight();
    /// # });
    /// ```
    pub fn font_extralight(self) -> Self {
        self.font_weight(FontWeight::EXTRA_LIGHT)
    }

    /// Weight 300 ([`FontWeight::LIGHT`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Light").font_light();
    /// # });
    /// ```
    pub fn font_light(self) -> Self {
        self.font_weight(FontWeight::LIGHT)
    }

    /// Weight 400 ([`FontWeight::NORMAL`]). Text is regular unless told otherwise; this undoes a
    /// heavier weight.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Regular").font_normal();
    /// # });
    /// ```
    pub fn font_normal(self) -> Self {
        self.font_weight(FontWeight::NORMAL)
    }

    /// Weight 500 ([`FontWeight::MEDIUM`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Medium").font_medium();
    /// # });
    /// ```
    pub fn font_medium(self) -> Self {
        self.font_weight(FontWeight::MEDIUM)
    }

    /// Weight 600 ([`FontWeight::SEMIBOLD`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Semibold").font_semibold();
    /// # });
    /// ```
    pub fn font_semibold(self) -> Self {
        self.font_weight(FontWeight::SEMIBOLD)
    }

    /// Weight 700 ([`FontWeight::BOLD`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Bold").font_bold();
    /// # });
    /// ```
    pub fn font_bold(self) -> Self {
        self.font_weight(FontWeight::BOLD)
    }

    /// Weight 800 ([`FontWeight::EXTRA_BOLD`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Extra bold").font_extrabold();
    /// # });
    /// ```
    pub fn font_extrabold(self) -> Self {
        self.font_weight(FontWeight::EXTRA_BOLD)
    }

    /// Weight 900 ([`FontWeight::BLACK`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Black").font_black();
    /// # });
    /// ```
    pub fn font_black(self) -> Self {
        self.font_weight(FontWeight::BLACK)
    }

    /// Italic.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Italic").italic();
    /// # });
    /// ```
    pub fn italic(self) -> Self {
        self.with(|t| t.spec.font.italic = true)
    }

    /// Upright, in place of the italic a container around gives.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().italic().children(|ui| {
    ///     ui.text("A quotation");
    ///     ui.text("Its source").not_italic();
    /// });
    /// # });
    /// ```
    pub fn not_italic(self) -> Self {
        self.with(|t| t.spec.font.italic = false)
    }

    /// Monospaced font; short for `.font(FontKind::Mono)`.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("let x = 42;").mono();
    /// # });
    /// ```
    pub fn mono(self) -> Self {
        self.font(FontKind::Mono)
    }

    /// The font to draw with: a built-in kind, or a stack registered with
    /// [`Options::fonts`](crate::Options::fonts).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::FontKind;
    /// # fui::doctest::show(move |ui| {
    /// ui.text("∑ aᵢ ≤ ∫ f(x) dx").font(FontKind::Math);
    /// # });
    /// ```
    pub fn font(self, font: FontKind) -> Self {
        self.with(|t| t.spec.font.kind = font)
    }

    /// Whether digits have one width, so that numbers line up in columns and keep their place as
    /// they change, as in a timer or a table. Fonts without tabular figures keep their digits.
    /// `false` keeps the font's own digits, also where a container around it gives them one
    /// width.
    ///
    /// # Examples
    ///
    /// ```
    /// # let seconds = 125;
    /// # fui::doctest::show(move |ui| {
    /// ui.text(format_args!("{}:{:02}", seconds / 60, seconds % 60)).tabular_nums(true);
    /// # });
    /// ```
    pub fn tabular_nums(self, tabular: bool) -> Self {
        self.with(|t| t.spec.font.tabular_nums = tabular)
    }
}
