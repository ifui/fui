//! 表格交互结果（`TableResponse`）：聚焦、激活、悬停、变更与排序变化。

use super::*;

/// A table's interaction result for one frame.
///
/// # Examples
///
/// ```
/// # use fui::TableColumn;
/// # let files = ["report.txt", "photo.png"];
/// # let mut selected = None;
/// # fui::doctest::show(move |ui| {
/// let columns = [TableColumn::new("Name").w_fill()];
/// let table = ui.table(&columns, files.len()).selected(&mut selected).show(|row, i| {
///     row.text(files[i]);
/// });
/// if let Some(i) = table.activated() {
///     // Open files[i].
/// }
/// ui.context_menu(&table.response()).children(|ui| {
///     ui.menu_item("Delete").danger();
/// });
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TableResponse {
    pub(super) response: Response,
    pub(super) activated: Option<usize>,
    pub(super) hovered: Option<usize>,
    pub(super) sort_changed: bool,
}

impl TableResponse {
    /// Returns the response of the whole table.
    ///
    /// Covers clicks of every kind on rows or empty space; [`changed`](Response::changed) means a
    /// new selection. Pass it to [`Ui::context_menu`] for a context menu.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name")];
    /// let table = ui.table(&columns, 3).show(|row, i| {
    ///     row.text(i);
    /// });
    /// if table.response().changed() {
    ///     // The selection changed.
    /// }
    /// # });
    /// ```
    pub fn response(&self) -> Response {
        self.response
    }

    /// Returns the row double-clicked, or activated with Enter while the table is focused.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name")];
    /// let table = ui.table(&columns, 3).show(|row, i| {
    ///     row.text(i);
    /// });
    /// if let Some(i) = table.activated() {
    ///     // Open row i.
    /// }
    /// # });
    /// ```
    pub fn activated(&self) -> Option<usize> {
        self.activated
    }

    /// Returns whether the user changed the selection this frame.
    ///
    /// Changes the application makes to the bound value do not count.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// # let mut selected = None;
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name")];
    /// let table = ui.table(&columns, 3).selected(&mut selected).show(|row, i| {
    ///     row.text(i);
    /// });
    /// if table.changed() {
    ///     // Show the details of the selected row.
    /// }
    /// # });
    /// ```
    pub fn changed(&self) -> bool {
        self.response.changed
    }

    /// Returns the row under the mouse pointer. A touch does not hover.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name")];
    /// let table = ui.table(&columns, 3).show(|row, i| {
    ///     row.text(i);
    /// });
    /// if let Some(i) = table.hovered() {
    ///     ui.text(format_args!("Pointing at row {i}"));
    /// }
    /// # });
    /// ```
    pub fn hovered(&self) -> Option<usize> {
        self.hovered
    }

    /// Returns whether the user changed the sort this frame.
    ///
    /// The bound [`Sort`] already holds the new value. Sort the rows again when this is true.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Sort, TableColumn};
    /// # let mut names = vec!["Gamma", "Alpha", "Beta"];
    /// # let mut sort = None::<Sort>;
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name").sortable()];
    /// let table = ui.table(&columns, names.len()).sort(&mut sort).show(|row, i| {
    ///     row.text(names[i]);
    /// });
    /// if table.sort_changed()
    ///     && let Some(sort) = sort
    /// {
    ///     names.sort_by(|a, b| sort.order(a.cmp(b)));
    /// }
    /// # });
    /// ```
    pub fn sort_changed(&self) -> bool {
        self.sort_changed
    }
}
