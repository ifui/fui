//! 容器外观：背景、阴影、文字颜色与字号等。

use super::*;

impl<'u, 'a> Container<'u, 'a> {
    /// Fills with the theme's [`muted`](crate::Theme::muted) color, for quiet areas.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().p(8).bg_muted().rounded_md().children(|ui| {
    ///     ui.text("Note").muted();
    /// });
    /// # });
    /// ```
    pub fn bg_muted(self) -> Self {
        let c = self.ui.ctx.theme.muted;
        self.bg(c)
    }

    /// Fills with the theme's [`surface`](crate::Theme::surface) color, as cards and popups do.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().p(12).bg_surface().bordered().rounded_lg().children(|ui| {
    ///     ui.text("Panel");
    /// });
    /// # });
    /// ```
    pub fn bg_surface(self) -> Self {
        let c = self.ui.ctx.theme.surface;
        self.bg(c)
    }

    /// A small theme-colored shadow.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().p(8).bg_surface().rounded_md().shadow_sm().children(|ui| {
    ///     ui.text("Slightly raised");
    /// });
    /// # });
    /// ```
    pub fn shadow_sm(self) -> Self {
        let c = self.ui.ctx.theme.shadow;
        self.shadow(4, 1, c)
    }

    /// A medium theme-colored shadow, as on cards.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().p(16).bg_surface().rounded_lg().shadow_md().children(|ui| {
    ///     ui.text("Raised");
    /// });
    /// # });
    /// ```
    pub fn shadow_md(self) -> Self {
        let c = self.ui.ctx.theme.shadow;
        self.shadow(12, 2, c)
    }

    /// A large theme-colored shadow, as on popovers and dialogs.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().p(16).bg_surface().rounded_lg().shadow_lg().children(|ui| {
    ///     ui.text("Floating");
    /// });
    /// # });
    /// ```
    pub fn shadow_lg(self) -> Self {
        let c = self.ui.ctx.theme.shadow;
        self.shadow(16, 4, c)
    }

    /// The color of text and icons inside, unless they set their own.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let danger = ui.theme().danger;
    /// ui.row().gap(6).text_color(danger).children(|ui| {
    ///     ui.icon(fui::IconName::Warning);
    ///     ui.text("Two files conflict");
    /// });
    /// # });
    /// ```
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Gives text and icons inside the [`muted_foreground`](crate::Theme::muted_foreground) color.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().gap(16).text_sm().muted().children(|ui| {
    ///     ui.text("Scanned in 1.2 s");
    ///     ui.text("3 items unreadable");
    /// });
    /// # });
    /// ```
    pub fn muted(self) -> Self {
        let c = self.ui.ctx.theme.muted_foreground;
        self.text_color(c)
    }

    /// Gives text inside the theme's small font size.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().text_sm().children(|ui| {
    ///     ui.text("A note in the small size");
    /// });
    /// # });
    /// ```
    pub fn text_sm(mut self) -> Self {
        self.text_size = Some(self.ui.ctx.theme.font_size_sm);
        self
    }

    /// The font size of text inside, in logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().text_size(16).children(|ui| {
    ///     ui.text("Slightly larger text");
    /// });
    /// # });
    /// ```
    pub fn text_size(mut self, size: impl Length) -> Self {
        self.text_size = Some(self.ui.ctx.theme.text_size(size));
        self
    }

    /// Whether the digits of text and rich text inside have one width, so that numbers line up in
    /// columns and keep their place as they change, as in a table. Fonts without tabular figures
    /// keep their digits. `false` keeps the font's own digits inside, where a container around
    /// gives them one width.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().tabular_nums(true).children(|ui| {
    ///     ui.text("1,111.00");
    ///     ui.text("8,888.00");
    /// });
    /// # });
    /// ```
    pub fn tabular_nums(mut self, tabular: bool) -> Self {
        self.tabular_nums = Some(tabular);
        self
    }
}
