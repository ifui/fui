//! Accessibility: describes the interface as an AccessKit tree and performs requested actions.
//!
//!
//! 无障碍节点记录与模块装配：`Access` 描述、按角色可执行的动作表，树构建在 `tree`，动作请求在 `request`。

use std::ops::Range;

use accesskit::{
    Action, ActionData, ActionRequest, Affine, Node, NodeId, Rect, Role, Toggled, TreeId, TreeInfo,
    TreeUpdate,
};

use crate::context::Context;
use crate::id::{Id, IdSet};
use crate::input::{Key, Shortcut};
use crate::layout::NONE;

const ROOT: NodeId = NodeId(u64::MAX);

/// A widget visible to assistive technology.
#[derive(Debug, Clone)]
pub(crate) struct Access {
    pub(crate) id: Id,
    pub(crate) node: u32,
    pub(crate) role: Role,
    /// Name, as a range in `strings` (as are the next four).
    pub(crate) label: Range<u32>,
    /// Text content, input text or selected option.
    pub(crate) value: Range<u32>,
    pub(crate) placeholder: Range<u32>,
    /// What the app says the control does, or a form field's help and error text.
    pub(crate) description: Range<u32>,
    /// Describes the control where `description` is empty, unless it only repeats the name.
    pub(crate) tooltip: Range<u32>,
    /// The widget this node stands for where their ids differ, as a combobox's input does: what
    /// is said of the widget goes here.
    pub(crate) owner: Option<Id>,
    pub(crate) invalid: bool,
    pub(crate) required: bool,
    pub(crate) toggled: Option<bool>,
    /// `toggled` reports neither on nor off.
    pub(crate) mixed: bool,
    pub(crate) selected: Option<bool>,
    /// The current item of a set, such as the page a navigation link leads to.
    pub(crate) current: Option<accesskit::AriaCurrent>,
    pub(crate) expanded: Option<bool>,
    /// (value, min, max, step) of sliders and progress bars.
    pub(crate) numeric: Option<(f64, f64, f64, Option<f64>)>,
    pub(crate) modal: bool,
    /// Focusable and selectable but not editable.
    pub(crate) read_only: bool,
    /// Announced when it appears or changes.
    pub(crate) live: Option<accesskit::Live>,
    pub(crate) disabled: bool,
    /// A disabled control that still accepts focus, but no activation.
    pub(crate) focus_only: bool,
    pub(crate) shortcut: Option<Shortcut>,
    pub(crate) sort: Option<accesskit::SortDirection>,
    /// Tree level, from 0 (accesskit is zero-based, unlike `aria-level`).
    pub(crate) level: Option<usize>,
    /// For a list: how many items it has, including those not built.
    pub(crate) size_of_set: Option<usize>,
    /// For a list item: its index among all, from 0.
    pub(crate) position_in_set: Option<usize>,
    /// Bounds from its own hit areas rather than its node: a link inside a paragraph.
    pub(crate) own_rect: bool,
    /// Speaks for its text, as a button does whatever its role: the text in it is not listed.
    pub(crate) speaks: bool,
}

impl Access {
    /// Whether this node is where widget `id` is described.
    pub(crate) fn is_of(&self, id: Id) -> bool {
        self.id == id || self.owner == Some(id)
    }

    pub(crate) fn new(id: Id, node: u32, role: Role) -> Access {
        Access {
            id,
            node,
            role,
            label: 0..0,
            value: 0..0,
            placeholder: 0..0,
            description: 0..0,
            tooltip: 0..0,
            owner: None,
            invalid: false,
            required: false,
            toggled: None,
            mixed: false,
            selected: None,
            current: None,
            expanded: None,
            numeric: None,
            modal: false,
            read_only: false,
            live: None,
            disabled: false,
            focus_only: false,
            shortcut: None,
            sort: None,
            level: None,
            size_of_set: None,
            position_in_set: None,
            own_rect: false,
            speaks: false,
        }
    }

    fn actions(&self) -> impl Iterator<Item = Action> + '_ {
        actions(self.role).iter().copied().filter(|&action| {
            (!self.disabled || self.focus_only && action == Action::Focus)
                && (!self.read_only || action != Action::SetValue)
        })
    }
}

fn node_id(id: Id) -> NodeId {
    NodeId(id.0)
}

/// Roles whose text children form their name or value and are not listed.
fn speaks_for_children(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::CheckBox
            | Role::RadioButton
            | Role::Switch
            | Role::ComboBox
            | Role::ListBoxOption
            | Role::MenuItem
            | Role::MenuItemCheckBox
            | Role::Tab
            | Role::Link
            | Role::ColumnHeader
            | Role::TreeItem
            | Role::TextInput
            | Role::MultilineTextInput
            | Role::PasswordInput
            | Role::SpinButton
            // Badges, keys and toasts put their text in their value.
            | Role::Label
            | Role::Alert
    )
}

mod request;
mod tree;

pub(crate) use request::AccessRequest;

fn actions(role: Role) -> &'static [Action] {
    match role {
        Role::Button
        | Role::CheckBox
        | Role::RadioButton
        | Role::Switch
        | Role::ListBoxOption
        | Role::MenuItem
        | Role::MenuItemCheckBox
        | Role::Tab
        | Role::Link
        | Role::ColumnHeader
        | Role::TreeItem => &[Action::Click, Action::Focus],
        // Rows are clickable; focus belongs to the table.
        Role::Row => &[Action::Click],
        Role::Table => &[Action::Focus],
        Role::ComboBox => &[Action::Click, Action::Focus],
        Role::TextInput | Role::MultilineTextInput | Role::PasswordInput => {
            &[Action::Focus, Action::SetValue]
        }
        Role::Slider => &[Action::Focus, Action::Increment, Action::Decrement],
        Role::SpinButton => &[
            Action::Focus,
            Action::SetValue,
            Action::Increment,
            Action::Decrement,
        ],
        // Splitters move with arrow keys, but the direction depends on orientation: no increment.
        Role::TabList | Role::Splitter | Role::TitleBar => &[Action::Focus],
        _ => &[],
    }
}
