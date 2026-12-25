//! 窗口生命周期与几何操作：父子关系、显示隐藏、位置与尺寸、最大化/全屏及标题栏按钮。

use super::*;

/// Makes a window about to be created stay over `parent`, as its owner on Windows. It minimizes
/// with `parent`, not on its own: a macOS child window minimized alone takes its parent's group
/// off the screen.
#[cfg_attr(not(windows), allow(unused_variables))]
pub(crate) fn parent_attributes(attributes: WindowAttributes, parent: &Window) -> WindowAttributes {
    let buttons = WindowButtons::all().difference(WindowButtons::MINIMIZE);
    let attributes = attributes.with_enabled_buttons(buttons);
    #[cfg(windows)]
    return windows::owned_by(attributes, parent);
    #[cfg(not(windows))]
    attributes
}

/// Minimizes `window` unless it minimizes only with its parent.
pub(crate) fn minimize(window: &Window) {
    if window.enabled_buttons().contains(WindowButtons::MINIMIZE) {
        window.set_minimized(true);
    }
}

/// Makes `window`, created hidden, stay over `parent` (X11, Wayland).
#[cfg_attr(
    not(all(unix, not(any(target_vendor = "apple", target_os = "android")))),
    allow(unused_variables)
)]
pub(crate) fn set_parent(window: &Window, parent: &Window) {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    linux::set_parent(window, parent);
}

/// Shows `window`, created or [hidden](hide_window), over `parent` if any. One opened without
/// taking the keyboard leaves it where it is.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
pub(crate) fn show_window(window: &Window, focused: bool, parent: Option<&Window>) {
    #[cfg(target_os = "macos")]
    {
        match focused {
            true => window.set_visible(true),
            false => apple::order_front(window),
        }
        // A child window shows as soon as it is added, so it is added once shown.
        if let Some(parent) = parent {
            apple::add_child(parent, window);
        }
    }
    #[cfg(not(target_os = "macos"))]
    window.set_visible(true);
}

/// Moves `window` to `position`; one not yet shown shows there.
#[cfg_attr(
    not(all(unix, not(any(target_vendor = "apple", target_os = "android")))),
    allow(unused_variables)
)]
pub(crate) fn move_window(window: &Window, position: winit::dpi::Position, shown: bool) {
    window.set_outer_position(position);
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    if !shown && !linux::is_wayland(window) {
        let at = position.to_physical::<i32>(window.scale_factor()).into();
        let _ = linux::hint_position(window, at);
    }
}

/// Gives `window`, which has no decorations, the system's sizing frame outside its content
/// (Windows). Ignored elsewhere.
#[cfg_attr(not(windows), allow(unused_variables))]
pub(crate) fn keep_sizing_frame(window: &Window) {
    #[cfg(windows)]
    windows::keep_sizing_frame(window);
}

/// Asks for `window`'s content to be `size`. Returns `true` where that applies at once with no
/// resize event to follow.
pub(crate) fn request_inner_size(window: &Window, size: LogicalSize<f32>) -> bool {
    #[cfg(windows)]
    return windows::request_inner_size(window, size);
    #[cfg(not(windows))]
    window.request_inner_size(size).is_some()
}

/// Whether `window` can hide once shown: not on Wayland, where a window shows until it closes,
/// nor on the web and mobile.
#[cfg_attr(
    not(all(unix, not(any(target_vendor = "apple", target_os = "android")))),
    allow(unused_variables)
)]
pub(crate) fn can_hide(window: &Window) -> bool {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    return !linux::is_wayland(window);
    #[cfg(not(all(unix, not(any(target_vendor = "apple", target_os = "android")))))]
    return !MOBILE && !cfg!(target_arch = "wasm32");
}

/// Hides `window` without closing it. A macOS child window leaves its parent first, which would
/// otherwise show it again with itself; [`show_window`] adds it back. Returns where to
/// [move](move_window) it before showing it again, where the window manager would place it anew
/// (X11).
pub(crate) fn hide_window(window: &Window) -> Option<winit::dpi::Position> {
    #[cfg(target_os = "macos")]
    apple::remove_from_parent(window);
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    let place = window.outer_position().ok().map(Into::into);
    #[cfg(not(all(unix, not(any(target_vendor = "apple", target_os = "android")))))]
    let place = None;
    window.set_visible(false);
    place
}

/// Shows the window menu of `window` at `(x, y)` in it, in logical pixels (Windows; winit shows
/// it nowhere else).
pub(crate) fn show_window_menu(window: &Window, (x, y): (f32, f32)) {
    window.show_window_menu(winit::dpi::LogicalPosition::new(x, y));
}

/// Marks `button`, in physical pixels of the window's content, as its maximize button, which
/// Windows 11 shows Snap Layouts on; `None` no longer. Ignored elsewhere.
#[cfg_attr(not(windows), allow(unused_variables))]
pub(crate) fn set_maximize_button(window: &Window, button: Option<Rect>) {
    #[cfg(windows)]
    windows::set_maximize_button(window, button);
}

/// Where the window buttons of an integrated title bar are (macOS); zero elsewhere.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
pub(crate) fn title_bar_insets(window: &Window) -> crate::window::TitleBarInsets {
    #[cfg(target_os = "macos")]
    return apple::title_bar_insets(window);
    #[cfg(not(target_os = "macos"))]
    crate::window::TitleBarInsets::default()
}

/// Does what a double click on the title bar does: on macOS what System Settings choose (zoom,
/// minimize or nothing), elsewhere maximize or restore.
pub(crate) fn title_bar_double_click(window: &Window) {
    #[cfg(target_os = "macos")]
    match apple::title_bar_double_click() {
        apple::DoubleClick::Zoom => {}
        apple::DoubleClick::Minimize => return minimize(window),
        apple::DoubleClick::Nothing => return,
    }
    window.set_maximized(!is_maximized(window));
}

/// Whether `window` is maximized, or on macOS zoomed.
pub(crate) fn is_maximized(window: &Window) -> bool {
    #[cfg(target_os = "macos")]
    return apple::is_zoomed(window);
    #[cfg(not(target_os = "macos"))]
    window.is_maximized()
}

/// Whether `window` is full screen, including while it enters or leaves full screen.
pub(crate) fn is_fullscreen(window: &Window) -> bool {
    #[cfg(target_os = "macos")]
    return apple::is_fullscreen(window) || window.fullscreen().is_some();
    #[cfg(not(target_os = "macos"))]
    window.fullscreen().is_some()
}
