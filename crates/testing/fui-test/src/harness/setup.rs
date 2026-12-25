//! 测试环境 [`Setup`]：窗口大小、缩放、主题、字体与动效开关。

use fui::{FontSet, Length, Theme};

/// How a [`Harness`] is set up, for [`Harness::with`]: a window of 800 × 600 logical pixels at
/// scale 1, as [`Options`](fui::Options) opens one, the light theme, the fonts of
/// [`fonts`](crate::fonts) and no transitions.
///
/// # Examples
///
/// ```
/// use fui::Theme;
/// use fui_test::{Harness, Setup};
///
/// # struct Hello;
/// # impl fui::App for Hello {
/// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
/// #         ui.text("Hello");
/// #     }
/// # }
/// let setup = Setup::new().size(360, 640).scale(2.0).theme(Theme::dark());
/// let harness = Harness::with(setup, Hello);
/// assert_eq!(harness.snapshot().width, 720);
/// ```
#[derive(Debug, Clone)]
#[must_use]
pub struct Setup {
    pub(super) size: (f32, f32),
    pub(super) scale: f32,
    pub(super) theme: Theme,
    pub(super) fonts: FontSet,
    pub(super) motion: bool,
}

impl Default for Setup {
    fn default() -> Setup {
        Setup::new()
    }
}

impl Setup {
    /// Creates the default setup.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Setup};
    ///
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.text("Hello");
    /// #     }
    /// # }
    /// let harness = Harness::with(Setup::new(), Hello);
    /// assert_eq!((harness.snapshot().width, harness.snapshot().height), (800, 600));
    /// ```
    pub fn new() -> Setup {
        Setup {
            size: (800.0, 600.0),
            scale: 1.0,
            theme: Theme::light(),
            fonts: crate::fonts(),
            motion: false,
        }
    }

    /// Sets the size of the window in logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Setup};
    ///
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.text("Hello");
    /// #     }
    /// # }
    /// let harness = Harness::with(Setup::new().size(320, 200), Hello);
    /// assert_eq!((harness.snapshot().width, harness.snapshot().height), (320, 200));
    /// ```
    pub fn size(mut self, width: impl Length, height: impl Length) -> Setup {
        self.size = (width.px(), height.px());
        self
    }

    /// Sets the scale factor of the screen: 2 draws each logical pixel as four.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Setup};
    ///
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.text("Hello");
    /// #     }
    /// # }
    /// let harness = Harness::with(Setup::new().scale(1.5), Hello);
    /// assert_eq!(harness.snapshot().width, 1200);
    /// ```
    pub fn scale(mut self, scale: f32) -> Setup {
        self.scale = scale;
        self
    }

    /// Sets the theme. Its transitions are off unless [`Setup::motion`] keeps them.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Theme;
    /// use fui_test::{Harness, Setup};
    ///
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.text("Hello");
    /// #     }
    /// # }
    /// let harness = Harness::with(Setup::new().theme(Theme::dark()), Hello);
    /// assert!(harness.ctx.theme().is_dark());
    /// ```
    pub fn theme(mut self, theme: Theme) -> Setup {
        self.theme = theme;
        self
    }

    /// Sets the fonts, such as the app's own, or [`fonts`](crate::fonts) with one added for a
    /// script they lack. Characters that none of them has are drawn with a font of the machine,
    /// as are all with `FontSet::default()`, and then differ from one machine to another.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::FontSpec;
    /// use fui_test::{Harness, Setup};
    ///
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.text("Hello");
    /// #     }
    /// # }
    /// let mut fonts = fui_test::fonts();
    /// // Geist Mono for the interface too.
    /// fonts.ui = fonts.mono.clone();
    /// let harness = Harness::with(Setup::new().fonts(fonts), Hello);
    /// ```
    pub fn fonts(mut self, fonts: FontSet) -> Setup {
        self.fonts = fonts;
        self
    }

    /// Keeps the theme's transitions, to test how something moves: [`Harness::advance`] and
    /// [`Harness::settle`] run them. Without it a change shows at once, in the frame it is made;
    /// with it, what an action starts, such as a popover fading in, shows once time has passed.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role, Setup};
    ///
    /// # struct Settings(bool);
    /// # impl fui::App for Settings {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.switch(&mut self.0, "Wi-Fi");
    /// #     }
    /// # }
    /// let mut harness = Harness::with(Setup::new().motion(true), Settings(false));
    /// // The thumb is on its way, so the interface asks for the next frame.
    /// assert!(harness.click(Role::Switch, "Wi-Fi").repaint);
    /// assert!(!harness.settle().repaint);
    /// ```
    pub fn motion(mut self, motion: bool) -> Setup {
        self.motion = motion;
        self
    }
}
