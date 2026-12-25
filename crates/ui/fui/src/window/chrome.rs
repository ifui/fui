//! 窗口外观与系统框架：最大化、装饰、点击穿透、拖动移动、系统菜单与焦点状态。

use super::*;

impl Ui<'_> {
    /// Returns whether the window is maximized, or on macOS zoomed, so that a title bar of the
    /// app's own shows its maximize button as a restore button. Always `false` on the web and
    /// mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let maximized = ui.window_maximized();
    /// if ui.button(if maximized { "Restore" } else { "Maximize" }).clicked() {
    ///     ui.set_window_maximized(!maximized);
    /// }
    /// # });
    /// ```
    pub fn window_maximized(&self) -> bool {
        self.ctx.window_maximized
    }

    /// Maximizes the window after the frame, or with `false` restores it, as the maximize button
    /// of the system's title bar does. On macOS the window zooms to fill the screen apart from
    /// the menu bar and the Dock; full screen is [`Self::set_fullscreen`]. To open a window
    /// maximized, use [`Options::maximized`]. Ignored on the web and mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Maximize").clicked() {
    ///     ui.set_window_maximized(true);
    /// }
    /// # });
    /// ```
    pub fn set_window_maximized(&mut self, maximized: bool) {
        self.ctx.maximize_window = Some(maximized);
    }

    /// Shows or hides the system's title bar and border after this frame.
    ///
    /// [`Options::decorations`] sets how the window opens. You can pass a setting every frame:
    /// FUI asks the system only when the setting changes, even if the system has since changed
    /// the decorations. A change asked for while the window is full screen takes effect when it
    /// leaves full screen. Ignored on the web and mobile and for transparent windows on Windows,
    /// which always have no decorations.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut system_bar = true;
    /// # fui::doctest::show(move |ui| {
    /// ui.checkbox(&mut system_bar, "System title bar");
    /// ui.set_decorations(system_bar);
    /// # });
    /// ```
    pub fn set_decorations(&mut self, decorations: bool) {
        self.ctx.window_decorations = Some(decorations);
    }

    /// Lets the pointer through the window to what is behind it, or stops doing so; see
    /// [`Options::click_through`]. A window the pointer goes through gets no clicks to turn this
    /// off with: do it from another window, a shortcut or a timer, through the state the windows
    /// share. Ignored on the web and mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Window;
    /// # let mut locked = false;
    /// # fui::doctest::show(move |ui| {
    /// if ui.window() == Window::named("overlay") {
    ///     ui.set_click_through(locked);
    /// } else {
    ///     ui.switch(&mut locked, "Lock the overlay");
    /// }
    /// # });
    /// ```
    pub fn set_click_through(&mut self, click_through: bool) {
        self.ctx.click_through = Some(click_through);
    }

    /// Moves the window with the pointer while it is held down, as dragging a title bar does. Call
    /// it while something of the app's own is pressed, such as a drawn handle or the body of a
    /// small floating window: the window moves once the pointer has gone further than a click
    /// moves, so a press let go before that is still a click, and a right click stays the app's.
    /// For a title bar, use [`Container::drag_window`](crate::Container::drag_window). Mobile and
    /// the web ignore it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let (_, body) = ui.column().w(48).h(48).children_with_response(|_| {});
    /// if body.pressed() {
    ///     ui.drag_window();
    /// }
    /// if body.clicked() {
    ///     // Open the main window.
    /// }
    /// if body.secondary_clicked() {
    ///     // Show a menu of the app's own.
    /// }
    /// # });
    /// ```
    pub fn drag_window(&mut self) {
        if !platform::MOBILE && cfg!(not(target_arch = "wasm32")) {
            self.ctx.move_window_with_press();
        }
    }

    /// Shows the window's system menu after the frame, with its top left corner at (`x`, `y`) in
    /// the window, in logical pixels: restore, move, size, minimize, maximize and close, as the
    /// title bar's menu on Windows. A right click on the empty space of a
    /// [title bar](crate::Container::drag_window) and Alt + Space show it already; call it for an
    /// app icon in a title bar of the app's own. Ignored elsewhere than on Windows.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # fui::doctest::show(move |ui| {
    /// let icon = ui.button("Window menu").icon(IconName::Menu).icon_only().ghost();
    /// let icon = icon.tooltip("Window menu").response();
    /// if icon.clicked() {
    ///     let at = icon.rect();
    ///     ui.show_window_menu(at.x, at.bottom());
    /// }
    /// # });
    /// ```
    pub fn show_window_menu(&mut self, x: impl Length, y: impl Length) {
        self.ctx.window_menu = Some((x.px(), y.px()));
    }

    /// Returns whether this window has the keyboard, that is, whether it is the active window. A
    /// title bar of the app's own can dim when it is not, as the system's does.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let focused = ui.window_focused();
    /// ui.text("Notes").when(!focused, |title| title.muted());
    /// # });
    /// ```
    pub fn window_focused(&self) -> bool {
        self.ctx.window_focused
    }
}
