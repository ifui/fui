//! 窗口开关与层级：打开、退出请求、关闭确认、父子关系清理和移除。

use super::*;

impl<A: App> Runner<A> {
    /// Opens a window, or raises it if already open, showing it if hidden.
    pub(super) fn open(&mut self, event_loop: &ActiveEventLoop, key: Window, options: Options) {
        if self.index(key).is_some() {
            self.focus(event_loop, key, false, None);
            return;
        }
        if MOBILE {
            return;
        }
        if self.shared.trace {
            eprintln!("fui: window opened, {} open", self.views.len() + 1);
        }
        let mut view = View::new(key, options, self.style, &self.shared);
        view.ctx.share_keymap(Arc::clone(&self.keymap));
        self.views.push(view);
        self.sync_windows();
        let index = self.views.len() - 1;
        if let Err(error) = self.create(event_loop, index) {
            eprintln!("fui: cannot open the window: {}", error.0);
            self.views.remove(index);
            self.sync_windows();
        }
        self.redraw_all();
    }

    /// Asks each window in turn, as closing it would, and exits if all agree. One that refuses
    /// keeps the application, and the windows asked before it, open.
    pub(super) fn quit_requested(&mut self, event_loop: &ActiveEventLoop) {
        for view in &self.views {
            if !self.app.close_requested(view.key) {
                view.redraw();
                return;
            }
        }
        event_loop.exit();
    }

    /// Closes a window, and the windows over it, if `App::close_requested` agrees for each, those
    /// asked first; returns whether they closed.
    pub(super) fn close_if_agreed(&mut self, index: usize) -> bool {
        let closing = closing(&self.parents(), self.views[index].key);
        if closing.into_iter().all(|window| self.app.close_requested(window)) {
            self.remove(index);
            return true;
        }
        self.views[index].redraw();
        false
    }

    /// Each window and the window it is over.
    pub(super) fn parents(&self) -> Vec<(Window, Option<Window>)> {
        let parent = |view: &View| view.parent.as_ref().map(|(parent, _)| *parent);
        self.views.iter().map(|view| (view.key, parent(view))).collect()
    }

    /// Closes a window and the windows over it, those first, freeing their windows and renderers.
    pub(super) fn remove(&mut self, index: usize) {
        for window in closing(&self.parents(), self.views[index].key) {
            if let Some(index) = self.views.iter().position(|v| v.key == window) {
                if let Some(window) = self.views[index].window().cloned() {
                    platform::ime_close(&window);
                }
                self.views.remove(index);
            }
        }
        if self.shared.trace {
            eprintln!("fui: window closed, {} open", self.views.len());
        }
        self.sync_windows();
        self.redraw_all();
    }
}
