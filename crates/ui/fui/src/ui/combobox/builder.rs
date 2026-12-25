//! `Combobox` 的构建器选项：`Element` 上的 `creatable`、`disabled_options`、`placeholder`、宽度、填充与尺寸快捷方法。

use super::*;

impl<'v, V: PartialEq + Clone, T: Display> Element<'_, '_, Combobox<'v, V, T>> {
    /// Lets the user create an option from the text they typed. While the text is not the text
    /// of an option, ignoring case and the spaces around it, the list ends with a row that
    /// creates it: Enter on that row, or a click on it, writes the text without those spaces to
    /// `created`, empties the field, and for a single choice closes the list. Enter chooses the
    /// highlighted option first, so the row is reached with the arrow keys, or is the only one
    /// when nothing matches. It stays in `created` until the app takes it.
    ///
    /// The combobox changes neither its options nor its values: what a new option is, as an id
    /// from a database, is the app's to say. Add the option and choose it, if that is what the
    /// user expects: a value with no option shows nothing. The frame is built again, so the
    /// field already shows it.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut tags = vec!["bug".to_owned()];
    /// # fui::doctest::show(move |ui| {
    /// let mut known = vec![("bug".to_owned(), "Bug".to_owned())];
    /// let mut created = None;
    /// ui.multi_combobox(&mut tags, &known).placeholder("Add tags").creatable(&mut created);
    /// if let Some(name) = created.take() {
    ///     known.push((name.clone(), name.clone()));
    ///     tags.push(name);
    /// }
    /// # });
    /// ```
    pub fn creatable(self, created: &'v mut Option<String>) -> Self {
        self.with(|c| c.created = Some(created))
    }
}

impl<V: PartialEq + Clone, T: Display> Element<'_, '_, Combobox<'_, V, T>> {
    /// Disables the options of these values: they are dimmed, cannot be chosen, and the arrow
    /// keys pass over them. A multiple combobox keeps one the app has chosen: it cannot be
    /// removed.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut roles = vec!["owner"];
    /// # fui::doctest::show(move |ui| {
    /// let all = [("owner", "Owner"), ("editor", "Editor")];
    /// ui.multi_combobox(&mut roles, &all).disabled_options(&["owner"]);
    /// # });
    /// ```
    pub fn disabled_options(mut self, values: &[V]) -> Self {
        let mut options: &[(V, T)] = &[];
        self = self.with(|c| options = c.options);
        let off = self.ui.note_off(options, values);
        self.with(|c| c.off = off)
    }

    /// The text shown while nothing is chosen and nothing is typed.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut language = None;
    /// # fui::doctest::show(move |ui| {
    /// let languages = [(Some("en"), "English"), (Some("fr"), "French")];
    /// ui.combobox(&mut language, &languages).placeholder("Select a language");
    /// # });
    /// ```
    pub fn placeholder(mut self, text: impl Display) -> Self {
        let range = self.ui.push_text(text);
        self.spec().placeholder = range;
        self
    }

    /// The width; a plain length is a fixed width. By default a combobox for one option is as
    /// wide as its longest option.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut font = "sans";
    /// # fui::doctest::show(move |ui| {
    /// ui.combobox(&mut font, &[("sans", "Sans-serif"), ("mono", "Monospace")]).w(220);
    /// # });
    /// ```
    pub fn w(self, width: impl Into<Sizing>) -> Self {
        let width = width.into();
        self.with(|s| s.width = Some(width))
    }

    /// Takes the remaining width.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut font = "sans";
    /// # fui::doctest::show(move |ui| {
    /// ui.column().w(240).children(|ui| {
    ///     ui.combobox(&mut font, &[("sans", "Sans-serif"), ("mono", "Monospace")]).w_fill();
    /// });
    /// # });
    /// ```
    pub fn w_fill(self) -> Self {
        self.w(Sizing::FILL)
    }

    /// The small size.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut unit = "cm";
    /// # fui::doctest::show(move |ui| {
    /// ui.combobox(&mut unit, &[("cm", "Centimeters"), ("in", "Inches")]).small();
    /// # });
    /// ```
    pub fn small(self) -> Self {
        self.with(|s| s.size = Size::Small)
    }

    /// The large size.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut unit = "cm";
    /// # fui::doctest::show(move |ui| {
    /// ui.combobox(&mut unit, &[("cm", "Centimeters"), ("in", "Inches")]).large();
    /// # });
    /// ```
    pub fn large(self) -> Self {
        self.with(|s| s.size = Size::Large)
    }
}
