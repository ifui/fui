//! Windows: identity, opening and closing, the title bar, focus, asking for attention, the
//!
//! 窗口类型与公开窗口操作：标识、打开关闭、标题栏、焦点、提醒、屏幕、原生句柄与应用徽章。

mod attention;
mod badge;
mod chrome;
mod lifecycle;
mod placement;

use std::fmt::Display;
use std::hash::Hash;

use fui_render::Rect;
use winit::raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};

use crate::app::Options;
use crate::id::Id;
use crate::platform;
use crate::style::Length;
use crate::ui::Ui;

/// Where the window buttons of an [integrated title bar](Options::integrated_title_bar) are, in
/// logical pixels; returned by [`Ui::title_bar_insets`].
///
/// Keep the controls of a bar at the top of the window [`left`](Self::left) and
/// [`right`](Self::right) clear of the buttons, and make the bar at least [`height`](Self::height)
/// tall so that its contents line up with them. All are zero with the system title bar and in
/// full screen.
///
/// # Examples
///
/// ```
/// use fui::TitleBarInsets;
///
/// let insets = TitleBarInsets::new(78.0, 0.0, 28.0);
/// assert_eq!((insets.left, insets.right, insets.height), (78.0, 0.0, 28.0));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[non_exhaustive]
pub struct TitleBarInsets {
    /// The width the window buttons take at the left, with their margins.
    pub left: f32,
    /// The width the window buttons take at the right, with their margins.
    pub right: f32,
    /// The height of the title bar.
    pub height: f32,
}

impl TitleBarInsets {
    /// Insets of `left`, `right` and `height`, as a host sets with
    /// [`Context::set_title_bar_insets`](crate::Context::set_title_bar_insets).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::TitleBarInsets;
    ///
    /// let insets = TitleBarInsets::new(72.0, 0.0, 28.0);
    /// assert_eq!(insets.height, 28.0);
    /// ```
    pub const fn new(left: f32, right: f32, height: f32) -> TitleBarInsets {
        TitleBarInsets {
            left,
            right,
            height,
        }
    }
}

/// A screen, in logical pixels as [`Ui::window_position`] counts them; returned by
/// [`Ui::monitors`] and [`Ui::window_monitor`].
///
/// Screens of different scales sit side by side in these coordinates, as they are arranged in
/// the system's settings, each as many logical pixels wide as its scale gives it.
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// // A panel at the top right of the screen the window is on, clear of the menu bar and Dock.
/// if let Some(monitor) = ui.window_monitor() {
///     let area = monitor.work_area;
///     ui.set_window_position(area.right() - 320.0 - 16.0, area.y + 16.0);
/// }
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Monitor {
    /// The whole screen.
    pub bounds: Rect,
    /// The part of it windows go in: without the menu bar, the Dock or the taskbar. The whole
    /// screen where the system does not tell, as on Wayland.
    pub work_area: Rect,
    /// Physical pixels per logical pixel: 2 on a Retina screen.
    pub scale: f32,
    /// Whether it is the main screen. None is on Wayland.
    pub primary: bool,
}

/// A window of the application.
///
/// The main window opened by [`run`](crate::run) is [`Window::MAIN`]. Other windows are opened by
/// name with [`Ui::open_window`], or with [`AppControl::open_window`](crate::AppControl::open_window)
/// when no window is being built.
///
/// All windows share one [`App`](crate::App): every window calls [`App::ui`](crate::App::ui) when
/// it draws a frame, and [`Ui::window`] tells which window is being built.
///
/// # Examples
///
/// ```
/// use fui::{App, Options, Ui, Window};
///
/// #[derive(Default)]
/// struct Notes {
///     autosave: bool,
/// }
///
/// impl App for Notes {
///     fn ui(&mut self, ui: &mut Ui<'_>) {
///         if ui.window() == Window::named("settings") {
///             ui.switch(&mut self.autosave, "Autosave");
///             return;
///         }
///         if ui.button("Settings…").clicked() {
///             ui.open_window(Window::named("settings"), Options::new("Settings").size(360, 240));
///         }
///     }
/// }
/// # fui::doctest::run(Notes::default());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Window(Id);

impl Window {
    /// The main window: the one opened by [`run`](crate::run).
    pub const MAIN: Window = Window(Id::ROOT);

    /// Returns the window named `key`. The same name is always the same window.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Window;
    ///
    /// assert_eq!(Window::named("settings"), Window::named("settings"));
    /// assert_ne!(Window::named("settings"), Window::MAIN);
    /// // Several windows of the same kind can be told apart by number.
    /// assert_ne!(Window::named(("document", 1)), Window::named(("document", 2)));
    /// ```
    pub fn named(key: impl Hash) -> Window {
        Window(Id::ROOT.with(("window", key)))
    }
}

/// How a window asks for attention with [`Ui::request_attention`].
///
/// # Examples
///
/// ```
/// use fui::Attention;
///
/// assert_ne!(Attention::Informational, Attention::Critical);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Attention {
    /// A passing signal: the Dock icon bounces once on macOS, and the taskbar button flashes on
    /// Windows. Linux marks the window as urgent.
    Informational,
    /// Until the user responds: the Dock icon bounces until the application is active on macOS,
    /// and the window and its taskbar button flash on Windows. Linux marks the window as urgent.
    Critical,
}

/// The native window being drawn, for platform APIs and libraries that take one: to parent a
/// system dialog, or to bring the window forward from code of the app's own. Unavailable without
/// a window.
///
/// # Examples
///
/// ```
/// use fui::raw_window_handle::{HasWindowHandle, RawWindowHandle};
///
/// # fui::doctest::show(move |ui| {
/// if let Ok(handle) = ui.window_handle() {
///     if let RawWindowHandle::Win32(win32) = handle.as_raw() {
///         let _hwnd = win32.hwnd;
///     }
/// }
/// # });
/// ```
impl HasWindowHandle for Ui<'_> {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.ctx.native.as_ref().ok_or(HandleError::Unavailable)?.window_handle()
    }
}

/// The display connection of the window being drawn, which a Wayland or X11 handle needs along
/// with it. Unavailable without a window.
impl HasDisplayHandle for Ui<'_> {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        self.ctx.native.as_ref().ok_or(HandleError::Unavailable)?.display_handle()
    }
}
