//! 窗口清除边距、标题栏边距、窗口位置与焦点、键位映射和唤醒器设置。

use std::sync::Arc;

use super::super::Context;
use crate::action::Keymap;
use crate::app::Waker;

impl Context {
    /// Sets the clear insets at the window edges in logical pixels, such as a safe area.
    ///
    /// The background still fills the window.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Edges, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_insets(Edges {
    ///     top: 44.0,
    ///     bottom: 34.0,
    ///     ..Edges::default()
    /// });
    /// ```
    pub fn set_insets(&mut self, insets: crate::style::Edges) {
        self.reveal_focus |= insets != self.insets && self.focus.is_some();
        self.insets = insets;
    }

    /// Sets where the window buttons of an integrated title bar are, in logical pixels, for
    /// [`Ui::title_bar_insets`](crate::Ui::title_bar_insets). Update it when the window resizes
    /// or enters full screen.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Theme, TitleBarInsets};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_title_bar_insets(TitleBarInsets::new(78.0, 0.0, 28.0));
    /// ```
    pub fn set_title_bar_insets(&mut self, insets: crate::window::TitleBarInsets) {
        self.title_bar_insets = insets;
    }

    /// Sets where the window is on the screen, which
    /// [`Ui::window_position`](crate::Ui::window_position) returns: its top left corner in logical
    /// pixels, or `None` if unknown. A host sets it when the window opens and whenever it moves.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_window_position(Some((120.0, 80.0)));
    /// ```
    pub fn set_window_position(&mut self, position: Option<(f32, f32)>) {
        self.window_position = position;
    }

    /// Sets whether the window is maximized, which
    /// [`Ui::window_maximized`](crate::Ui::window_maximized) returns; `false` until set. A host
    /// sets it when the window opens and whenever it resizes.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_window_maximized(true);
    /// ```
    pub fn set_window_maximized(&mut self, maximized: bool) {
        self.window_maximized = maximized;
    }

    /// Sets whether the window has the keyboard, which
    /// [`Ui::window_focused`](crate::Ui::window_focused) returns; `true` until set. A host sets
    /// it when the window opens and whenever it gains or loses focus. A window in the back sees
    /// no release, so losing focus drops the press and drag it may have gone on with.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_window_focused(false);
    /// ```
    pub fn set_window_focused(&mut self, focused: bool) {
        self.window_focused = focused;
        if !focused {
            self.cancel_pointer();
        }
    }

    /// Returns the application's keymap. See [`Keymap`].
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Keymap, Theme};
    ///
    /// let ctx = Context::new(Theme::light());
    /// assert_eq!(ctx.keymap(), &Keymap::new());
    /// ```
    pub fn keymap(&self) -> &Keymap {
        &self.keymap
    }

    /// Replaces the keymap. See [`Ui::set_keymap`](crate::Ui::set_keymap).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Keymap, Theme};
    ///
    /// fui::actions! {
    ///     enum Command {
    ///         Save = "save",
    ///     }
    /// }
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_keymap(Keymap::new().bind("mod-s", Command::Save));
    /// assert_eq!(ctx.keymap().keys(Command::Save).count(), 1);
    /// ```
    pub fn set_keymap(&mut self, keymap: Keymap) {
        if *self.keymap != keymap {
            self.keymap = Arc::new(keymap);
            self.settle = true;
        }
    }

    pub(crate) fn shared_keymap(&self) -> &Arc<Keymap> {
        &self.keymap
    }

    /// Takes another window's keymap.
    pub(crate) fn share_keymap(&mut self, keymap: Arc<Keymap>) {
        self.keymap = keymap;
    }

    /// Sets how other threads request a redraw.
    ///
    /// The window layer connects it to the event loop.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::sync::Arc;
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// use fui::{Context, Theme, Waker};
    ///
    /// let woken = Arc::new(AtomicBool::new(false));
    /// let flag = Arc::clone(&woken);
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_waker(Waker::new(move || flag.store(true, Ordering::Relaxed)));
    /// ```
    pub fn set_waker(&mut self, waker: Waker) {
        self.waker = waker;
    }
}
