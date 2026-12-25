//! 窗口生命周期与查询：当前窗口、打开/关闭请求、隐藏、是否打开以及标题栏内边距。

use super::*;

impl Ui<'_> {
    /// Returns the window being built.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Window;
    /// # fui::doctest::show(move |ui| {
    /// if ui.window() == Window::MAIN {
    ///     ui.title("Main window");
    /// } else {
    ///     ui.title("Settings");
    /// }
    /// # });
    /// ```
    pub fn window(&self) -> Window {
        self.ctx.window
    }

    /// Opens `window` after this frame, or raises it if open, showing it if
    /// [hidden](Self::hide_window).
    ///
    /// The settings of the window itself in `options` apply to the new window, such as its title,
    /// size, position and decorations. All windows share the theme, appearance, fonts, keymap and
    /// locale, and these settings in `options` are ignored. iOS and Android have a single window,
    /// and the request is ignored there.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Options, Window};
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("About").clicked() {
    ///     let options = Options::new("About").size(320, 200).resizable(false);
    ///     ui.open_window(Window::named("about"), options);
    /// }
    /// # });
    /// ```
    pub fn open_window(&mut self, window: Window, options: Options) {
        self.ctx.open_windows.push((window, options));
    }

    /// Closes this window after the frame without asking
    /// [`App::close_requested`](crate::App::close_requested). After the last one, the app quits
    /// unless [`App::update`](crate::App::update) keeps it running. The close button of a title
    /// bar of the app's own asks with [`Self::request_close`] instead.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Done").clicked() {
    ///     ui.close_window();
    /// }
    /// # });
    /// ```
    pub fn close_window(&mut self) {
        self.ctx.close_window = true;
    }

    /// Closes this window after the frame as the close button of the system's title bar does:
    /// [`App::close_requested`](crate::App::close_requested) is asked first, for the windows
    /// [over it](crate::Options::parent) and then this one, and either all close or none does.
    /// Use it for the close button of a title bar of the app's own.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Close").ghost().clicked() {
    ///     ui.request_close();
    /// }
    /// # });
    /// ```
    pub fn request_close(&mut self) {
        self.ctx.request_close = true;
    }

    /// Hides this window after the frame without closing it: it keeps its state, such as scroll
    /// positions and text being edited, and the windows [over it](crate::Options::parent) hide
    /// with it. It stays open, so the app keeps running, as one in the tray or menu bar does.
    /// [`AppControl::show_window`](crate::AppControl::show_window),
    /// [`AppControl::focus_window`](crate::AppControl::focus_window) and opening it again show it.
    /// Ignored on Wayland, which cannot hide a window once shown, on the web and on mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Hide to tray").clicked() {
    ///     ui.hide_window();
    /// }
    /// # });
    /// ```
    pub fn hide_window(&mut self) {
        self.ctx.hide_window = true;
    }

    /// Returns whether the window `window` is open.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Button, Options, Window};
    /// # fui::doctest::show(move |ui| {
    /// let settings = Window::named("settings");
    /// let open = ui.is_window_open(settings);
    /// if ui.button("Settings…").disabled(open).clicked() {
    ///     ui.open_window(settings, Options::new("Settings"));
    /// }
    /// # });
    /// ```
    pub fn is_window_open(&self, window: Window) -> bool {
        self.ctx.windows.contains(&window)
    }

    /// Where the window buttons of an [integrated title bar](Options::integrated_title_bar) are.
    /// All are zero with the system title bar and in full screen.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let bar = ui.title_bar_insets();
    /// ui.row().min_h(bar.height).pl(bar.left).pr(bar.right).drag_window().children(|ui| {
    ///     ui.text("Notes");
    /// });
    /// # });
    /// ```
    pub fn title_bar_insets(&self) -> TitleBarInsets {
        self.ctx.title_bar_insets
    }
}
