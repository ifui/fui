//! Pointer, wheel, key, text and input method input of one frame.
//!
//! 本模块按职责拆分为按键与按键集合、快捷键定义与匹配、逐帧输入状态三个子模块，
//! 原有公开类型与 crate 内项仍从 `crate::input` 重导出。

mod keys;
mod shortcut;
mod shortcut_ops;
mod state;

pub use keys::Key;
pub(crate) use keys::{KeySet, TOUCH_SLOP};
pub use shortcut::{KeyCode, Shortcut};
pub use state::Input;

/// The pointer shape. Where the system has no such shape, the arrow shows instead.
///
/// # Examples
///
/// ```
/// # use fui::CursorIcon;
/// # fui::doctest::show(move |ui| {
/// let divider = ui.canvas(6, 120).paint(|_| {});
/// if divider.hovered() || divider.pressed() {
///     ui.set_cursor(CursorIcon::ResizeHorizontal);
/// }
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum CursorIcon {
    /// Arrow.
    #[default]
    Default,
    /// Hand, for links and other clickable content.
    Pointer,
    /// I-beam, for text.
    Text,
    /// Vertical I-beam, for vertical text.
    VerticalText,
    /// Open hand.
    Grab,
    /// Closed hand.
    Grabbing,
    /// Horizontal resize.
    ResizeHorizontal,
    /// Vertical resize.
    ResizeVertical,
    /// Diagonal resize, top-left to bottom-right.
    ResizeNwse,
    /// Diagonal resize, top-right to bottom-left.
    ResizeNesw,
    /// Column divider resize.
    ResizeColumn,
    /// Row divider resize.
    ResizeRow,
    /// Four-way move.
    Move,
    /// Panning in any direction.
    AllScroll,
    /// Crosshair, for precise selection.
    Crosshair,
    /// Table cell selection.
    Cell,
    /// Arrow with a busy indicator.
    Progress,
    /// Busy indicator.
    Wait,
    /// Dragging will copy.
    Copy,
    /// Dragging will create a link or alias.
    Alias,
    /// A context menu is available.
    ContextMenu,
    /// Help or information is available.
    Help,
    /// Zoom in.
    ZoomIn,
    /// Zoom out.
    ZoomOut,
    /// Not allowed.
    NotAllowed,
}

/// Whether keys follow Apple's conventions: Command for shortcuts, Option for words. In a
/// browser that is the machine the page runs on.
fn apple() -> bool {
    crate::platform::apple_keys()
}

/// The modifier keys held with a key.
///
/// # Examples
///
/// ```
/// use fui::{Mods, Shortcut};
///
/// let shortcut = Shortcut::parse("ctrl-shift-t").unwrap();
/// assert_eq!(shortcut.mods, Mods { ctrl: true, shift: true, ..Mods::default() });
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
#[allow(clippy::struct_excessive_bools)]
pub struct Mods {
    /// Command, on macOS and iOS only.
    pub cmd: bool,
    /// Control.
    pub ctrl: bool,
    /// Alt (Option on macOS).
    pub alt: bool,
    /// Shift.
    pub shift: bool,
}

impl Mods {
    pub(crate) fn command(self) -> bool {
        if apple() { self.cmd } else { self.ctrl }
    }

    fn with_command(mut self) -> Mods {
        if apple() {
            self.cmd = true;
        } else {
            self.ctrl = true;
        }
        self
    }
}
/// A pinch zooming by `factor` about `center`: two fingers moving apart or together, or Command
/// (Control outside Apple platforms) with the wheel.
///
/// # Examples
///
/// ```
/// # use fui::Sizing;
/// # let mut zoom = 1.0f32;
/// # fui::doctest::show(move |ui| {
/// let map = ui.canvas(Sizing::FILL, 240).paint(|_| {});
/// if let Some(pinch) = ui.pinch_on(&map) {
///     zoom = (zoom * pinch.factor).clamp(0.25, 8.0);
/// }
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pinch {
    /// How much it zooms: above 1 in, below 1 out.
    pub factor: f32,
    /// The point that stays in place, in logical pixels: from the window's top left in
    /// [`Input::pinch`], from the widget's top left from [`Ui::pinch_on`](crate::Ui::pinch_on).
    pub center: (f32, f32),
}

#[cfg(test)]
mod tests;
