//! Single- and multiple-selection trees with WAI-ARIA tree view keyboard behavior.

use std::collections::BTreeSet;

use std::fmt::Display;

use std::hash::Hash;

use std::ops::Range;

use super::collapsible::REVEAL;

use super::{IconSource, Response, Ui};

use crate::element::Content;

use crate::id::Id;

use crate::input::{Key, KeySet};

use crate::style::Style;

mod item;
mod nav;

/// Width of the column the arrow is in, in logical pixels; leaves keep it so labels align.
const ARROW: f32 = 14.0;

/// How far each level is indented.
const INDENT: f32 = 16.0;

/// Space between the row's fill and its content, on each side.
const PAD: f32 = 6.0;

/// A row recorded in one pass for keyboard handling in the next.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TreeLine {
    pub(crate) tree: Id,
    pub(crate) item: Id,
    /// `None` at the top level.
    pub(crate) parent: Option<Id>,
    pub(crate) branch: bool,
    pub(crate) open: bool,
    pub(crate) selected: bool,
}

const NAVIGATION_KEYS: KeySet = KeySet::of(&[
    Key::Up,
    Key::Down,
    Key::Left,
    Key::Right,
    Key::Home,
    Key::End,
]);

const MULTI_NAVIGATION_KEYS: KeySet = NAVIGATION_KEYS.union(KeySet::of(&[Key::SelectAll]));

/// The set a multiple selection goes into. Behind a reference, it needs no ordering of the items
/// of a tree with one selection.
trait Selected<T> {
    fn contains(&self, value: &T) -> bool;
    /// Adds `value` if missing; returns whether it was.
    fn insert(&mut self, value: &T) -> bool;
    fn remove(&mut self, value: &T) -> bool;
    fn clear(&mut self);
    fn len(&self) -> usize;
}

impl<T: Ord + Clone> Selected<T> for BTreeSet<T> {
    fn contains(&self, value: &T) -> bool {
        BTreeSet::contains(self, value)
    }

    fn insert(&mut self, value: &T) -> bool {
        !BTreeSet::contains(self, value) && BTreeSet::insert(self, value.clone())
    }

    fn remove(&mut self, value: &T) -> bool {
        BTreeSet::remove(self, value)
    }

    fn clear(&mut self) {
        BTreeSet::clear(self);
    }

    fn len(&self) -> usize {
        BTreeSet::len(self)
    }
}

/// Multi-selection action planned for this pass before items are declared.
#[derive(Clone, Copy)]
enum TreeOp {
    None,
    /// Replace selection with only `Id`.
    Only(Id),
    /// Toggle `Id` in the selection.
    Toggle(Id),
    /// Replace selection with the rows from one end to the other, with `lead` recorded in
    /// `selected`.
    Range {
        ends: (Id, Id),
        lead: Id,
    },
    /// Select every visible (non-closing) item in the tree.
    All,
}

/// Result of keyboard navigation on a focused tree.
struct TreeNav {
    focus: Option<Id>,
    start: Option<usize>,
    target: Option<usize>,
    range_move: bool,
    select_all: bool,
}

/// A tree being declared, created by [`Ui::tree`].
///
/// # Examples
///
/// ```
/// # use fui::IconName;
/// # let mut selected = None;
/// # fui::doctest::show(move |ui| {
/// ui.tree(&mut selected).children(|tree| {
///     tree.item("src", "src").icon(IconName::Folder).children(|tree| {
///         tree.item("src/main.rs", "main.rs").icon(IconName::File).show();
///     });
///     tree.item("README.md", "README.md").icon(IconName::File).show();
/// });
/// # });
/// ```
#[must_use = "a tree is declared by `children`"]
pub struct Tree<'u, 'a, T> {
    ui: &'u mut Ui<'a>,
    selected: &'u mut Option<T>,
    selection: Option<&'u mut dyn Selected<T>>,
    expanded: Option<&'u mut dyn Selected<T>>,
}

