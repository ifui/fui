//! 窗口几何：画布、尺寸、位置、最小最大尺寸与显示状态。

use super::*;

impl Options {
    /// Draws into the page's `<canvas>` with this `id` (web only).
    ///
    /// The page sizes the canvas with CSS and the window follows it. Without this, the window
    /// uses `<canvas id="fui">`; if the canvas is missing, one of the size in [`Options::size`]
    /// is appended to the page. Give each window of [`Ui::open_window`] its own canvas. A canvas
    /// named here gets the keyboard focus when clicked, not when its window opens.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use fui::Options;
    ///
    /// // <canvas id="preview" style="width: 100%; height: 320px"></canvas>
    /// let options = Options::new("Preview").canvas("preview");
    /// ```
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn canvas(mut self, id: impl Into<String>) -> Options {
        self.canvas = Some(id.into());
        self
    }

    /// Sets the content size in logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Notes").size(960, 640);
    /// assert_eq!(options.size, (960.0, 640.0));
    /// ```
    #[must_use]
    pub fn size(mut self, width: impl Length, height: impl Length) -> Options {
        self.size = (width.px(), height.px());
        self
    }

    /// Sets the window position in logical pixels: where its top left corner is on the screen,
    /// with the title bar. It replaces [`Options::centered`].
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Notes").position(120, 80);
    /// assert_eq!(options.position, Some((120.0, 80.0)));
    /// ```
    #[must_use]
    pub fn position(mut self, x: impl Length, y: impl Length) -> Options {
        self.position = Some((x.px(), y.px()));
        self.centered = false;
        self
    }

    /// Opens the window in the middle of the main screen's work area, the part that the taskbar,
    /// the Dock and the menu bar leave, with its title bar and border; a window opened over a
    /// [`parent`](Options::parent) opens in the middle of that instead. A window too large for
    /// the work area keeps its top left corner in it. It replaces [`Options::position`].
    ///
    /// Ignored on Wayland, where the compositor places windows, on mobile and on the web.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Notes").size(860, 580).centered();
    /// assert!(options.centered);
    /// ```
    #[must_use]
    pub fn centered(mut self) -> Options {
        self.centered = true;
        self.position = None;
        self
    }

    /// Sets the minimum content size in logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Notes").min_size(480, 320);
    /// assert_eq!(options.min_size, Some((480.0, 320.0)));
    /// ```
    #[must_use]
    pub fn min_size(mut self, width: impl Length, height: impl Length) -> Options {
        self.min_size = Some((width.px(), height.px()));
        self
    }

    /// Sets the maximum content size in logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Palette").min_size(240, 160).max_size(480, 640);
    /// assert_eq!(options.max_size, Some((480.0, 640.0)));
    /// ```
    #[must_use]
    pub fn max_size(mut self, width: impl Length, height: impl Length) -> Options {
        self.max_size = Some((width.px(), height.px()));
        self
    }

    /// Sets whether the user can resize.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("About").size(360, 240).resizable(false);
    /// assert!(!options.resizable);
    /// ```
    #[must_use]
    pub fn resizable(mut self, resizable: bool) -> Options {
        self.resizable = resizable;
        self
    }

    /// Sets whether to start in full screen.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Presentation").fullscreen(true);
    /// assert!(options.fullscreen);
    /// ```
    #[must_use]
    pub fn fullscreen(mut self, fullscreen: bool) -> Options {
        self.fullscreen = fullscreen;
        self
    }

    /// Sets whether to open the window maximized, or on macOS zoomed, with [`size`](Self::size)
    /// and [`position`](Self::position) as the place it returns to when restored. Keep
    /// [`Ui::window_maximized`](crate::Ui::window_maximized) with the window's position and size
    /// to open it as it was left.
    ///
    /// Full screen takes precedence over it, and it leaves [`centered`](Self::centered) nothing
    /// to do: a window restored is where the system places it, unless it has a position.
    /// Ignored on the web and mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Editor").size(960, 640).maximized(true);
    /// assert!(options.maximized);
    /// ```
    #[must_use]
    pub fn maximized(mut self, maximized: bool) -> Options {
        self.maximized = maximized;
        self
    }

    /// Whether the window opens maximized: not in full screen, nor where the system has no such
    /// state.
    pub(crate) fn fills_screen(&self) -> bool {
        self.maximized
            && !self.fullscreen
            && !crate::platform::MOBILE
            && cfg!(not(target_arch = "wasm32"))
    }
}
