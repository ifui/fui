//! `MenuItem` 的构建器选项：图标、快捷键、动作绑定、说明文字、可切换选中状态与危险样式。

use super::*;

impl Element<'_, '_, MenuItem> {
    /// Shows the icon `icon` before the text.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # fui::doctest::show(move |ui| {
    /// let item = ui.button("notes").ghost().response();
    /// ui.context_menu(&item).children(|ui| {
    ///     ui.menu_item("Rename").icon(IconName::Edit);
    /// });
    /// # });
    /// ```
    pub fn icon(self, icon: impl Into<IconSource>) -> Self {
        self.with(|m| m.row.icon = Some(icon.into()))
    }

    /// Shows the keyboard shortcut of the same command at the end of the item. It does not
    /// handle the key; [`action`](Self::action) shows the bound key and handles it as well.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Shortcut;
    /// # fui::doctest::show(move |ui| {
    /// let item = ui.button("notes").ghost().response();
    /// ui.context_menu(&item).children(|ui| {
    ///     ui.menu_item("Save").shortcut(Shortcut::command('s'));
    /// });
    /// # });
    /// ```
    pub fn shortcut(self, shortcut: Shortcut) -> Self {
        self.with(|m| m.row.shortcut = Some(shortcut))
    }

    /// Triggers `action` when chosen, so [`Ui::action`] handles the item and the action's keys in
    /// one place. The item shows the action's first key and is disabled while the action is (see
    /// [`Ui::set_action_enabled`]).
    ///
    /// # Examples
    ///
    /// ```
    /// fui::actions! {
    ///     enum Command {
    ///         Rename = "rename",
    ///     }
    /// }
    ///
    /// # fui::doctest::show(move |ui| {
    /// if ui.action(Command::Rename) {
    ///     // Start renaming.
    /// }
    /// let item = ui.button("notes").ghost().response();
    /// ui.context_menu(&item).children(|ui| {
    ///     ui.menu_item("Rename").action(Command::Rename);
    /// });
    /// # });
    /// ```
    pub fn action<A: Action>(self, action: A) -> Self {
        let action = ActionKey::of(action);
        let key = self.ui.ctx.keymap().first_key(action);
        let enabled = self.ui.ctx.action_enabled(action);
        self.with(|m| {
            m.row.action = Some(action);
            m.row.shortcut = m.row.shortcut.or(key);
        })
        .disabled(!enabled)
    }

    /// A second, quieter line under the text, saying what the item does.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let more = ui.button("More").response();
    /// ui.dropdown_menu(&more).children(|ui| {
    ///     ui.menu_item("New file").description("Create a new file");
    /// });
    /// # });
    /// ```
    pub fn description(self, text: impl Display) -> Self {
        let text = self.ui.push_text(text);
        self.with(|m| m.row.description = Some(text))
    }

    /// Makes the item one that is switched on and off, with a check at its end while `checked`.
    /// Choosing it leaves the menu open, so that several can be changed in a row: switch your
    /// value when it is [clicked](crate::Response::clicked).
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut bold = false;
    /// # fui::doctest::show(move |ui| {
    /// let format = ui.button("Format").response();
    /// ui.dropdown_menu(&format).children(|ui| {
    ///     if ui.menu_item("Bold").checked(bold).clicked() {
    ///         bold = !bold;
    ///     }
    /// });
    /// # });
    /// ```
    pub fn checked(self, checked: bool) -> Self {
        self.with(|m| m.row.toggled = Some(checked))
    }

    /// A destructive command: the text and icon take the danger color.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let item = ui.button("notes").ghost().response();
    /// ui.context_menu(&item).children(|ui| {
    ///     ui.menu_item("Delete").danger();
    /// });
    /// # });
    /// ```
    pub fn danger(self) -> Self {
        self.with(|m| m.row.danger = true)
    }
}
