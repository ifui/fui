//! Actions and keymaps: commands triggered by shortcuts, buttons and menu items.

//!
//! 动作与键位映射的公开入口：`Action` trait、`actions!` 宏、`ActionKey` 标识，以及键位映射与 `Ui` 触发接口的子模块装配。

use std::any::TypeId;

mod keymap;
mod ui;

pub use keymap::{Keymap, KeymapProblem};

/// A command, triggered by key bindings, buttons and menu items.
///
/// Usually declared with [`actions!`](crate::actions).
///
/// # Examples
///
/// ```
/// use fui::Action;
///
/// fui::actions! {
///     /// The editor's commands.
///     pub enum Command {
///         Save = "save",
///         Find = "find",
///     }
/// }
///
/// assert_eq!(Command::Save.name(), "save");
/// assert_eq!(Command::all(), &[Command::Save, Command::Find]);
/// ```
pub trait Action: Copy + Eq + 'static {
    /// Returns the name used in keymap text, unique within the type, without spaces, `=` or `,`.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Action;
    ///
    /// fui::actions! {
    ///     enum Command {
    ///         SaveAs = "save-as",
    ///     }
    /// }
    ///
    /// assert_eq!(Command::SaveAs.name(), "save-as");
    /// ```
    fn name(self) -> &'static str;

    /// Returns all actions in declaration order.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Action;
    ///
    /// fui::actions! {
    ///     enum Command {
    ///         Save = "save",
    ///         Find = "find",
    ///     }
    /// }
    ///
    /// # fui::doctest::show(move |ui| {
    /// for &command in Command::all() {
    ///     if ui.menu_item(command.name()).clicked() {
    ///         ui.trigger(command);
    ///     }
    /// }
    /// # });
    /// ```
    fn all() -> &'static [Self];
}

/// Declares an enum of [actions](Action) with their keymap names.
///
/// It derives `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and `Hash`.
///
/// # Examples
///
/// ```
/// fui::actions! {
///     /// Commands of the file browser.
///     pub enum Command {
///         /// Scans the folder again.
///         Rescan = "rescan",
///         /// Goes to the parent folder.
///         Up = "up",
///     }
/// }
///
/// # use fui::Action;
/// assert_eq!(Command::Up.name(), "up");
/// ```
#[macro_export]
macro_rules! actions {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $($(#[$variant_meta:meta])* $variant:ident = $text:literal),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        $vis enum $name {
            $($(#[$variant_meta])* $variant),*
        }

        impl $crate::Action for $name {
            fn name(self) -> &'static str {
                match self {
                    $($name::$variant => $text),*
                }
            }

            fn all() -> &'static [Self] {
                &[$($name::$variant),*]
            }
        }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ActionKey {
    ty: TypeId,
    name: &'static str,
}

impl ActionKey {
    pub(crate) fn of<A: Action>(action: A) -> ActionKey {
        ActionKey {
            ty: TypeId::of::<A>(),
            name: action.name(),
        }
    }
}
