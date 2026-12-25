//! `Ui::table` 构建器（`Table`）：列宽分配、绑定的排序与列宽状态。

use super::*;

impl<'u, 'a> Table<'u, 'a> {
    /// The row height in logical pixels. Rows hold text, so the height grows with the window's
    /// text size as the theme's heights do.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// # let names = ["Alpha", "Beta", "Gamma"];
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name")];
    /// ui.table(&columns, names.len()).row_height(24).show(|row, i| {
    ///     row.text(names[i]).text_sm();
    /// });
    /// # });
    /// ```
    pub fn row_height(mut self, row_height: impl Length) -> Self {
        self.row_height = self.ui.ctx.theme.taller(row_height.px().max(1.0));
        self
    }

    /// The height including the header; a plain length is a fixed height. By default the table is
    /// as tall as its rows, up to 240 logical pixels, and scrolls beyond that.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// # let names = ["Alpha", "Beta", "Gamma"];
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name")];
    /// ui.table(&columns, names.len()).h(160).show(|row, i| {
    ///     row.text(names[i]);
    /// });
    /// # });
    /// ```
    pub fn h(mut self, height: impl Into<Sizing>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Takes the remaining height.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// # let names = ["Alpha", "Beta", "Gamma"];
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name")];
    /// ui.column().w_fill().h(300).children(|ui| {
    ///     ui.table(&columns, names.len()).h_fill().show(|row, i| {
    ///         row.text(names[i]);
    ///     });
    /// });
    /// # });
    /// ```
    pub fn h_fill(self) -> Self {
        self.h(Sizing::FILL)
    }

    /// Sets when the table's scrollbar shows: by default while the pointer is over it and while
    /// it scrolls.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Scrollbar;
    /// # let columns = [fui::TableColumn::new("Name")];
    /// # fui::doctest::show(move |ui| {
    /// ui.table(&columns, 500).scrollbar(Scrollbar::Auto).show(|row, index| {
    ///     row.text(format_args!("Row {}", index + 1));
    /// });
    /// # });
    /// ```
    pub fn scrollbar(mut self, show: Scrollbar) -> Self {
        self.setup.show = show;
        self
    }

    /// Keeps a strip of the table for its scrollbar, so that the bar covers no row, and showing
    /// or hiding it moves nothing: for rows with buttons at their far edge.
    ///
    /// # Examples
    ///
    /// ```
    /// # let columns = [fui::TableColumn::new("Name")];
    /// # fui::doctest::show(move |ui| {
    /// ui.table(&columns, 500).scrollbar_gutter().show(|row, index| {
    ///     row.text(format_args!("Row {}", index + 1));
    /// });
    /// # });
    /// ```
    pub fn scrollbar_gutter(mut self) -> Self {
        self.setup.gutter = true;
        self
    }

    /// Brings the table to rest with a row's start at its start: once the user stops
    /// scrolling it, it glides to the nearest, as a carousel or a paged list does. Scrolling from
    /// code leaves it where it puts it.
    ///
    /// # Examples
    ///
    /// ```
    /// # let columns = [fui::TableColumn::new("Name")];
    /// # fui::doctest::show(move |ui| {
    /// ui.table(&columns, 500).snap_start().show(|row, index| {
    ///     row.text(format_args!("Row {}", index + 1));
    /// });
    /// # });
    /// ```
    pub fn snap_start(mut self) -> Self {
        self.setup.snap = Some(Align::Start);
        self
    }

    /// Brings the table to rest with a row's center at its center: once the user stops
    /// scrolling it, it glides to the nearest, as a carousel or a paged list does. Scrolling from
    /// code leaves it where it puts it.
    ///
    /// # Examples
    ///
    /// ```
    /// # let columns = [fui::TableColumn::new("Name")];
    /// # fui::doctest::show(move |ui| {
    /// ui.table(&columns, 500).snap_center().show(|row, index| {
    ///     row.text(format_args!("Row {}", index + 1));
    /// });
    /// # });
    /// ```
    pub fn snap_center(mut self) -> Self {
        self.setup.snap = Some(Align::Center);
        self
    }

    /// Brings the table to rest with a row's end at its end: once the user stops
    /// scrolling it, it glides to the nearest, as a carousel or a paged list does. Scrolling from
    /// code leaves it where it puts it.
    ///
    /// # Examples
    ///
    /// ```
    /// # let columns = [fui::TableColumn::new("Name")];
    /// # fui::doctest::show(move |ui| {
    /// ui.table(&columns, 500).snap_end().show(|row, index| {
    ///     row.text(format_args!("Row {}", index + 1));
    /// });
    /// # });
    /// ```
    pub fn snap_end(mut self) -> Self {
        self.setup.snap = Some(Align::End);
        self
    }

    /// Binds the selected row, which is highlighted. Without it the table keeps the row itself.
    ///
    /// A click or secondary click on a row, or the arrow keys while focused, change it. It is an
    /// index: when rows past it are removed, it is cleared, and the table reports a change. When
    /// rows before it are removed or the rows are reordered, update it to follow the record.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// # let mut picked = None;
    /// # let names = ["Alpha", "Beta", "Gamma"];
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name")];
    /// ui.table(&columns, names.len()).selected(&mut picked).show(|row, i| {
    ///     row.text(names[i]);
    /// });
    /// # });
    /// ```
    pub fn selected(mut self, row: &'u mut Option<usize>) -> Self {
        self.selected = Some(row);
        self
    }

    /// Allows selecting several rows, bound to `rows`.
    ///
    /// Click selects a row, Command-click (Control outside macOS) toggles it and Shift-click
    /// selects from the last non-Shift one. Focused arrows move, or with Shift extend, the
    /// selection; Command + A selects all. [`selected`](Table::selected) is the last chosen.
    /// Rows past the end are taken out of it, as for `selected`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::collections::BTreeSet;
    /// # use fui::TableColumn;
    /// # let mut picked = BTreeSet::new();
    /// # let names = ["Alpha", "Beta", "Gamma"];
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name")];
    /// ui.table(&columns, names.len()).selection(&mut picked).show(|row, i| {
    ///     row.text(names[i]);
    /// });
    /// ui.text(format_args!("{} selected", picked.len()));
    /// # });
    /// ```
    pub fn selection(mut self, rows: &'u mut BTreeSet<usize>) -> Self {
        self.selection = Some(rows);
        self
    }

    /// Binds the widths of [resizable](TableColumn::resizable) columns, to keep them.
    ///
    /// One logical-pixel width per column; negative means declared. An empty vector is filled.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// # let mut widths = Vec::new();
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name").w(200).resizable(), TableColumn::new("Size")];
    /// ui.table(&columns, 3).column_widths(&mut widths).show(|row, i| {
    ///     row.text(format_args!("File {i}"));
    ///     row.text("1 KB");
    /// });
    /// // Save `widths` with the application's settings.
    /// # });
    /// ```
    pub fn column_widths(mut self, widths: &'u mut Vec<f32>) -> Self {
        self.column_widths = Some(widths);
        self
    }

    /// Binds the sort; `None` means unsorted.
    ///
    /// [Sortable](TableColumn::sortable) headers become buttons that change it. The table does not
    /// reorder rows: declare them sorted when [`TableResponse::sort_changed`] is true.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Sort, TableColumn};
    /// # let mut sizes = vec![30_u64, 10, 20];
    /// # let mut sort = Some(Sort::ascending(0));
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Size").sortable()];
    /// let table = ui.table(&columns, sizes.len()).sort(&mut sort).show(|row, i| {
    ///     row.text(sizes[i]);
    /// });
    /// if table.sort_changed() {
    ///     match sort {
    ///         Some(sort) => sizes.sort_by(|a, b| sort.order(a.cmp(b))),
    ///         None => {} // Back to the original order.
    ///     }
    /// }
    /// # });
    /// ```
    pub fn sort(mut self, sort: &'u mut Option<Sort>) -> Self {
        self.sort = Some(sort);
        self
    }
}
