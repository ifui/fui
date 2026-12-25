//! AppControl：从 `App::update` 请求开窗、关窗、显隐、聚焦、最小化与退出。

use super::{Options, Waker};
use crate::window::Window;

/// Opens and closes windows and quits from [`App::update`], where no window is being built.
///
/// # Examples
///
/// ```
/// use fui::{Options, Window};
///
/// # fui::doctest::update(|app| {
/// let reminder = Window::named("reminder");
/// if !app.windows().contains(&reminder) {
///     app.open_window(reminder, Options::new("Reminder").size(240, 120));
/// }
/// # });
/// ```
pub struct AppControl<'a> {
    windows: &'a [Window],
    /// The open windows that are hidden.
    hidden: &'a [Window],
    /// Asked of the system only when the app asks.
    minimized: &'a (dyn Fn(Window) -> bool + Sync),
    waker: &'a Waker,
    reopened: bool,
    requests: &'a mut Requests,
}

// It crosses threads, as in a scope an update spawns.
const _: fn() = || {
    fn shared<T: Send + Sync>() {}
    shared::<AppControl<'_>>();
};

/// What [`App::update`] or a frame asked for, carried out after it returns.
#[derive(Default)]
pub(crate) struct Requests {
    pub(crate) open: Vec<(Window, Options)>,
    pub(crate) close: Vec<Window>,
    /// Windows to close if the app agrees.
    pub(crate) request_close: Vec<Window>,
    /// Windows to bring forward, each with the token that lets a compositor allow it.
    pub(crate) focus: Vec<(Window, Option<String>)>,
    pub(crate) minimize: Vec<Window>,
    /// Windows to hide or, with `true`, show.
    pub(crate) show: Vec<(Window, bool)>,
    pub(crate) quit: bool,
}

