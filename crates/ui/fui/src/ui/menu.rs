//! The menu row shared by context menus, menu bar menus, popovers and select lists.

use std::fmt::Display;

use std::ops::Range;

use std::time::Duration;

use super::collapsible::ARROW;

use super::indicator;

use super::{Element, IconSource, Kind, OverlayPlace, Response, Ui, Widget};

use crate::action::{Action, ActionKey};

use crate::element::Content;

use crate::id::Id;

use crate::input::{Key, KeySet, Shortcut};

use crate::layout::{FLOAT_GAP, Place, Side};

use crate::style::{Align, Style};

use fui_render::Rect;

mod builder;
mod entry;
mod panel;
mod row;
mod submenu;

/// A menu item, declared with [`Ui::menu_item`] and set up through [`Element`].
///
/// # Examples
///
/// ```
/// # use fui::{IconName, Shortcut};
/// # fui::doctest::show(move |ui| {
/// let target = ui.button("report.txt").ghost().response();
/// ui.context_menu(&target).children(|ui| {
///     ui.menu_item("Copy").icon(IconName::Copy).shortcut(Shortcut::command('c'));
///     ui.menu_separator();
///     ui.menu_item("Delete").icon(IconName::Trash).danger();
/// });
/// # });
/// ```
#[derive(Debug, Clone, Default)]
pub struct MenuItem {
    row: MenuRow,
}

/// The submenus of a menu panel, kept between frames.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct MenuState {
    /// The row whose submenu is open, and its panel.
    open: Option<Id>,
    panel: Option<Id>,
    /// The row under the pointer that has already opened or closed a submenu.
    acted: Option<Id>,
    /// The last pointer point on the open row: the apex of the triangle whose near edge is the
    /// open panel's edge facing the row, through which the pointer may travel to that panel.
    anchor: Option<(f32, f32)>,
    /// The row the moving highlight is on.
    active: Option<Id>,
    /// The pointer position last pass, to tell its movement from keyboard focus.
    pointer: Option<(f32, f32)>,
}

/// The menu panel being declared.
#[derive(Debug, Clone, Copy)]
pub(super) struct MenuScope {
    state: MenuState,
    /// The row under the pointer this pass.
    hovered: Option<Id>,
    /// The row with keyboard focus this pass.
    focused: Option<Id>,
    /// Whether a submenu in this panel took Left or Right this pass.
    left_consumed: bool,
    right_consumed: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct MenuOutcome {
    pub(super) chosen: bool,
    pub(super) left_consumed: bool,
    pub(super) right_consumed: bool,
}

/// A submenu in a menu, declared with [`Ui::submenu`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// let file = ui.button("report.txt").ghost().response();
/// ui.context_menu(&file).children(|ui| {
///     ui.menu_item("Open");
///     ui.submenu("Export").children(|ui| {
///         ui.menu_item("PDF");
///         ui.menu_item("PNG");
///     });
/// });
/// # });
/// ```
#[must_use = "a submenu is declared by `children`"]
pub struct Submenu<'u, 'a> {
    ui: &'u mut Ui<'a>,
    row: MenuRow,
    disabled: bool,
}

#[derive(Debug, Clone, Default)]
pub(super) struct MenuRow {
    pub(super) text: Range<u32>,
    /// Whether a select option is current; `None` for menu items.
    pub(super) checked: Option<bool>,
    /// Whether an item that is switched on and off is on; `None` for the others.
    pub(super) toggled: Option<bool>,
    /// A second, quieter line under the text.
    pub(super) description: Option<Range<u32>>,
    pub(super) icon: Option<IconSource>,
    pub(super) shortcut: Option<Shortcut>,
    pub(super) danger: bool,
    pub(super) action: Option<ActionKey>,
    /// Whether this row opens a submenu, and whether it is currently open.
    pub(super) submenu: Option<bool>,
}

/// The least width of a menu, in logical pixels.
pub(super) const MENU_MIN_WIDTH: f32 = 192.0;

/// Space kept between an item's text and its shortcut or arrow, beyond the row's gap.
const SHORTCUT_GAP: f32 = 16.0;

/// Size of the check at the end of a chosen row.
const CHECK: (f32, f32) = (10.0, 8.0);

/// How long the pointer rests on another row before it takes over from an open submenu.
const SWITCH_DELAY: Duration = Duration::from_millis(300);

/// How long the pointer may travel through the triangle toward an open submenu's panel before
/// another row takes over anyway.
const TRAVEL_LIMIT: Duration = Duration::from_millis(600);

/// The check at the end of a chosen or switched-on row, in the accent color, a part of the row.
pub(super) fn check_mark(ui: &mut Ui<'_>) {
    let (w, h) = CHECK;
    ui.canvas(w, h).paint(|p| {
        let c = p.theme().accent;
        p.line((1.0, 4.0), (4.0, 7.0), 1.5, c);
        p.line((4.0, 7.0), (9.0, 1.0), 1.5, c);
    });
    ui.part_of_parent();
}

/// Whether the pointer at `to`, having moved from `from`, is inside the triangle between the
/// point `anchor` on the open row and the near edge of `panel`, and moving toward the panel.
fn heading_to_panel(anchor: (f32, f32), panel: Rect, from: (f32, f32), to: (f32, f32)) -> bool {
    if panel.w <= 0.0 || panel.h <= 0.0 {
        return false;
    }
    // The side the panel was laid out on decides which edge faces the row.
    let right = panel.x + panel.w / 2.0 > anchor.0;
    let toward = if right { to.0 - from.0 } else { from.0 - to.0 };
    if toward <= 0.0 {
        return false;
    }
    let near = if right { panel.x } else { panel.right() };
    let (top, bottom) = ((near, panel.y), (near, panel.bottom()));
    let cross = |a: (f32, f32), b: (f32, f32), p: (f32, f32)| {
        (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
    };
    let (d1, d2, d3) = (
        cross(anchor, top, to),
        cross(top, bottom, to),
        cross(bottom, anchor, to),
    );
    (d1 >= 0.0 && d2 >= 0.0 && d3 >= 0.0) || (d1 <= 0.0 && d2 <= 0.0 && d3 <= 0.0)
}

/// The rectangle of `item` relative to `container`, as laid out last pass.
fn content_rect(ui: &Ui<'_>, container: Id, item: Id) -> Option<Rect> {
    let outer = ui.ctx.full_rect_of(container)?;
    let inner = ui.ctx.full_rect_of(item)?;
    Some(Rect::new(
        inner.x - outer.x,
        inner.y - outer.y,
        inner.w,
        inner.h,
    ))
}

impl Widget for MenuItem {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.menu_row(self.row)
    }
}
