//! 绐楀彛鏄剧ず銆侀殣钘忋€佸叧闂笌甯у憟鐜般€?
use super::*;

impl View {
    /// Draws and presents a frame and syncs the window, which shows once the window it is over, if
    /// any, has (`parent_shown`). `None` without a window.
    pub(crate) fn frame<A: App>(
        &mut self,
        app: &mut A,
        shared: &Shared,
        parent_shown: bool,
        app_frame: bool,
    ) -> Option<FrameOutput> {
        let trace = shared.trace;
        let startup = trace && !self.shown && self.key == Window::MAIN;
        let View { ctx, surface, .. } = self;
        let surface = surface.as_mut()?;
        #[cfg(windows)]
        surface.native.clock.clear_frame();
        if self.minimized || !self.visible {
            return None;
        }
        if startup {
            shared.mark("first frame started");
        }
        self.rescaled = false;
        // The timer counts from the start, so that drawing does not lengthen the interval.
        self.last_frame = Instant::now();
        let tapped = self.lifted && ctx.input.pressed && !ctx.input.cancel;
        let zoom_before = ctx.zoom();
        ctx.native = Some(Arc::clone(&surface.window));
        let mut output = ctx.draw(&mut surface.renderer, app, app_frame);
        ctx.native = None;
        let zoom_after = ctx.zoom();
        #[cfg(target_arch = "wasm32")]
        platform::web::frame_drawn(self.last_frame.elapsed(), output.drawn, output.damaged);
        // Build the accessibility tree only when assistive technology is active.
        if output.drawn {
            surface.access.update_if_active(|| ctx.accessibility());
        }
        // Clear the pointer after a lift and redraw to drop hover.
        let lifted = std::mem::take(&mut self.lifted);
        if lifted {
            ctx.input.pointer = None;
        }
        if trace {
            eprintln!(
                "fui: frame drawn={} damaged={:.0} repaint={}",
                output.drawn, output.damaged, output.repaint
            );
        }
        let window = Arc::clone(&surface.window);
        if startup {
            shared.mark("first frame drawn");
        }
        // Apply before a size request so it includes the right frame.
        if let Some(decorations) =
            decoration_change(self.decorations, output.decorations, self.transparent)
        {
            self.decorations = decorations;
            self.track_edge(None);
            self.apply_decorations(&window);
        }
        // Placed before it shows, so as not to show where it was first.
        if let Some((x, y)) = output.window_position.filter(|_| !MOBILE) {
            let (monitors, primary) = (window.available_monitors(), window.primary_monitor());
            let position = screens::position_at(monitors, primary, (x, y));
            platform::move_window(&window, position, self.shown);
        }
        let mut resized = false;
        if let Some((w, h)) = output.window_size.filter(|_| !MOBILE) {
            let before = window.inner_size();
            // `true` where it applies at once with no resize event to follow. Elsewhere it may
            // still apply at once, so the size tells.
            let unreported = platform::request_inner_size(&window, LogicalSize::new(w, h));
            resized = window.inner_size() != before;
            if unreported || resized {
                self.resized();
            }
        }
        // Resized by its first frame, it shows with the next, drawn at that size; only once, for
        // a frame that resizes it each time.
        let wait = !self.shown && resized && !self.held;
        self.held |= wait;
        if !self.shown && !wait && parent_shown {
            self.show(&window);
            if startup {
                shared.mark("window shown");
            }
        }
        if output.cursor != self.cursor {
            if self.edge.is_none() {
                window.set_cursor(winit_cursor(output.cursor));
            }
            self.cursor = output.cursor;
            if trace {
                eprintln!("fui: cursor {:?}", output.cursor);
            }
        }
        if let Some(title) = &output.title {
            window.set_title(title);
        }
        if let Some(fullscreen) = output.fullscreen {
            window.set_fullscreen(fullscreen.then_some(Fullscreen::Borderless(None)));
        }
        if let Some(always_on_top) = output.always_on_top {
            window.set_window_level(window_level(always_on_top));
        }
        self.set_click_through(output.click_through);
        if output.minimize_window && !MOBILE {
            platform::minimize(&window);
        }
        if let Some(maximized) = output.window_maximized.filter(|_| !MOBILE) {
            window.set_maximized(maximized);
        }
        if output.focus_window {
            platform::focus_window(&window, None);
        }
        if let Some(wanted) = output.attention
            && let Some(attention) = self.attention.ask(wanted)
        {
            platform::request_attention(&window, attention);
        }
        if output.drag_window {
            let _ = window.drag_window();
            // The system moves the window and keeps the release.
            self.ctx.input.down = false;
        }
        if let Some(out) = output.drag_out.take() {
            self.start_drag_out(&window, &out, shared);
        }
        if output.title_bar_double_click {
            platform::title_bar_double_click(&window);
        }
        // Physical pixels of the content, as hit testing counts them; only for a title bar of the
        // app's own, as the system's has its own button, and a window the user may resize.
        let scale = self.input_scale() as f32;
        let button = (self.ctx.maximize_button())
            .filter(|_| self.options.resizable && !self.decorated(self.transparent))
            .map(|r| Rect::new(r.x * scale, r.y * scale, r.w * scale, r.h * scale));
        if button != self.maximize_button {
            platform::set_maximize_button(&window, button);
            self.maximize_button = button;
        }
        if let Some((x, y)) = output.window_menu {
            let zoom = self.ctx.zoom();
            platform::show_window_menu(&window, (x * zoom, y * zoom));
        }
        // One file dialog per window at a time.
        if let Some((id, dialog)) = output.file_dialog.take()
            && self.dialog_open.is_none()
        {
            let request = Arc::new(id);
            self.dialog_open = Some(Arc::clone(&request));
            if trace {
                eprintln!("fui: file dialog {:?}", dialog.kind);
            }
            let (proxy, key) = (shared.proxy.clone(), self.key);
            let done = move |paths| {
                let _ = proxy.send_event(Event::FileDialog(key, request, paths));
            };
            self.dialog_parent = platform::show_file_dialog(&window, dialog, Box::new(done));
        }
        let appearance = self.ctx.appearance();
        if appearance != self.appearance {
            self.appearance = appearance;
            window.set_theme(window_theme(appearance));
            (self.ctx).set_system_dark(platform::system_dark(&window));
            window.request_redraw();
        }
        if zoom_after != zoom_before {
            self.rescale_pointer(zoom_before, zoom_after);
            if self.sync_insets() {
                window.request_redraw();
            }
        }
        self.sync_ime(&output, tapped, trace);
        let gesturing = (self.surface.as_ref()).is_some_and(|s| s.native.touchpad_running());
        self.animating = output.repaint || !output.drawn || lifted || gesturing;
        if let Some(text) = &output.clipboard {
            platform::set_clipboard_text(text);
            if trace {
                eprintln!("fui: clipboard set, {} chars", text.chars().count());
            }
        }
        if let (Some(image), Some(write)) = (&output.clipboard_image, self.ctx.write_image) {
            write(image);
            if trace {
                let (width, height) = image.size();
                eprintln!("fui: clipboard set, {width} x {height} image");
            }
        }
        self.wake = output.wake;
        #[cfg(target_os = "android")]
        {
            let dark = self.ctx.theme().is_dark();
            if self.bars_dark != Some(dark) {
                platform::android::set_bar_appearance(dark);
                self.bars_dark = Some(dark);
            }
            let back = self.ctx.has_closer();
            if self.back_handled != Some(back) {
                platform::android::set_back_handled(back);
                self.back_handled = Some(back);
            }
        }
        // Animation frames come from the display link, or the timer in `poll`. Requesting a redraw
        // here would draw continuously.
        let animating = self.animating;
        if let Some(surface) = &mut self.surface {
            surface.native.set_animating(animating);
            // Showing the window or setting its state may have undone what shows its alpha.
            surface.renderer.window_changed();
        }
        Some(output)
    }

