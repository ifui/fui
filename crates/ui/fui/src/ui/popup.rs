//! Tooltips, popovers, context menus, dialogs and alert dialogs, drawn in overlays.
//!
//! The framework keeps the open state, by trigger widget or, for dialogs, by application key.

use std::fmt::Display;

use std::hash::Hash;

use std::ops::Range;

use std::time::Duration;

use fui_render::Rect;

use super::collapsible::REVEAL;

use super::menu::MENU_MIN_WIDTH;

use super::scroll::with_body_viewport;

use super::{Kind, Response, Ui};

use crate::context::{DialogFocus, DialogState};

use crate::id::Id;

use crate::input::{Key, KeySet, Shortcut};

use crate::layout::{FLOAT_GAP, Place, Side};

use crate::motion::MotionEffect;

use crate::platform::Instant;

use crate::style::{Align, Edges, Sizing, Style};

mod alert;
mod dialog;
mod drawer;
mod hover_card;
mod menus;
mod popover;
mod reveal;
mod sheet;
mod state;
mod tooltip;

pub use alert::AlertDialog;
pub use dialog::Dialog;
pub use drawer::Drawer;
pub use hover_card::HoverCard;
pub use menus::ContextMenu;
pub use menus::DropdownMenu;
pub use popover::Popover;
pub use reveal::Reveal;
pub use sheet::Sheet;
pub use tooltip::Tooltip;

fn dialog_id(key: impl Hash) -> Id {
    Id::ROOT.with(("dialog", key))
}
