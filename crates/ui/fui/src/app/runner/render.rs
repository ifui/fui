//! 窗口渲染：应用帧轮询、重绘请求与一帧的构建、输入和绘制。

use super::*;

impl<A: App> Runner<A> {
    /// Runs application frames after queued window events, without a winit user event per frame.
    #[cfg(windows)]
    pub(super) fn draw_app_frames(&mut self, event_loop: &ActiveEventLoop) {
        let pending = |view: &View| {
            let surface = view.surface.as_ref()?;
            surface.native.clock.frame_pending().then(|| surface.window.id())
        };
        self.app_frames.clear();
        self.app_frames.extend(self.views.iter().filter_map(pending));
        for i in 0..self.app_frames.len() {
            if event_loop.exiting() {
                break;
            }
            if let Some(index) = self.find(self.app_frames[i])
                && pending(&self.views[index]).is_some()
            {
                self.redraw_frame(event_loop, index, true);
            }
        }
    }

    /// Reads native input that arrived between frames, for either redraw source.
    pub(super) fn redraw_frame(
        &mut self,
        event_loop: &ActiveEventLoop,
        index: usize,
        app_frame: bool,
    ) {
        let view = &mut self.views[index];
        let window = view.window().cloned();
        platform::take_text(window.as_deref(), &mut view.ctx.input, self.shared.trace);
        view.read_touchpad();
        #[cfg(any(windows, target_os = "macos"))]
        view.read_drops();
        self.frame(event_loop, index, app_frame);
    }

    /// Draws a frame, then handles its requests that affect other windows or the app.
    pub(super) fn frame(&mut self, event_loop: &ActiveEventLoop, index: usize, app_frame: bool) {
        // A window over another shows once that one has, where it was placed.
        let parent = self.views[index].parent.as_ref().map(|(parent, _)| *parent);
        let parent_shown =
            parent.is_none_or(|parent| self.views.iter().any(|v| v.key == parent && v.shown));
        let view = &mut self.views[index];
        let was_shown = view.shown;
        let Some(output) = view.frame(&mut self.app, &self.shared, parent_shown, app_frame) else {
            return;
        };
        let shown = !was_shown && view.shown;
        // The screens are watched once the app reads them.
        if !self.screens_watched && view.ctx.monitors.get().is_some() {
            self.screens_watched = true;
            let proxy = self.shared.proxy.clone();
            platform::watch_screens(move || {
                let _ = proxy.send_event(Event::Screens);
            });
        }
        let style = (
            view.ctx.themes().0,
            view.ctx.themes().1,
            view.ctx.appearance(),
            view.ctx.locale(),
            view.ctx.text_scale(),
            view.ctx.zoom(),
        );
        let touched = std::mem::take(&mut view.touched);
        let keymap = Arc::clone(view.ctx.shared_keymap());
        if !Arc::ptr_eq(&keymap, &self.keymap) {
            self.keymap = keymap;
            for other in &mut self.views {
                other.ctx.share_keymap(Arc::clone(&self.keymap));
            }
            self.redraw_all();
        }
        if style != self.style {
            self.style = style;
            for other in &mut self.views {
                let prev_zoom = other.ctx.zoom();
                other.ctx.set_themes(style.0, style.1);
                other.ctx.set_appearance(style.2);
                other.ctx.set_locale(style.3);
                other.ctx.set_text_scale(style.4);
                other.ctx.set_zoom(style.5);
                if other.ctx.zoom() != prev_zoom {
                    other.rescale_pointer(prev_zoom, other.ctx.zoom());
                    other.sync_insets();
                }
            }
            self.redraw_all();
        }
        // Input may have changed app state that other windows show.
        if touched {
            for (i, other) in self.views.iter().enumerate() {
                if i != index {
                    other.redraw();
                }
            }
        }
        if let Some(badge) = output.badge
            && badge != self.badge
        {
            self.badge = badge;
            let theme = self.views[index].ctx.theme();
            let (fill, ink) = (theme.danger, theme.danger_foreground);
            let windows = self.views.iter().filter_map(|v| v.window().map(|w| &**w));
            platform::set_badge(windows, self.badge.as_deref(), fill, ink);
        }
        let key = self.views[index].key;
        let requests = Requests {
            open: output.open_windows,
            close: output.close_window.then_some(key).into_iter().collect(),
            request_close: output.request_close.then_some(key).into_iter().collect(),
            show: output.hide_window.then_some((key, false)).into_iter().collect(),
            focus: Vec::new(),
            minimize: Vec::new(),
            quit: output.quit,
        };
        if self.apply(event_loop, requests) {
            self.update(event_loop, false);
        }
        // A first frame that resized the window shows it with the next, drawn at that size.
        if platform::DRAW_ON_CREATE
            && parent_shown
            && let Some(index) = self.index(key)
            && self.views[index].held
        {
            self.frame(event_loop, index, false);
        }
        // The windows over it that waited for it show now.
        if shown {
            let waiting: Vec<_> = (self.views.iter())
                .filter(|v| v.visible && !v.shown)
                .filter(|v| v.parent.as_ref().is_some_and(|(parent, _)| *parent == key))
                .map(|v| v.key)
                .collect();
            for window in waiting {
                if let Some(index) = self.index(window) {
                    self.draw_first(event_loop, index);
                }
            }
        }
    }
}
