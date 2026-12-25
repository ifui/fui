//! Reorderable lists: items the user drags, or moves with the keyboard, into a new order.

mod show;

use std::hash::Hash;

use super::collapsible::REVEAL;
use super::drag::ActiveDrag;
use super::{Kind, Response, Ui};
use crate::element::Content;
use crate::id::Id;
use crate::input::{CursorIcon, Key, KeyCode, KeySet};
use crate::layout::Place;
use crate::motion::MotionEffect;
use crate::style::{Length, Style};
use fui_render::Corners;

/// The payload of a drag that moves an item within the list `0`.
struct Lifted(Id);

/// An item carried by the pointer.
#[derive(Debug, Clone, Copy)]
struct Lift {
    item: Id,
    /// Its index when picked up, and the one it would take if let go now.
    from: usize,
    to: usize,
    /// Where the pointer holds it, from its start along the list.
    grab: f32,
    /// Where it is drawn, from the start of the list.
    at: f32,
}

/// An item as laid out: its size along the list, and its start and size across it.
#[derive(Debug, Clone, Copy)]
struct Laid {
    item: Id,
    size: f32,
    cross: f32,
    width: f32,
}

/// What a list keeps from pass to pass.
#[derive(Debug, Default)]
struct Order {
    /// The items in the order shown last pass, as laid out.
    items: Vec<Laid>,
    /// This pass's items in their own order, and the order they are shown in: buffers kept so
    /// that steady frames allocate nothing.
    laid: Vec<Laid>,
    shown: Vec<usize>,
    lift: Option<Lift>,
    /// The item let go or put back, sliding into its place over the others.
    landing: Option<Id>,
    /// The item the pointer was over or pressed last pass, its controls included.
    hovered: Option<Id>,
    pressed: Option<Id>,
    /// Items are sliding to new places, after the order changed.
    settling: bool,
}

/// A reorderable list being declared, created by [`Ui::reorderable`].
///
/// # Examples
///
/// ```
/// # let mut tasks = vec!["Write", "Review", "Ship"];
/// # fui::doctest::show(move |ui| {
/// ui.reorderable(&mut tasks, |task| *task).gap(4).show(|ui, task, _| {
///     ui.text(*task);
/// });
/// # });
/// ```
#[must_use = "a reorderable list is declared by `show`"]
pub struct Reorderable<'u, 'a, T, K> {
    ui: &'u mut Ui<'a>,
    items: &'u mut [T],
    key: K,
    row: bool,
    gap: f32,
    fill: bool,
}

impl<T, K> std::fmt::Debug for Reorderable<'_, '_, T, K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reorderable").finish_non_exhaustive()
    }
}

impl<'a> Ui<'a> {
    /// A list of `items` the user reorders: an item dragged along the list lifts, its neighbors
    /// slide out of its way, and letting go moves it there in `items`. Each item is told apart by
    /// `key`, which must stay the same as it moves, such as an id.
    ///
    /// A drag starts from any part of an item that is not a control of its own, such as a button
    /// or a text input, which keep working, a few pixels after the press, or from a long press on
    /// a touch screen; near the edge of a scroll area, the area scrolls. Escape puts the item back. Each item takes focus, and Alt (Option on
    /// macOS) with the arrow keys moves the focused one. Items also slide when added or removed.
    /// Every item is built, so the list suits tens of items, not thousands.
    ///
    /// # Examples
    ///
    /// ```
    /// struct Task {
    ///     id: u32,
    ///     title: &'static str,
    /// }
    /// # let mut tasks = vec![Task { id: 1, title: "Write" }, Task { id: 2, title: "Ship" }];
    /// # fui::doctest::show(move |ui| {
    /// let moved = ui.reorderable(&mut tasks, |task| task.id).w_fill().show(|ui, task, _| {
    ///     ui.card().children(|ui| {
    ///         ui.text(task.title);
    ///     });
    /// });
    /// if let Some((from, to)) = moved {
    ///     // Save the new order; the task at `from` is now at `to`.
    ///     let _ = (from, to);
    /// }
    /// # });
    /// ```
    pub fn reorderable<'u, T, H: Hash, K: Fn(&T) -> H>(
        &'u mut self,
        items: &'u mut [T],
        key: K,
    ) -> Reorderable<'u, 'a, T, K> {
        Reorderable {
            ui: self,
            items,
            key,
            row: false,
            gap: 0.0,
            fill: false,
        }
    }
}

impl<'a, T, H: Hash, K: Fn(&T) -> H> Reorderable<'_, 'a, T, K> {
    /// Lays the items out in a row, as tabs are, instead of a column.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut tabs = vec!["main.rs", "lib.rs"];
    /// # fui::doctest::show(move |ui| {
    /// ui.reorderable(&mut tabs, |tab| *tab).row().gap(2).show(|ui, tab, item| {
    ///     // The item is the tab: a click chooses it, a drag moves it.
    ///     let color = if item.hovered() { ui.theme().foreground } else { ui.theme().muted_foreground };
    ///     ui.row().px(8).h(28).children(|ui| {
    ///         ui.text(*tab).text_color(color);
    ///     });
    /// });
    /// # });
    /// ```
    pub fn row(mut self) -> Self {
        self.row = true;
        self
    }

    /// The space between items.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut tasks = vec!["Write", "Ship"];
    /// # fui::doctest::show(move |ui| {
    /// ui.reorderable(&mut tasks, |task| *task).gap(8).show(|ui, task, _| {
    ///     ui.text(*task);
    /// });
    /// # });
    /// ```
    pub fn gap(mut self, gap: impl Length) -> Self {
        self.gap = gap.px();
        self
    }

    /// Takes the available width.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut tasks = vec!["Write", "Ship"];
    /// # fui::doctest::show(move |ui| {
    /// ui.reorderable(&mut tasks, |task| *task).w_fill().show(|ui, task, _| {
    ///     ui.text(*task);
    /// });
    /// # });
    /// ```
    pub fn w_fill(mut self) -> Self {
        self.fill = true;
        self
    }
}
