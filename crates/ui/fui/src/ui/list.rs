//! Virtual list: only visible rows are built, laid out and drawn.

use std::hash::Hash;

use std::ops::Range;

use rows::{Aim, Places, RowScope};

pub(crate) use rows::{ListRows, RowGoal, RowHeight, RowRequest};

use super::scroll::{ScrollSetup, Scrollbar};

use super::{Kind, Response, Ui};

use crate::context::{ScrollState, across, scroll_px};

use crate::element::Content;

use crate::id::Id;

use crate::motion::MotionEffect;

use crate::style::{Align, Length, Sizing, Style};

mod culled;
mod options;
mod plan;
mod scroll;

pub(crate) mod rows;

/// The least scroll from `offset` that shows a row `height` tall at `top`, or its top if it is
/// taller than `viewport`. The layout clamps it to the end.
pub(super) fn reveal(offset: f32, viewport: f32, top: f32, height: f32) -> f32 {
    offset.max(top + height - viewport).min(top).max(0.0)
}

/// What a virtual list shows.
pub(crate) struct Rows<'k> {
    pub(crate) count: usize,
    pub(crate) height: RowHeight,
    /// Without keys, a row's scope is that of its index.
    pub(crate) key: Option<RowScope<'k>>,
    pub(crate) stick_to_end: bool,
    /// For a list that also scrolls across: the id its positions are kept under, and the width
    /// its rows have at least.
    pub(crate) sideways: Option<(Id, f32)>,
}

/// A virtual list with its rows to build settled and their keys read.
struct Planned {
    id: Id,
    state: ScrollState,
    offset: f32,
    built: Range<usize>,
    /// The space of the rows before and after those built.
    above: f32,
    below: f32,
    /// The height of every row, if they have one.
    fixed: Option<f32>,
    /// Where the built rows' scopes start in `Context::row_scopes`, with keys.
    scopes: Option<usize>,
    /// The least width of rows that also scroll across.
    width: Option<f32>,
}

/// Rows of one height in any scroll area, of which only those near view are built; the others
/// leave their space. Created by [`Ui::begin_culled`].
pub(crate) struct Culled {
    id: Id,
    node: u32,
    window: (f32, f32),
    row_height: f32,
    next: usize,
    skipped: usize,
}

/// A virtual list being declared; created by [`Ui::list`]. It fills its container's width by
/// default.
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// ui.list(1000).row_height(24).h(240).show(|ui, row| {
///     ui.text(format_args!("Line {}", row + 1));
/// });
/// # });
/// ```
#[must_use = "a list is placed by `show`"]
pub struct List<'u, 'a> {
    ui: &'u mut Ui<'a>,
    count: usize,
    height: RowHeight,
    style: Style,
    stick_to_end: bool,
    setup: ScrollSetup,
}

/// A virtual list whose rows have keys, ready to place; created by [`List::row_key`].
///
/// # Examples
///
/// ```
/// # let names = ["Alpha", "Beta"];
/// # fui::doctest::show(move |ui| {
/// let keyed = ui.list(names.len()).h(120).row_key(|row| names[row]);
/// keyed.show(|ui, row| {
///     ui.text(names[row]);
/// });
/// # });
/// ```
#[must_use = "a list is placed by `show`"]
pub struct KeyedList<'u, 'a> {
    ui: &'u mut Ui<'a>,
    plan: Planned,
    style: Style,
    setup: ScrollSetup,
}

impl<'a> KeyedList<'_, 'a> {
    /// Places the list, as [`List::show`] does.
    ///
    /// # Examples
    ///
    /// ```
    /// # let lines = [(1, "Started"), (2, "Done")];
    /// # fui::doctest::show(move |ui| {
    /// ui.list(lines.len()).h(120).row_key(|row| lines[row].0).show(|ui, row| {
    ///     ui.text(lines[row].1);
    /// });
    /// # });
    /// ```
    pub fn show(self, row: impl FnMut(&mut Ui<'a>, usize)) -> Response {
        let ui = self.ui;
        let live = !ui.disabled;
        let (id, widgets) = ui.build_rows(self.plan, self.style, self.setup, live, row);
        let mut response = ui.respond(id);
        response.hovered = live && ui.within(id, widgets, ui.ctx.hovered());
        response.pressed = live && ui.within(id, widgets, ui.ctx.active.or(ui.ctx.touched));
        response.secondary_clicked = live && ui.within(id, widgets, ui.ctx.secondary);
        response.middle_clicked = live && ui.within(id, widgets, ui.ctx.middle_clicked);
        response
    }
}