    /// Shows the window, centered first if it opens so, over its parent if any.
    pub(crate) fn show(&mut self, window: &WinitWindow) {
        if std::mem::take(&mut self.center) {
            self.move_to_middle(window);
        }
        if let Some(at) = self.hidden_at.take() {
            platform::move_window(window, at, false);
        }
        let parent = self.parent.as_ref().and_then(|(_, parent)| parent.upgrade());
        platform::show_window(window, self.options.focused, parent.as_deref());
        if std::mem::take(&mut self.focus_on_show) {
            platform::focus_window(window, None);
        }
        (self.shown, self.held) = (true, false);
    }

    /// Moves the window, with its title bar and border, to the middle of its parent, or else of the
    /// main screen's work area.
    pub(crate) fn move_to_middle(&self, window: &WinitWindow) {
        let outer = |window: &WinitWindow| {
            let size = window.outer_size().to_logical::<f32>(window.scale_factor());
            (size.width, size.height)
        };
        let (monitors, _) = platform::monitors(window);
        let Some(main) = monitors.iter().find(|m| m.primary).or(monitors.first()) else {
            return;
        };
        let parent = self.parent.as_ref().and_then(|(_, parent)| parent.upgrade());
        let parent = parent.and_then(|parent| {
            let (x, y) = screens::position_of(&parent)?;
            let (w, h) = outer(&parent);
            Some(Rect::new(x, y, w, h))
        });
        let area = parent.unwrap_or(main.work_area);
        // Kept on the screen the middle is on.
        let (cx, cy) = (area.x + area.w / 2.0, area.y + area.h / 2.0);
        let screen = monitors.iter().find(|m| m.work_area.contains(cx, cy)).unwrap_or(main);
        let at = middle(area, outer(window), screen.work_area);
        let (monitors, primary) = (window.available_monitors(), window.primary_monitor());
        platform::move_window(window, screens::position_at(monitors, primary, at), false);
    }