/// Declares items, passed to [`Tree::children`] and [`TreeItem::children`].
///
/// # Examples
///
/// ```
/// # let mut selected = None;
/// # fui::doctest::show(move |ui| {
/// ui.tree(&mut selected).children(|tree| {
///     let notes = tree.item("notes", "Notes").show();
///     tree.ui().context_menu(&notes).children(|ui| {
///         ui.menu_item("Rename");
///     });
/// });
/// # });
/// ```
pub struct TreeUi<'t, 'a, T> {
    ui: &'t mut Ui<'a>,
    selected: &'t mut Option<T>,
    selection: Option<&'t mut dyn Selected<T>>,
    expanded: Option<&'t mut dyn Selected<T>>,
    op: TreeOp,
    /// The rows declared so far reached one end of a range and not the other.
    between: bool,
    tree: Id,
    parent: Option<Id>,
    depth: usize,
    /// The item reached by keyboard, selected when declared.
    focus: Option<Id>,
    /// An item was selected last pass.
    has_selected: bool,
    /// Focus is on one of the tree's items.
    focused: bool,
    /// Whether this pass already gave one item the tree's Tab stop.
    tab_stop_placed: bool,
    /// A row this pass is selected: rows far from view after it need no look at the selection.
    found_selected: bool,
    /// Rows a click or range selects this pass, and their items but the one chosen last.
    chosen: usize,
    kept: Vec<T>,
    /// The next item is the tree's first.
    first: bool,
    /// The items are inside a branch that is closing: shown, but out of keyboard reach.
    closing: bool,
    /// Top of the next row in the tree's height.
    y: f32,
    /// Rows outside this range of the tree's height are not built but leave their space.
    window: (f32, f32),
    /// Height of the rows not built since the last one built.
    skipped: f32,
}

impl<T> TreeUi<'_, '_, T> {
    /// After a click or a range replaced the selection, drops what no row of this pass held, such
    /// as items in closed branches.
    fn keep_only_chosen(&mut self) {
        let Some(sel) = self.selection.as_mut() else {
            return;
        };
        if !matches!(self.op, TreeOp::Only(_) | TreeOp::Range { .. }) || sel.len() == self.chosen {
            return;
        }
        let last = self.chosen > self.kept.len();
        sel.clear();
        for value in self.kept.drain(..) {
            sel.insert(&value);
        }
        if let Some(value) = self.selected.as_ref().filter(|_| last) {
            sel.insert(value);
        }
    }

    /// Places the space of the rows not built.
    fn flush(&mut self) {
        let h = std::mem::take(&mut self.skipped);
        if h > 0.0 {
            self.ui.leaf(Style::default().w_fill().h(h), (0.0, 0.0), Content::Box);
        }
    }
}

impl<'t, 'a, T: PartialEq + Hash> TreeUi<'t, 'a, T> {
    /// An item with `value`, unique within the tree, shown as `label`.
    ///
    /// It is selected when `selected` holds its value.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # let mut selected = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.tree(&mut selected).children(|tree| {
    ///     if tree.item(7, "Trash").icon(IconName::Trash).show().submitted() {
    ///         // Double-clicked, or Enter pressed: open the trash.
    ///     }
    /// });
    /// # });
    /// ```
    pub fn item<'u>(&'u mut self, value: T, label: impl Display) -> TreeItem<'u, 't, 'a, T> {
        let label = self.ui.push_text(label);
        TreeItem {
            tree: self,
            value,
            label,
            icon: None,
            default_open: false,
        }
    }

    /// Returns the tree's [`Ui`], for item popups such as context menus.
    ///
    /// Do not declare other widgets between items with it.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut selected = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.tree(&mut selected).children(|tree| {
    ///     let item = tree.item(1, "Report.pdf").show();
    ///     tree.ui().context_menu(&item).children(|ui| {
    ///         ui.menu_item("Delete").danger();
    ///     });
    /// });
    /// # });
    /// ```
    pub fn ui(&mut self) -> &mut Ui<'a> {
        self.ui
    }
}

/// A tree item being declared, created by [`TreeUi::item`].
///
/// Place it with [`show`](TreeItem::show), or [`children`](TreeItem::children) if it has any.
///
/// # Examples
///
/// ```
/// # use fui::IconName;
/// # let mut selected = None;
/// # fui::doctest::show(move |ui| {
/// ui.tree(&mut selected).children(|tree| {
///     tree.item("docs", "docs").icon(IconName::Folder).children(|tree| {
///         tree.item("docs/guide.md", "guide.md").show();
///     });
/// });
/// # });
/// ```
#[must_use = "a tree item is placed by `show` or `children`"]
pub struct TreeItem<'u, 't, 'a, T> {
    tree: &'u mut TreeUi<'t, 'a, T>,
    value: T,
    label: Range<u32>,
    icon: Option<IconSource>,
    default_open: bool,
}
