//! `Ui` 上的容器构造入口：行、列、网格、栈、流式布局与滚动区等。

use super::*;

impl<'a> Ui<'a> {
    /// A row, its children centered vertically.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().gap(8).children(|ui| {
    ///     ui.text("Name");
    ///     ui.button("Edit");
    /// });
    /// # });
    /// ```
    pub fn row(&mut self) -> Container<'_, 'a> {
        Container::new(self, Style::row(), Mode::Plain)
    }

    /// A column, its children aligned left.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().gap(4).children(|ui| {
    ///     ui.text("First line");
    ///     ui.text("Second line");
    /// });
    /// # });
    /// ```
    pub fn column(&mut self) -> Container<'_, 'a> {
        Container::new(self, Style::column(), Mode::Plain)
    }

    /// A full-width grid of `columns` equal columns, filled row by row. A child spans several with
    /// `.col_span(n)`. [`Ui::grid`] instead picks the column count from the width.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.grid_cols(3).gap(8).children(|ui| {
    ///     ui.card().col_span(2).children(|ui| {
    ///         ui.text("Two columns wide");
    ///     });
    ///     ui.card().children(|ui| {
    ///         ui.text("One");
    ///     });
    /// });
    /// # });
    /// ```
    pub fn grid_cols(&mut self, columns: u32) -> Container<'_, 'a> {
        Container::new(self, Style::grid_cols(columns), Mode::Plain)
    }

    /// Children on top of each other, later ones above. The stack is as large as its largest child.
    /// Children are top left unless the stack (`justify_*` horizontal, `items_*` vertical) or
    /// the child (`self_*`, `justify_self_*`) aligns them.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// // A count in the top right corner of an avatar.
    /// ui.stack().children(|ui| {
    ///     ui.row().size(40, 40).rounded(20).bg_muted().children(|_| {});
    ///     ui.badge(3).self_start().justify_self_end();
    /// });
    /// # });
    /// ```
    pub fn stack(&mut self) -> Container<'_, 'a> {
        Container::new(self, Style::stack(), Mode::Plain)
    }

    /// A row that wraps when full. Children keep their own widths.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.flow().gap(4).children(|ui| {
    ///     for tag in ["Design", "Build", "Test", "Release"] {
    ///         ui.button(tag).outline().small();
    ///     }
    /// });
    /// # });
    /// ```
    pub fn flow(&mut self) -> Container<'_, 'a> {
        Container::new(self, Style::row().flex_wrap(), Mode::Plain)
    }

    /// A grid of equal columns at least `column_min` wide, as many as fit.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.grid(160).gap(16).children(|ui| {
    ///     for name in ["Network", "Display", "Sound", "Battery"] {
    ///         ui.card().children(|ui| {
    ///             ui.heading(name);
    ///         });
    ///     }
    /// });
    /// # });
    /// ```
    pub fn grid(&mut self, column_min: impl Length) -> Container<'_, 'a> {
        Container::new(self, Style::grid(column_min), Mode::Plain)
    }

    /// A container with a reusable `style`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Style, Theme};
    /// fn badge(t: &Theme) -> Style {
    ///     Style::row().px(8).py(2).bg(t.muted).rounded(t.radius_sm)
    /// }
    /// # fui::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// ui.container(badge(&t)).children(|ui| {
    ///     ui.text("Beta").text_sm();
    /// });
    /// # });
    /// ```
    pub fn container(&mut self, style: Style) -> Container<'_, 'a> {
        Container::new(self, style, Mode::Plain)
    }

    /// A scroll area, vertical, or horizontal after [`flex_row`](Container::flex_row). Overflow is
    /// clipped and gets a draggable scrollbar.
    ///
    /// Its size along the scroll axis does not grow with the content: fill or fix it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.scroll().w_fill().h(200).gap(4).children(|ui| {
    ///     for i in 1..=50 {
    ///         ui.text(format_args!("Line {i}"));
    ///     }
    /// });
    /// # });
    /// ```
    pub fn scroll(&mut self) -> Container<'_, 'a> {
        Container::new(self, Style::column(), Mode::Scroll)
    }
}
