//! 菜单内容的声明入口：`Ui::menu_item`、`Ui::submenu`、`Ui::menu_separator` 与 `Ui::menu_label`。

use super::*;

impl<'a> Ui<'a> {
    /// A menu item for [`Ui::context_menu`] and [`Ui::popover`]. The up and down arrows move
    /// between items and Enter chooses one. Choosing an item closes the menu.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let item = ui.button("report.txt").ghost().response();
    /// ui.context_menu(&item).children(|ui| {
    ///     if ui.menu_item("Open").clicked() {
    ///         // Open the file.
    ///     }
    /// });
    /// # });
    /// ```
    pub fn menu_item(&mut self, text: impl Display) -> Element<'_, 'a, MenuItem> {
        let text = self.push_text(text);
        let row = MenuRow {
            text,
            ..MenuRow::default()
        };
        Element::new(self, MenuItem { row })
    }

    /// A submenu inside a [menu bar menu](Ui::menu), [context menu](Ui::context_menu),
    /// [dropdown menu](Ui::dropdown_menu), [popover](Ui::popover) or another submenu.
    ///
    /// Hovering, clicking, or pressing Right, Enter or Space while focused opens it beside the
    /// row. Left or Escape closes only the deepest open submenu and returns focus to its row;
    /// choosing an item inside it closes the whole menu chain.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.menu_bar().children(|ui| {
    ///     ui.menu("File").children(|ui| {
    ///         ui.submenu("Open Recent").children(|ui| {
    ///             ui.menu_item("main.rs");
    ///             ui.menu_item("lib.rs");
    ///         });
    ///     });
    /// });
    /// # });
    /// ```
    pub fn submenu(&mut self, text: impl Display) -> Submenu<'_, 'a> {
        let text = self.push_text(text);
        Submenu {
            ui: self,
            row: MenuRow {
                text,
                submenu: Some(false),
                ..MenuRow::default()
            },
            disabled: false,
        }
    }

    /// A line between groups of menu items.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let item = ui.button("photo.png").ghost().response();
    /// ui.context_menu(&item).children(|ui| {
    ///     ui.menu_item("Open");
    ///     ui.menu_separator();
    ///     ui.menu_item("Delete").danger();
    /// });
    /// # });
    /// ```
    pub fn menu_separator(&mut self) {
        self.open(Style::column().w_fill().py(4), Content::Box);
        self.separator();
        self.ctx.tree.close();
    }

    /// A small heading over a group of menu items.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let item = ui.button("photo.png").ghost().response();
    /// ui.context_menu(&item).children(|ui| {
    ///     ui.menu_label("Share");
    ///     ui.menu_item("Copy link");
    /// });
    /// # });
    /// ```
    pub fn menu_label(&mut self, text: impl Display) {
        let style = Style::row().w_fill().px(crate::style::ITEM_PADDING).pt(6).pb(4);
        self.open(style, Content::Box);
        self.widget_text(text).text_sm().muted().font_medium().truncate();
        self.ctx.tree.close();
    }
}
