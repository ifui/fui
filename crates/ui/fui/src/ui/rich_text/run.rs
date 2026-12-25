//! `TextRun` 的片段样式选项：字重、斜体、等宽、颜色、下划线、删除线、背景与等宽数字。

use super::*;

impl TextRun<'_> {
    /// The weight of the strokes, as for [text](Ui::text).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::FontWeight;
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Total ");
    ///     t.text("$120").font_weight(FontWeight::SEMIBOLD);
    /// });
    /// # });
    /// ```
    pub fn font_weight(self, weight: FontWeight) -> Self {
        self.run.weight = Some(weight);
        self
    }

    /// Weight 700 ([`FontWeight::BOLD`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text(|t| {
    ///     t.link("Docs", ()).font_bold();
    /// });
    /// # });
    /// ```
    pub fn font_bold(self) -> Self {
        self.font_weight(FontWeight::BOLD)
    }

    /// Italic.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.bold("Bold and italic").italic();
    /// });
    /// # });
    /// ```
    pub fn italic(self) -> Self {
        self.run.italic = Some(true);
        self
    }

    /// Upright, in place of the italic a container around the paragraph gives.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().italic().children(|ui| {
    ///     ui.rich_text::<()>(|t| {
    ///         t.text("Quoted from ");
    ///         t.bold("the handbook").not_italic();
    ///     });
    /// });
    /// # });
    /// ```
    pub fn not_italic(self) -> Self {
        self.run.italic = Some(false);
        self
    }

    /// Monospaced font, without the background of [`code`](RichTextUi::code).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Commit ");
    ///     t.text("3f2a9c1").mono().muted();
    /// });
    /// # });
    /// ```
    pub fn mono(self) -> Self {
        self.run.mono = true;
        self
    }

    /// The text color, in place of the paragraph's or the kind's own.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let danger = ui.theme().danger;
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Status: ");
    ///     t.bold("failed").text_color(danger);
    /// });
    /// # });
    /// ```
    pub fn text_color(self, color: Color) -> Self {
        self.run.color = Some(color);
        self
    }

    /// The secondary text color ([`Theme::muted_foreground`](crate::Theme::muted_foreground)).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Ada Lovelace ");
    ///     t.text("· 2 min ago").muted();
    /// });
    /// # });
    /// ```
    pub fn muted(self) -> Self {
        let muted = self.muted;
        self.text_color(muted)
    }

    /// A line under the text. Links show one under the pointer without it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Read the ");
    ///     t.text("whole").underline();
    ///     t.text(" message.");
    /// });
    /// # });
    /// ```
    pub fn underline(self) -> Self {
        self.run.underline = true;
        self
    }

    /// A line through the text, as for deleted text.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Meet on ");
    ///     t.text("Monday").line_through();
    ///     t.text(" Tuesday.");
    /// });
    /// # });
    /// ```
    pub fn line_through(self) -> Self {
        self.run.line_through = true;
        self
    }

    /// A background behind the text, such as a highlight; code and tags have their own.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let found = ui.theme().warning.alpha(0.3);
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Matches for ");
    ///     t.text("render").bg(found);
    ///     t.text(" in 3 files.");
    /// });
    /// # });
    /// ```
    pub fn bg(self, color: Color) -> Self {
        self.run.background = Some(color);
        self
    }

    /// Whether digits have one width, so that numbers line up in columns and keep their place as
    /// they change, as in a timer or a table. Fonts without tabular figures keep their digits.
    /// `false` keeps the font's own digits, also where the paragraph gives them one width.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Elapsed ");
    ///     t.text("01:59").tabular_nums(true);
    /// });
    /// # });
    /// ```
    pub fn tabular_nums(self, tabular: bool) -> Self {
        self.run.tabular_nums = Some(tabular);
        self
    }
}
