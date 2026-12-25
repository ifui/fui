//! Tables with a fixed header and a virtualized body, declared cell by cell.

use std::cmp::Ordering;

use std::collections::BTreeSet;

use std::fmt::Display;

use std::ops::RangeInclusive;

use fui_render::Rect;

use super::list::{RowHeight, Rows};

use super::scroll::{ScrollSetup, Scrollbar};

use super::{Element, IconName, KINDS, Kind, Response, Text, Ui};

use crate::context::{across, scroll_px};

use crate::element::Content;

use crate::id::Id;

use crate::input::{CursorIcon, Key, KeySet};

use crate::style::{Align, Length, Sizing, Style};

mod builder;
mod column;
mod header;
mod response;
mod row;
mod show;
mod sort;

pub use column::TableColumn;
pub use response::TableResponse;
pub use row::TableRow;
pub use sort::Sort;
pub use sort::SortDirection;

/// A table being declared, created by [`Ui::table`].
///
/// Defaults: the container's width, as tall as the rows up to 240, rows of the theme's row height.
///
/// # Examples
///
/// ```
/// # use fui::TableColumn;
/// # let mut selected = None;
/// # fui::doctest::show(move |ui| {
/// let columns = [TableColumn::new("No.").w(80), TableColumn::new("Content")];
/// let table = ui.table(&columns, 1000).row_height(24).h(200).selected(&mut selected);
/// table.show(|row, i| {
///     row.text(i + 1);
///     row.text(format_args!("Row {}", i + 1));
/// });
/// # });
/// ```
#[must_use = "a table is placed by `show`"]
pub struct Table<'u, 'a> {
    ui: &'u mut Ui<'a>,
    columns: &'u [TableColumn<'u>],
    rows: usize,
    row_height: f32,
    /// `None` fits the rows, up to [`MAX_HEIGHT`].
    height: Option<Sizing>,
    selected: Option<&'u mut Option<usize>>,
    selection: Option<&'u mut BTreeSet<usize>>,
    sort: Option<&'u mut Option<Sort>>,
    column_widths: Option<&'u mut Vec<f32>>,
    setup: ScrollSetup,
}

/// Tallest table that fits its rows, in logical pixels at a text scale of 1; a longer one scrolls.
const MAX_HEIGHT: f32 = 240.0;

impl<'a> Ui<'a> {
    /// A table with the columns `columns` and `rows` rows.
    ///
    /// It fills the width it is given. Columns wider than that scroll across, the header with the
    /// rows; Left and Right scroll them while the table has the keyboard. In a scroll area that
    /// itself scrolls across, the table is as wide as its columns and the area scrolls.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TableColumn;
    /// # fui::doctest::show(move |ui| {
    /// let files = [("report.txt", "12 KB"), ("photo.png", "2.4 MB")];
    /// let columns = [TableColumn::new("Name"), TableColumn::new("Size").w(80)];
    /// ui.table(&columns, files.len()).show(|row, i| {
    ///     let (name, size) = files[i];
    ///     row.text(name);
    ///     row.text(size).muted();
    /// });
    /// # });
    /// ```
    pub fn table<'u>(&'u mut self, columns: &'u [TableColumn<'u>], rows: usize) -> Table<'u, 'a> {
        let row_height = self.ctx.theme.row_height;
        Table {
            ui: self,
            columns,
            rows,
            row_height,
            height: None,
            selected: None,
            selection: None,
            sort: None,
            column_widths: None,
            setup: ScrollSetup::default(),
        }
    }
}

/// Between columns, and before the first and after the last.
const COLUMN_GAP: f32 = 12.0;

const RESIZE_HANDLE: f32 = 7.0;

/// The narrowest a column is dragged, and one that fills gets.
const MIN_COLUMN: f32 = 40.0;

/// How far Left and Right scroll a table across.
const ACROSS_STEP: f32 = 40.0;

/// The least width the columns are laid out in: a column of a set width has that, any other the
/// minimum, with the space around them.
fn content_width(columns: &[TableColumn<'_>], widths: &[f32]) -> f32 {
    let each = columns.iter().enumerate().map(|(i, column)| {
        match column.cell(widths.get(i).copied().unwrap_or(-1.0)).width {
            Sizing::Fixed(width) => width,
            _ => MIN_COLUMN,
        }
    });
    each.sum::<f32>() + COLUMN_GAP * (columns.len() + 1) as f32
}
