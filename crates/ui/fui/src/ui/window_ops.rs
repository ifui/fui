//! 窗口控制、拖放文件、尺寸、重绘与字体系统。

use super::*;

impl<'a> Ui<'a> {
    /// Sets the pointer shape. Call it every frame that needs it.
    ///
    /// A shape that follows the pointer inside a widget needs a frame on every move, which a
    /// [`canvas`](Self::canvas) or [`custom_area`](Self::custom_area) asks for with
    /// [`track_pointer`](Canvas::track_pointer).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::CursorIcon;
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Open").hovered() {
    ///     ui.set_cursor(CursorIcon::Pointer);
    /// }
    /// # });
    /// ```
    pub fn set_cursor(&mut self, cursor: CursorIcon) {
        self.ctx.cursor = cursor;
    }

    /// Returns a handle for requesting redraws from other threads with [`Waker::wake`].
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Load").clicked() {
    ///     let waker = ui.waker();
    ///     std::thread::spawn(move || {
    ///         // Request a redraw once the background work is done.
    ///         waker.wake();
    ///     });
    /// }
    /// # });
    /// ```
    pub fn waker(&self) -> Waker {
        self.ctx.waker.clone()
    }

    /// Closes all windows and returns from [`run`](crate::run) or
    /// [`run_in_background`](crate::run_in_background).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Quit").clicked() {
    ///     ui.quit();
    /// }
    /// # });
    /// ```
    pub fn quit(&mut self) {
        self.ctx.quit = true;
    }

    /// Enters or leaves full screen.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut fullscreen = false;
    /// # fui::doctest::show(move |ui| {
    /// if ui.checkbox(&mut fullscreen, "Full screen").changed() {
    ///     ui.set_fullscreen(fullscreen);
    /// }
    /// # });
    /// ```
    pub fn set_fullscreen(&mut self, fullscreen: bool) {
        self.ctx.fullscreen = Some(fullscreen);
    }

    /// Keeps the window above other windows, or stops doing so. Ignored on Wayland, the web and
    /// mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut pinned = false;
    /// # fui::doctest::show(move |ui| {
    /// if ui.checkbox(&mut pinned, "Keep on top").changed() {
    ///     ui.set_always_on_top(pinned);
    /// }
    /// # });
    /// ```
    pub fn set_always_on_top(&mut self, always_on_top: bool) {
        self.ctx.always_on_top = Some(always_on_top);
    }

    /// Returns the files dropped onto the window this frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut paths = Vec::new();
    /// # fui::doctest::show(move |ui| {
    /// paths.extend_from_slice(ui.dropped_files());
    /// for path in &paths {
    ///     ui.text(path.display());
    /// }
    /// # });
    /// ```
    pub fn dropped_files(&self) -> &[std::path::PathBuf] {
        &self.ctx.input.dropped
    }

    /// Returns whether files are being dragged over the window, for a drop hint.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.files_hovering() {
    ///     ui.text("Release to add the files").muted();
    /// }
    /// # });
    /// ```
    pub fn files_hovering(&self) -> bool {
        self.ctx.input.file_hover
    }

    /// Returns the text dropped onto the window from another program this frame, such as a
    /// selection or a link. On Windows and macOS only: elsewhere it is `None`.
    ///
    /// Where it was dropped is where the pointer is: a widget with
    /// [`hovered`](Response::hovered) is the one it landed on. A [`text_input`](Self::text_input)
    /// takes dropped text at the place it was dropped, and the text is still returned here.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut note = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let zone = ui.button("Drop a link here").outline().response();
    /// if zone.hovered()
    ///     && let Some(text) = ui.dropped_text()
    /// {
    ///     note = text.trim().to_owned();
    /// }
    /// # });
    /// ```
    pub fn dropped_text(&self) -> Option<&str> {
        self.ctx.input.dropped_text.as_deref()
    }

    /// Returns whether text is being dragged over the window from another program, for a drop
    /// hint. On Windows and macOS only: elsewhere it is false.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.text_hovering() {
    ///     ui.text("Release to insert the text").muted();
    /// }
    /// # });
    /// ```
    pub fn text_hovering(&self) -> bool {
        self.ctx.input.text_hover
    }

    /// Sets the window title. Setting the same title again, as every frame may, costs nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// # let name = "Untitled";
    /// # fui::doctest::show(move |ui| {
    /// ui.set_title(format_args!("{name} — Notes"));
    /// # });
    /// ```
    pub fn set_title(&mut self, title: impl Display) {
        self.ctx.title.set(title);
    }

    /// Returns the window content size in logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let (width, _) = ui.window_size();
    /// ui.text(if width < 480.0 { "Narrow window" } else { "Wide window" });
    /// # });
    /// ```
    pub fn window_size(&self) -> (f32, f32) {
        self.renderer.logical_size()
    }

