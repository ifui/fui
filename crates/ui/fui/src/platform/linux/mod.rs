//! Clipboard text and images on Linux and other Unix desktops via the X11 `CLIPBOARD` selection
//! (through `XWayland` on Wayland). File dialogs are in [`file_dialog`], and the desktop's settings
//!
//! 平台入口与模块装配：保留 Wayland/X11 判断、IME 转发和 Wayland 激活入口；X11 连接辅助在 `x11`，剪贴板所有者与传输协议在 `clipboard`。

mod clipboard;
mod dbus;
mod file_dialog;
pub(crate) mod portal;
mod wayland;
mod x11;
mod xim;
pub(crate) mod xsettings;

pub(crate) use clipboard::{image, set_image, set_text, text};
pub(crate) use file_dialog::show as show_file_dialog;
pub(crate) use wayland::Exported;
#[cfg(test)]
pub(crate) use x11::WorkAreas;
pub(crate) use x11::{composited, hint_position, set_parent, watch_screens, work_areas};

use crate::platform::TextEvent;

/// Whether `window` is a Wayland window rather than an X11 one.
pub(crate) fn is_wayland(window: &winit::window::Window) -> bool {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let handle = window.window_handle().map(|handle| handle.as_raw());
    matches!(handle, Ok(RawWindowHandle::Wayland(_)))
}

/// Enables or disables the input method for an X11 window's focused text field. Returns whether
/// FUI handles its input; false leaves it to winit.
pub(crate) fn ime_sync(
    window: &winit::window::Window,
    enabled: bool,
    area: Option<fui_render::Rect>,
    switched: bool,
) -> bool {
    if is_wayland(window) {
        return false;
    }
    xim::sync(window, enabled, area, switched)
}

/// Tells the input method that an X11 window gained or lost the keyboard focus.
pub(crate) fn ime_focus(window: &winit::window::Window, focused: bool) {
    if !is_wayland(window) {
        xim::focus(window, focused);
    }
}

/// Forwards a key event of an X11 window to the input method; returns whether it consumed it.
pub(crate) fn ime_key(window: &winit::window::Window, pressed: bool) -> bool {
    !is_wayland(window) && xim::key(window, pressed)
}

/// Removes the input context of a closed window.
pub(crate) fn ime_close(window: &winit::window::Window) {
    if !is_wayland(window) {
        xim::close(window);
    }
}

/// How often to check the input method while a text field wants it on some window.
pub(crate) fn ime_polling() -> Option<std::time::Duration> {
    xim::active().then_some(xim::POLL)
}

/// Handles the input method's pending messages and returns whether any text changed.
pub(crate) fn ime_poll() -> bool {
    xim::poll()
}

/// Takes the text the input method produced for `window`.
pub(crate) fn ime_take_text(window: Option<&winit::window::Window>) -> Vec<TextEvent> {
    xim::take_text(window)
}

/// Asks the compositor to raise the Wayland `window` on the strength of `token`, which the desktop
/// gave the user's own action. Whether it asked: the compositor decides if it honors the token.
pub(crate) fn activate(window: &winit::window::Window, token: &str) -> bool {
    wayland::activate(window, token).is_some()
}
