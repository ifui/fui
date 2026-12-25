//! 表格列定义（`TableColumn`）：列宽、对齐、可排序、可调整宽度与单元格样式。

use super::*;

/// A table column: title, width and alignment.
///
/// # Examples
///
/// ```
/// # use fui::{Align, TableColumn};
/// let columns = [
///     TableColumn::new("Name").w_fill(),
///     TableColumn::new("Size").w(80).align(Align::End),
/// ];
/// # fui::doctest::show(move |ui| {
/// # ui.table(&columns, 0).show(|_, _| {});
/// # });
/// ```
#[derive(Debug, Clone, Copy)]
pub struct TableColumn<'c> {
    pub(super) title: &'c str,
    pub(super) width: Sizing,
    pub(super) align: Align,
    pub(super) sortable: bool,
    pub(super) resizable: bool,
}

impl<'c> TableColumn<'c> {
    /// Creates a column headed `title`.
    ///
    /// Columns without a set width share the remaining width.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// let columns = [TableColumn::new("Name"), TableColumn::new("Modified")];
    /// # fui::doctest::show(move |ui| {
    /// # ui.table(&columns, 0).show(|_, _| {});
    /// # });
    /// ```
    pub fn new(title: &'c str) -> TableColumn<'c> {
        TableColumn {
            title,
            width: Sizing::FILL,
            align: Align::Start,
            sortable: false,
            resizable: false,
        }
    }

    /// The width; a plain length is a fixed width.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// let columns = [TableColumn::new("Name").w_fill(), TableColumn::new("Size").w(80)];
    /// # fui::doctest::show(move |ui| {
    /// # ui.table(&columns, 0).show(|_, _| {});
    /// # });
    /// ```
    pub fn w(mut self, width: impl Into<Sizing>) -> TableColumn<'c> {
        self.width = width.into();
        self
    }

    /// Takes the remaining width, at least 40 logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// // The two columns share the table's width.
    /// let columns = [
    ///     TableColumn::new("Old name").w_fill(),
    ///     TableColumn::new("New name").w_fill(),
    /// ];
    /// # fui::doctest::show(move |ui| {
    /// # ui.table(&columns, 0).show(|_, _| {});
    /// # });
    /// ```
    pub fn w_fill(self) -> TableColumn<'c> {
        self.w(Sizing::FILL)
    }

    /// The horizontal alignment of the content: start (default), center or end.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Align, TableColumn};
    /// let columns = [TableColumn::new("Amount").w(120).align(Align::End)];
    /// # fui::doctest::show(move |ui| {
    /// # ui.table(&columns, 1).show(|row, _| {
    /// #     row.text("1,024.00");
    /// # });
    /// # });
    /// ```
    pub fn align(mut self, align: Align) -> TableColumn<'c> {
        self.align = align;
        self
    }

    /// Lets the user sort by this column.
    ///
    /// With [`Table::sort`] bound, clicking the header, or Space or Enter while it is focused,
    /// cycles ascending, descending and unsorted. A header arrow shows the direction.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Sort, TableColumn};
    /// # let mut sort = None::<Sort>;
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name").sortable(), TableColumn::new("Notes")];
    /// ui.table(&columns, 0).sort(&mut sort).show(|_, _| {});
    /// # });
    /// ```
    pub fn sortable(mut self) -> TableColumn<'c> {
        self.sortable = true;
        self
    }

    /// Lets the user resize the column by dragging its header's right edge.
    ///
    /// A double click there restores the declared width. Bind [`Table::column_widths`] to keep
    /// widths after the table is no longer shown.
    ///
    /// The edge is also a Tab stop after the header, a splitter to assistive technology: Left
    /// and Right narrow and widen the column, and Enter restores the declared width.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// let columns = [TableColumn::new("Name").w(200).resizable(), TableColumn::new("Size")];
    /// ```
    pub fn resizable(mut self) -> Self {
        self.resizable = true;
        self
    }

    /// `width` is the user's dragged width, negative if never dragged.
    pub(super) fn cell(&self, width: f32) -> Style {
        let sizing = if self.resizable && width >= 0.0 {
            Sizing::Fixed(width)
        } else {
            self.width
        };
        let style = Style::row().w(sizing);
        let style = match sizing {
            Sizing::Grow(_) => style.min_w(MIN_COLUMN),
            _ => style,
        };
        match self.align {
            Align::Center => style.justify_center(),
            Align::End => style.justify_end(),
            _ => style,
        }
    }
}
