//! 窗口行为：置顶、装饰、透明、焦点、任务栏、父窗口与图标。

use super::*;

impl Options {
    /// Sets whether to keep the window above other windows. Change it later with
    /// [`Ui::set_always_on_top`](crate::Ui::set_always_on_top).
    ///
    /// Ignored on Wayland, the web and mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Timer").size(240, 120).always_on_top(true);
    /// assert!(options.always_on_top);
    /// ```
    #[must_use]
    pub fn always_on_top(mut self, always_on_top: bool) -> Options {
        self.always_on_top = always_on_top;
        self
    }

    /// Sets whether the window opens with the system's title bar and border.
    ///
    /// Change this later with [`Ui::set_decorations`](crate::Ui::set_decorations).
    ///
    /// Without them, let a part of the interface move the window with
    /// [`Container::drag_window`](crate::Container::drag_window), and draw the window's buttons
    /// with [`Ui::minimize_window`](crate::Ui::minimize_window),
    /// [`Ui::set_window_maximized`](crate::Ui::set_window_maximized) and
    /// [`Ui::close_window`](crate::Ui::close_window). A [resizable](Self::resizable) window is
    /// still resized by its edges, and [`Options::integrated_title_bar`] has nothing to extend
    /// into. Ignored on the web and mobile.
    ///
    /// On Windows, a resizable window has the system's shadow, and on Windows 11 its rounded
    /// corners, and is resized from just outside its sides and bottom, so content there takes
    /// presses. A [transparent](Self::transparent) one has neither and is resized from inside
    /// its edges.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Timer").size(240, 120).decorations(false);
    /// assert!(!options.decorations);
    /// ```
    #[must_use]
    pub fn decorations(mut self, decorations: bool) -> Options {
        self.decorations = decorations;
        self
    }

    /// Sets whether the window shows what is behind it wherever the interface draws nothing or
    /// draws with alpha: it then has no background of its own, so give the parts that need one a
    /// background, such as [`Container::bg_surface`](crate::Container::bg_surface).
    ///
    /// A frame is drawn once, into a canvas that keeps alpha, and only where it changes, so it
    /// costs about as much as an opaque one; a frame without a change is not drawn. On Windows
    /// the window has no [decorations](Self::decorations), and the pointer goes through fully
    /// transparent pixels to what is behind. X11 needs a compositing manager. Without one, and
    /// on the web and mobile, the window stays opaque, with the theme's background.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let overlay = Options::new("Overlay").size(320, 120).decorations(false).transparent(true);
    /// assert!(overlay.transparent);
    /// ```
    #[must_use]
    pub fn transparent(mut self, transparent: bool) -> Options {
        self.transparent = transparent;
        self
    }

    /// Sets whether the pointer goes through the window to what is behind it, as for an overlay
    /// that only shows something. Change it later with
    /// [`Ui::set_click_through`](crate::Ui::set_click_through).
    ///
    /// Ignored on the web and mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Overlay").always_on_top(true).click_through(true);
    /// assert!(options.click_through);
    /// ```
    #[must_use]
    pub fn click_through(mut self, click_through: bool) -> Options {
        self.click_through = click_through;
        self
    }

    /// Sets whether the window takes the keyboard focus when it opens. One that does not, such
    /// as a notification, leaves the focus where the user is working, also when it is opened
    /// again while open.
    ///
    /// Only Windows and macOS can open a window without focusing it.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Reminder").size(320, 96).focused(false);
    /// assert!(!options.focused);
    /// ```
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Options {
        self.focused = focused;
        self
    }

    /// Sets whether the window shows when it opens. One that does not opens hidden, as
    /// [`Ui::hide_window`](crate::Ui::hide_window) leaves it, until
    /// [`AppControl::show_window`] or [`AppControl::focus_window`] shows it: for an app that
    /// starts in the tray, or a window kept ready to show at once. It draws nothing until then.
    ///
    /// Ignored on the web and mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Clipboard history").visible(false);
    /// assert!(!options.visible);
    /// ```
    #[must_use]
    pub fn visible(mut self, visible: bool) -> Options {
        self.visible = visible;
        self
    }

    /// Sets whether the window is left out of the taskbar, as suits an overlay or a notification
    /// that belongs to another window (Windows). Ignored elsewhere.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Overlay").skip_taskbar(true);
    /// assert!(options.skip_taskbar);
    /// ```
    #[must_use]
    pub fn skip_taskbar(mut self, skip_taskbar: bool) -> Options {
        self.skip_taskbar = skip_taskbar;
        self
    }

    /// Opens the window over `parent`, an open window: it stays above it, minimizes with it rather
    /// than on its own, and closes before it. When the user closes `parent`, [`App::close_requested`]
    /// is asked for this window first, and either both close or neither does. Use it for a
    /// window that belongs to another, such as its settings or a tool palette; to keep the user
    /// in one window until they answer, use a [dialog](crate::Ui::dialog) in it instead.
    ///
    /// On macOS it moves with `parent`, as the system's child windows do, and on Windows it has no
    /// taskbar button of its own. Ignored on mobile and the web, and when `parent` is not open or
    /// is the window itself.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Options, Window};
    ///
    /// let options = Options::new("Find").size(320, 120).parent(Window::MAIN);
    /// assert_eq!(options.parent, Some(Window::MAIN));
    /// ```
    #[must_use]
    pub fn parent(mut self, parent: Window) -> Options {
        self.parent = Some(parent);
        self
    }

    /// Extends the content into the title bar (macOS): the title bar turns transparent and shows
    /// only the window buttons, over the top of the content. Keep controls clear of the buttons
    /// with [`Ui::title_bar_insets`](crate::Ui::title_bar_insets), and let a bar of your own move
    /// the window with [`Container::drag_window`](crate::Container::drag_window). Other platforms
    /// keep the system title bar, with zero insets.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Notes").size(960, 640).integrated_title_bar(true);
    /// assert!(options.integrated_title_bar);
    /// ```
    #[must_use]
    pub fn integrated_title_bar(mut self, integrated: bool) -> Options {
        self.integrated_title_bar = integrated;
        self
    }

    /// Identifies the application to the desktop, which then shows its icon and name, groups its
    /// windows and keeps it pinned. It applies to every window: only the options the application
    /// starts with set it.
    ///
    /// On Linux it is the Wayland `app_id` and the X11 `WM_CLASS`, which the desktop matches with
    /// the name of the application's `.desktop` file without the extension, such as
    /// `com.example.Notes`. Without it, they are the executable's name, as packages usually name
    /// that file. On Windows it is the `AppUserModelID`, by which the taskbar and notifications
    /// know the application: at most 128 characters and no spaces; without it, Windows knows the
    /// application by its executable. macOS, iOS and Android know it by its bundle or package.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Notes").app_id("com.example.Notes");
    /// assert_eq!(options.app_id.as_deref(), Some("com.example.Notes"));
    /// ```
    #[must_use]
    pub fn app_id(mut self, id: impl Into<String>) -> Options {
        self.app_id = Some(id.into());
        self
    }

    /// Sets the window icon. See [`Options::icon`].
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Bitmap, Options};
    ///
    /// let blue = [37_u8, 99, 235, 255].repeat(16 * 16);
    /// let icon = Bitmap::from_rgba(16, 16, blue).unwrap();
    /// let options = Options::new("Notes").icon(icon);
    /// assert!(options.icon.is_some());
    /// ```
    #[must_use]
    pub fn icon(mut self, icon: Bitmap) -> Options {
        self.icon = Some(icon);
        self
    }
}
