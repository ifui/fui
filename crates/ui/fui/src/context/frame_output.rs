//! 每帧提交给窗口层的结果：绘制状态、重绘、IME、剪贴板、标题与窗口属性请求。

use super::*;

/// The result of a frame, which the window layer applies.
///
/// # Examples
///
/// ```
/// use fui::{Context, Offscreen, Theme};
///
/// # fn main() -> Result<(), fui::Error> {
/// let mut target = Offscreen::new(200.0, 100.0, 1.0)?;
/// let mut ctx = Context::new(Theme::light());
/// # struct Hello;
/// # impl fui::App for Hello {
/// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
/// #         ui.text("Hello");
/// #     }
/// # }
/// # let mut app = Hello;
/// let output = ctx.frame(&mut target, &mut app);
/// assert!(output.drawn);
/// assert!(!output.quit);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FrameOutput {
    /// Drawn and presented. If false, all buffers were busy: redraw at the next refresh.
    pub drawn: bool,
    /// Draw the next frame right away.
    pub repaint: bool,
    /// A widget that takes text has focus: enable the input method and, on mobile, the keyboard.
    pub ime: bool,
    /// Input method candidate window area, in logical pixels.
    pub ime_area: Option<Rect>,
    /// Damaged area in square logical pixels, excluding buffer rotation redraws.
    pub damaged: f32,
    /// Time of a timed redraw.
    pub wake: Option<Instant>,
    /// Pointer shape.
    pub cursor: CursorIcon,
    /// Copied or cut text for the system clipboard.
    pub clipboard: Option<String>,
    /// A copied image for the system clipboard, instead of text.
    pub clipboard_image: Option<crate::ClipboardImage>,
    /// New window title, sent only when it changes.
    pub title: Option<String>,
    /// Requested full screen state.
    pub fullscreen: Option<bool>,
    /// Requested always-on-top state.
    pub always_on_top: Option<bool>,
    /// Requested system title bar and border. Apply only when the value changes.
    pub decorations: Option<bool>,
    /// Whether the pointer goes through the window. It repeats while the app keeps asking:
    /// apply it when it changes.
    pub click_through: Option<bool>,
    /// Move the window so that its top left corner is here on the screen, in logical pixels.
    pub window_position: Option<(f32, f32)>,
    /// Resize the window to this content size, in logical pixels.
    pub window_size: Option<(f32, f32)>,
    /// Minimize the window.
    pub minimize_window: bool,
    /// Maximize the window, or with `false` restore it.
    pub window_maximized: Option<bool>,
    /// Bring the window to the front.
    pub focus_window: bool,
    /// Ask for attention, or with `Some(None)` stop. It repeats while the app keeps asking: apply
    /// it when it changes, and count a request as ended once the window is focused.
    pub attention: Option<Option<Attention>>,
    /// New application badge, sent only when it changes; `Some(None)` removes it.
    pub badge: Option<Option<String>>,
    /// Show the window menu here, in logical pixels in the window (Windows): restore, move, size,
    /// minimize, maximize and close.
    pub window_menu: Option<(f32, f32)>,
    /// Move the window with the pointer, which is held down, until it is released.
    pub drag_window: bool,
    /// Hand the pointer, which is held down, to the system to drag this out of the window to
    /// another program, until it is released. Report how it ended in
    /// [`Input::drag_ended`](crate::Input::drag_ended).
    pub drag_out: Option<crate::DragOut>,
    /// Do what a double click on the title bar does: zoom, minimize or nothing on macOS, as set in
    /// System Settings, and maximize or restore elsewhere.
    pub title_bar_double_click: bool,
    /// Quit the application.
    pub quit: bool,
    /// File dialog to open. Return the chosen paths with the same id in
    /// [`Input::file_dialog`](crate::Input::file_dialog), none if cancelled, or the id in
    /// [`Input::file_dialog_unavailable`](crate::Input::file_dialog_unavailable) if it cannot be
    /// shown.
    pub file_dialog: Option<(Id, FileDialog)>,
    /// Windows to open. Bring already open ones to the front.
    pub open_windows: Vec<(Window, Options)>,
    /// Close this window.
    pub close_window: bool,
    /// Close this window if the app agrees, as its title bar's close button does: ask
    /// [`App::close_requested`](crate::App::close_requested) first.
    pub request_close: bool,
    /// Hide this window without closing it.
    pub hide_window: bool,
}