    /// Returns the combined [container scale](Container::scale) active for the current subtree.
    ///
    /// Gives window logical pixels per local logical pixel, excluding display scale and window
    /// zoom, and resets to `1.0` inside overlays and popups. For custom widgets and canvases,
    /// subtract a [`Response::rect`] origin from [`Ui::pointer`] and divide by this factor to get
    /// local coordinates.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().scale(2.0).children(|ui| {
    ///     let area = ui.canvas(100, 20).paint(|_| {});
    ///     if let Some((x, _)) = ui.pointer() {
    ///         let local_x = (x - area.rect().x) / ui.subtree_scale();
    ///         # let _ = local_x;
    ///     }
    /// });
    /// # });
    /// ```
    pub fn subtree_scale(&self) -> f32 {
        self.subtree_scale
    }

    /// Returns the display's scale: physical pixels per logical pixel, as [`Frame::scale`] gives
    /// while drawing. During layout it tells the size in pixels to prepare an image at, such as
    /// a diagram rendered in the background. It changes when the window moves to another
    /// display, which brings a new frame.
    ///
    /// [`Frame::scale`]: crate::Frame::scale
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let (w, h) = (240.0, 160.0);
    /// let scale = ui.scale_factor();
    /// let pixels = ((w * scale).round() as u32, (h * scale).round() as u32);
    /// # let _ = pixels;
    /// # });
    /// ```
    pub fn scale_factor(&self) -> f32 {
        self.renderer.scale()
    }

    /// Returns the fonts the window draws with, to measure text, place carets and read font
    /// metrics during layout: the results equal those of the [`Frame`](crate::Frame) that draws,
    /// so text laid out here can be drawn by [`Ui::custom_area`] or a canvas. The fonts are shared
    /// with FUI, and [`FontSystem::revision`] changes when they do, so measurements can be kept
    /// until then.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Font, TextDirection};
    /// # fui::doctest::show(move |ui| {
    /// let font = Font::ui(14.0);
    /// let fonts = ui.font_system();
    /// let width = fonts.measure(font, "Hello");
    /// let index = fonts.index_at(font, "Hello", TextDirection::Ltr, width / 2.0);
    /// assert!(width > 0.0 && index <= "Hello".len());
    /// # });
    /// ```
    pub fn font_system(&self) -> &FontSystem {
        self.renderer.font_system()
    }

    /// Returns the time since the first frame of the interface, as of this frame. A clock for
    /// animations that also works in the browser, where `std::time::Instant` does not.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let seconds = ui.elapsed().as_secs_f32();
    /// ui.text(format_args!("Running for {seconds:.1} s"));
    /// ui.request_repaint();
    /// # });
    /// ```
    pub fn elapsed(&self) -> std::time::Duration {
        self.ctx.now().saturating_duration_since(self.ctx.epoch)
    }

    /// Keeps redrawing at the display's refresh rate after this frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # let start = std::time::Instant::now();
    /// # fui::doctest::show(move |ui| {
    /// let seconds = start.elapsed().as_secs_f32();
    /// ui.text(format_args!("Running for {seconds:.1} s"));
    /// ui.request_repaint();
    /// # });
    /// ```
    pub fn request_repaint(&mut self) {
        self.ctx.repaint = true;
    }

    /// Draws a frame once `delay` has passed, and none before it unless something else changes:
    /// for a clock, a countdown, or a time such as "5 min ago". The earliest of a frame's
    /// requests wins.
    ///
    /// The delay counts from this frame, and a later frame that asks again counts from itself: code
    /// in `ui` that asks every frame draws one frame each `delay` while nothing else changes.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::time::Duration;
    /// # let start = std::time::Instant::now();
    /// # fui::doctest::show(move |ui| {
    /// let seconds = start.elapsed().as_secs();
    /// ui.text(format_args!("Running for {seconds} s"));
    /// ui.request_repaint_after(Duration::from_secs(1));
    /// # });
    /// ```
    pub fn request_repaint_after(&mut self, delay: Duration) {
        if let Some(at) = self.ctx.now().checked_add(delay) {
            self.ctx.wake_at(at);
        }
    }

    /// Identifies the widgets in `f` by `key`.
    ///
    /// Keeps focus, caret and scroll with list items. Keys are unique per parent (debug-checked).
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut items = vec![(1_u32, String::from("Groceries")), (2, String::from("Parcel"))];
    /// # fui::doctest::show(move |ui| {
    /// for (id, text) in &mut items {
    ///     ui.key(*id, |ui| {
    ///         ui.text_input(text).placeholder("To do");
    ///     });
    /// }
    /// # });
    /// ```
    pub fn key<R>(&mut self, key: impl Hash, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let id = self.parent.with(("key", key));
        self.ctx.check_key(id);
        self.nested(id, f)
    }
}