    /// Hides the window, which keeps its interface state and draws nothing until shown again.
    pub(crate) fn hide(&mut self) {
        self.visible = false;
        (self.held, self.focus_on_show) = (false, false);
        // Shown again where the pointer then is, with no press carried over.
        self.ctx.input.pointer = None;
        self.edge = None;
        self.ctx.set_window_focused(false);
        let Some(surface) = &mut self.surface else {
            return;
        };
        surface.native.set_animating(false);
        surface.renderer.set_occluded(true);
        if std::mem::take(&mut self.shown) {
            self.hidden_at = platform::hide_window(&surface.window);
        }
    }

    /// Makes a hidden window draw again, from scratch, to show with its next frame.
    pub(crate) fn unhide(&mut self) {
        self.visible = true;
        if let Some(surface) = &mut self.surface {
            surface.renderer.set_occluded(false);
            surface.renderer.invalidate();
        }
    }

    /// Lets the pointer through the window or not, if asked and not already so.
    pub(crate) fn set_click_through(&mut self, click_through: Option<bool>) {
        if let Some(click_through) = click_through.filter(|&wanted| wanted != self.click_through)
            && let Some(window) = self.window()
        {
            platform::set_click_through(window, click_through, self.transparent);
            self.click_through = click_through;
        }
    }

    /// Follows a new size or scale of the window.
    pub(crate) fn resized(&mut self) {
        // Keep the layout while minimized.
        self.minimized = self.window().is_some_and(|window| {
            let size = window.inner_size();
            size.width == 0
                || size.height == 0
                || (cfg!(windows) && window.is_minimized() == Some(true))
        });
        if self.minimized {
            #[cfg(windows)]
            if let Some(surface) = &mut self.surface {
                // A posted app wake reaches the loop even when Windows does not paint the window.
                surface.native.set_animating(false);
            }
            return;
        }
        if let Some(window) = self.window().cloned() {
            self.apply_decorations(&window);
        }
        if let Some(surface) = &mut self.surface {
            surface.renderer.resize();
        }
        // Android configuration changes, including dark mode and the font size, arrive as scale
        // changes.
        if let Some(window) = self.window() {
            let (dark, scale) = (platform::system_dark(window), platform::text_scale(window));
            self.ctx.set_system_dark(dark);
            self.ctx.set_system_text_scale(scale);
        }
        self.sync_insets();
        self.sync_position();
        self.sync_maximized();
        self.redraw();
    }
}
