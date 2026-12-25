//! 表格行的单元格声明（`TableRow`）：文本、自定义单元格、响应与提示。

use super::*;

/// One row's cells, declared in column order inside [`Table::show`].
///
/// # Examples
///
/// ```
/// # use fui::{Align, TableColumn};
/// # let items = [("Coffee", 3.5), ("Tea", 2.0)];
/// # fui::doctest::show(move |ui| {
/// let columns = [TableColumn::new("Item"), TableColumn::new("Price").w(80).align(Align::End)];
/// ui.table(&columns, items.len()).show(|row, i| {
///     let (name, price) = items[i];
///     row.text(name);
///     row.text(format_args!("{price:.2}")).mono();
/// });
/// # });
/// ```
pub struct TableRow<'r, 'a> {
    pub(super) ui: &'r mut Ui<'a>,
    pub(super) columns: &'r [TableColumn<'r>],
    /// Negative means never dragged. May be empty without resizable columns.
    pub(super) widths: &'r [f32],
    pub(super) column: usize,
    pub(super) open: Option<(Id, [u32; KINDS])>,
    pub(super) hit: Response,
}

impl<'a> TableRow<'_, 'a> {
    /// Declares the next cell with `text` on one line, shortened when it does not fit.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name"), TableColumn::new("Size").w(80)];
    /// ui.table(&columns, 1).show(|row, _| {
    ///     row.text("report.txt");
    ///     row.text("12 KB").muted();
    /// });
    /// # });
    /// ```
    pub fn text(&mut self, text: impl Display) -> Element<'_, 'a, Text> {
        self.next_cell();
        self.ui.text(text)
    }

    /// Declares the next cell with content from `f` and returns its result.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{IconName, TableColumn};
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name")];
    /// ui.table(&columns, 1).show(|row, _| {
    ///     row.cell(|ui| {
    ///         ui.row().gap(8).children(|ui| {
    ///             ui.icon(IconName::Folder);
    ///             ui.text("Documents");
    ///         });
    ///     });
    /// });
    /// # });
    /// ```
    pub fn cell<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        self.next_cell();
        let result = f(self.ui);
        self.close_cell();
        result
    }

    /// The row's response, for what is built on a whole row, such as [`Ui::drag_out`]: its clicks,
    /// hover and presses go to the table as they do without asking for it, and the table keeps
    /// its selection and keys.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{DragOut, TableColumn};
    /// # let paths = ["/tmp/a.txt", "/tmp/b.txt"];
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name")];
    /// ui.table(&columns, paths.len()).show(|row, i| {
    ///     let response = row.response();
    ///     row.cell(|ui| {
    ///         ui.text(paths[i]).truncate();
    ///         ui.drag_out(&response, || DragOut::files([paths[i]]));
    ///     });
    /// });
    /// # });
    /// ```
    pub fn response(&self) -> Response {
        self.hit
    }

    /// Shows `text`, formatted only on hover, in a tooltip over this row.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// # let paths = ["/tmp/a.txt", "/tmp/b.txt"];
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name")];
    /// ui.table(&columns, paths.len()).show(|row, i| {
    ///     row.text(paths[i]).truncate();
    ///     row.tooltip(paths[i]);
    /// });
    /// # });
    /// ```
    pub fn tooltip(&mut self, text: impl Display) {
        if self.hit.hovered {
            self.ui.tooltip(&self.hit, text);
        }
    }

    fn next_cell(&mut self) {
        self.close_cell();
        debug_assert!(
            self.column < self.columns.len(),
            "a table row has more cells than columns"
        );
        let Some(column) = self.columns.get(self.column) else {
            return;
        };
        let width = self.widths.get(self.column).copied().unwrap_or(-1.0);
        self.column += 1;
        let ui = &mut *self.ui;
        let id = ui.next_id(Kind::Container);
        ui.open(column.cell(width), Content::Box);
        self.open = Some((ui.parent, ui.counts));
        (ui.parent, ui.counts) = (id, [0; KINDS]);
    }

    fn close_cell(&mut self) {
        if let Some((parent, counts)) = self.open.take() {
            let ui = &mut *self.ui;
            ui.ctx.tree.close();
            (ui.parent, ui.counts) = (parent, counts);
        }
    }

    pub(super) fn finish(mut self) {
        self.close_cell();
        debug_assert_eq!(
            self.column,
            self.columns.len(),
            "a table row has fewer cells than columns"
        );
        while self.column < self.columns.len() {
            self.next_cell();
            self.close_cell();
        }
    }
}