impl<'a> AppControl<'a> {
    pub(crate) fn new(
        windows: &'a [Window],
        hidden: &'a [Window],
        minimized: &'a (dyn Fn(Window) -> bool + Sync),
        waker: &'a Waker,
        reopened: bool,
        requests: &'a mut Requests,
    ) -> AppControl<'a> {
        AppControl {
            windows,
            hidden,
            minimized,
            waker,
            reopened,
            requests,
        }
    }

    /// Returns the open windows.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Window;
    /// # fui::doctest::update(|app| {
    /// // Quit once the main window closes, even with other windows open.
    /// if !app.windows().contains(&Window::MAIN) {
    ///     app.quit();
    /// }
    /// # });
    /// ```
    pub fn windows(&self) -> &[Window] {
        self.windows
    }

    /// Returns whether `window` is open and shown: not hidden with [`Self::hide_window`], nor
    /// over a window that is. A minimized window counts as shown.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Window;
    /// # fui::doctest::update(|app| {
    /// // The tray icon was clicked.
    /// match app.is_window_visible(Window::MAIN) {
    ///     true => app.hide_window(Window::MAIN),
    ///     false => app.focus_window(Window::MAIN),
    /// }
    /// # });
    /// ```
    pub fn is_window_visible(&self, window: Window) -> bool {
        self.windows.contains(&window) && !self.hidden.contains(&window)
    }

    /// Whether `window` is minimized, as by its minimize button or [`minimize_window`]. Where the
    /// system does not say, as on Wayland, it is false.
    ///
    /// Ask here: on Windows, [`ui`](App::ui) does not run for a minimized window.
    ///
    /// [`minimize_window`]: AppControl::minimize_window
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{App, AppControl, Ui, Window};
    ///
    /// /// A hotkey that puts the window away and brings it back. The thread that hears it sets
    /// /// the flag and calls `Waker::wake`, which runs `update`.
    /// struct Notes {
    ///     hotkey_pressed: bool,
    /// }
    ///
    /// impl App for Notes {
    ///     fn ui(&mut self, ui: &mut Ui<'_>) {
    ///         ui.text("Notes");
    ///     }
    ///
    ///     fn update(&mut self, app: &mut AppControl<'_>) {
    ///         if std::mem::take(&mut self.hotkey_pressed) {
    ///             if app.is_window_minimized(Window::MAIN) {
    ///                 app.focus_window(Window::MAIN);
    ///             } else {
    ///                 app.minimize_window(Window::MAIN);
    ///             }
    ///         }
    ///         if app.windows().is_empty() {
    ///             app.quit();
    ///         }
    ///     }
    /// }
    /// ```
    pub fn is_window_minimized(&self, window: Window) -> bool {
        (self.minimized)(window)
    }

    /// Returns whether the user opened the app again while it runs, by clicking its Dock icon on
    /// macOS; an app without a window usually opens one then. Always false elsewhere.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Options, Window};
    /// # fui::doctest::update(|app| {
    /// if app.reopened() && app.windows().is_empty() {
    ///     app.open_window(Window::MAIN, Options::new("Notes"));
    /// }
    /// # });
    /// ```
    pub fn reopened(&self) -> bool {
        self.reopened
    }

    /// Opens `window` after `update` returns, or raises it if open, showing it if hidden, as
    /// [`Ui::open_window`] does.
    /// The main window can open again as [`Window::MAIN`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Options, Window};
    /// # fui::doctest::update(|app| {
    /// app.open_window(Window::named("history"), Options::new("History").size(360, 480));
    /// # });
    /// ```
    pub fn open_window(&mut self, window: Window, options: Options) {
        self.requests.open.push((window, options));
    }

    /// Closes `window` after `update` returns, without asking [`App::close_requested`]. A
    /// window that is not open is ignored.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Window;
    /// # fui::doctest::update(|app| {
    /// app.close_window(Window::named("toast"));
    /// # });
    /// ```
    pub fn close_window(&mut self, window: Window) {
        self.requests.close.push(window);
    }

    /// Closes `window` after `update` returns if the app agrees, as
    /// [`Ui::request_close`](crate::Ui::request_close) does for the current window. A window that
    /// is not open is ignored.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Window;
    /// # fui::doctest::update(|app| {
    /// // Picked "Close window" in the tray menu.
    /// app.request_close(Window::MAIN);
    /// # });
    /// ```
    pub fn request_close(&mut self, window: Window) {
        self.requests.request_close.push(window);
    }

    /// Hides `window` after `update` returns without closing it, as
    /// [`Ui::hide_window`](crate::Ui::hide_window) does for the current window. A window that is
    /// not open is ignored, as are Wayland once the window has shown, the web and mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Window;
    /// # fui::doctest::update(|app| {
    /// app.hide_window(Window::named("palette"));
    /// # });
    /// ```
    pub fn hide_window(&mut self, window: Window) {
        self.requests.show.push((window, false));
    }

    /// Shows `window` after `update` returns, hidden with [`Self::hide_window`] or opened with
    /// [`Options::visible`] off, with the windows over it that hid with it. It takes the keyboard
    /// as when it opened, as set with [`Options::focused`]; [`Self::focus_window`] shows it and
    /// gives it the keyboard. A window over a hidden window shows once that one does, and a
    /// window that is not open is ignored, as are the web and mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Window;
    /// # fui::doctest::update(|app| {
    /// // On macOS, the user clicked the Dock icon.
    /// if app.reopened() {
    ///     app.show_window(Window::MAIN);
    /// }
    /// # });
    /// ```
    pub fn show_window(&mut self, window: Window) {
        self.requests.show.push((window, true));
    }

    /// Brings `window` to the front with the keyboard after `update` returns, showing it if hidden
    /// and restoring it if minimized, as [`Ui::focus_window`](crate::Ui::focus_window) does for the current window. A
    /// window that is not open is ignored. On Wayland it asks for attention instead, unless
    /// [`Self::focus_window_with_token`] gives the compositor the user's own action to go by, and
    /// on the web and mobile it is ignored.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Window;
    /// # fui::doctest::update(|app| {
    /// let settings = Window::named("settings");
    /// if app.windows().contains(&settings) {
    ///     app.focus_window(settings);
    /// }
    /// # });
    /// ```
    pub fn focus_window(&mut self, window: Window) {
        self.requests.focus.push((window, None));
    }

    /// As [`Self::focus_window`], with the activation `token` that the desktop gave the user's
    /// action, such as the launch of the program that was handed over to this one. A Wayland
    /// compositor takes it for that action and raises the window, where without it the window
    /// only asks for attention. `None` is as `focus_window`, and so is a token the compositor
    /// does not accept, as one that was used already or is old. The token is ignored elsewhere.
    ///
    /// `fui_desktop::Activation::activation_token` is the one of a launch that was turned away
    /// by the running instance.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Window;
    /// # fui::doctest::update(|app| {
    /// // A second launch started by the user, with the token its desktop gave it.
    /// let token = std::env::var("XDG_ACTIVATION_TOKEN").ok();
    /// app.focus_window_with_token(Window::MAIN, token.as_deref());
    /// # });
    /// ```
    pub fn focus_window_with_token(&mut self, window: Window, token: Option<&str>) {
        self.requests.focus.push((window, token.map(str::to_owned)));
    }

    /// Minimizes `window`; [`focus_window`](AppControl::focus_window) brings it back. A hidden
    /// window, or one not yet on screen, is left as it is, and a window that stays over another
    /// minimizes only with it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{App, AppControl, Ui, Window};
    /// # struct Notes;
    /// # impl App for Notes {
    /// #     fn ui(&mut self, _: &mut Ui<'_>) {}
    /// fn update(&mut self, app: &mut AppControl<'_>) {
    ///     app.minimize_window(Window::MAIN);
    /// }
    /// # }
    /// ```
    pub fn minimize_window(&mut self, window: Window) {
        self.requests.minimize.push(window);
    }

    /// Closes all windows and returns from [`run`] or [`run_in_background`] after `update`
    /// returns.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::update(|app| {
    /// app.quit();
    /// # });
    /// ```
    pub fn quit(&mut self) {
        self.requests.quit = true;
    }

    /// Returns a waker that runs `update` and then draws the open windows, from any thread.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::update(|app| {
    /// let waker = app.waker();
    /// std::thread::spawn(move || {
    ///     // Wake the app when the server reports a change.
    ///     waker.wake();
    /// });
    /// # });
    /// ```
    pub fn waker(&self) -> Waker {
        self.waker.clone()
    }
}

impl std::fmt::Debug for AppControl<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppControl")
            .field("windows", &self.windows)
            .finish_non_exhaustive()
    }
}
