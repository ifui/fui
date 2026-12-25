//! Interface settings: theme, appearance, locale and zoom.

mod text;
mod window;

use super::Context;
use crate::app::{Appearance, TextScale};
use crate::locale::Locale;
use crate::theme::{TEXT_SCALES, Theme};
use crate::window::Window;

impl Context {
    /// Returns the current theme.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Theme};
    ///
    /// let ctx = Context::new(Theme::light());
    /// assert_eq!(ctx.theme().accent, Theme::light().accent);
    /// ```
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Replaces the theme with `theme` for both light and dark appearance.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_theme(Theme::dark());
    /// assert!(ctx.theme().is_dark());
    /// ```
    pub fn set_theme(&mut self, theme: Theme) {
        self.set_themes(theme, theme);
    }

    /// Sets the light and dark themes. The appearance picks one of them.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_themes(Theme::light(), Theme::dark());
    /// ctx.set_system_dark(true);
    /// assert!(ctx.theme().is_dark());
    /// ```
    pub fn set_themes(&mut self, light: Theme, dark: Theme) {
        // Kept at a text scale of 1, the window's applied when shown.
        self.themes = [light, dark].map(|theme| theme.with_text_scale(1.0));
        self.resolve_theme();
    }

    /// Sets the window of this interface and the application's open windows.
    ///
    /// New interface state belongs to [`Window::MAIN`], the only window open.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Theme, Window};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// let settings = Window::named("settings");
    /// ctx.set_windows(settings, &[Window::MAIN, settings]);
    /// ```
    pub fn set_windows(&mut self, window: Window, open: &[Window]) {
        self.window = window;
        self.windows.clear();
        self.windows.extend_from_slice(open);
    }

    /// Sets the text the framework shows by itself. See [`Locale`].
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Locale, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_locale(Locale::zh_cn());
    /// assert_eq!(ctx.locale().cancel, "取消");
    /// ```
    pub fn set_locale(&mut self, locale: Locale) {
        self.settle |= locale != self.locale;
        self.locale = locale;
    }

    /// Returns the text the framework shows by itself.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Locale, Theme};
    ///
    /// let ctx = Context::new(Theme::light());
    /// assert_eq!(ctx.locale(), Locale::en());
    /// ```
    pub fn locale(&self) -> Locale {
        self.locale
    }

    /// Returns the interface zoom factor (1.0 for none).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Theme};
    ///
    /// let ctx = Context::new(Theme::light());
    /// assert_eq!(ctx.zoom(), 1.0);
    /// ```
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Sets the interface zoom factor (1.0 for none), scaling everything drawn: from 0.5 to 3, as
    /// the text size is, and 1 when not finite. Positions in [`Input`](crate::Input), such as the
    /// pointer, are in the zoomed interface's logical pixels: a host divides its own by the zoom.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_zoom(1.5);
    /// assert_eq!(ctx.zoom(), 1.5);
    /// ```
    pub fn set_zoom(&mut self, zoom: f32) {
        let zoom = zoom_within(zoom);
        if zoom != self.zoom {
            self.zoom = zoom;
            self.settle = true;
        }
    }

    pub(crate) fn themes(&self) -> (Theme, Theme) {
        (self.themes[0], self.themes[1])
    }

    /// Returns the current appearance setting.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Appearance, Context, Theme};
    ///
    /// let ctx = Context::new(Theme::light());
    /// assert_eq!(ctx.appearance(), Appearance::System);
    /// ```
    pub fn appearance(&self) -> Appearance {
        self.appearance
    }

    /// Sets the appearance: always light, always dark, or following the system.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Appearance, Context, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_themes(Theme::light(), Theme::dark());
    /// ctx.set_appearance(Appearance::Dark);
    /// assert!(ctx.theme().is_dark());
    /// ```
    pub fn set_appearance(&mut self, appearance: Appearance) {
        self.appearance = appearance;
        self.resolve_theme();
    }

    /// Returns the text size setting.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, TextScale, Theme};
    ///
    /// let ctx = Context::new(Theme::light());
    /// assert_eq!(ctx.text_scale(), TextScale::System);
    /// ```
    pub fn text_scale(&self) -> TextScale {
        self.text_scale
    }

    /// Sets the text size: the system's, as by default, or a fixed scale. The themes' text is
    /// scaled by it, as [`Theme::with_text_scale`] scales it.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, TextScale, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light().with_font_size(14));
    /// ctx.set_text_scale(TextScale::Fixed(1.5));
    /// assert_eq!(ctx.theme().font_size, 21.0);
    /// ```
    pub fn set_text_scale(&mut self, scale: TextScale) {
        self.text_scale = scale;
        self.resolve_theme();
    }

    /// Sets the system's text size, as a scale where 1 gives the platform's sizes. It applies
    /// when the text size follows the system. A window reads it from the platform; an
    /// [`Offscreen`](crate::Offscreen) target's stays 1 until this is called.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light().with_font_size(14));
    /// // Windows' text size at 150%.
    /// ctx.set_system_text_scale(1.5);
    /// assert_eq!(ctx.theme().font_size, 21.0);
    /// assert_eq!(ctx.theme().text_scale, 1.5);
    /// ```
    pub fn set_system_text_scale(&mut self, scale: f32) {
        self.system_text_scale = scale;
        self.resolve_theme();
    }

    /// The text scale the themes are shown at.
    pub(crate) fn text_scale_now(&self) -> f32 {
        match self.text_scale {
            TextScale::System => self.system_text_scale,
            TextScale::Fixed(scale) => scale,
        }
    }
}

/// The zoom kept within the range the text size has: 1 when not finite.
pub(crate) fn zoom_within(zoom: f32) -> f32 {
    match zoom.is_finite() {
        true => zoom.clamp(TEXT_SCALES.0, TEXT_SCALES.1),
        false => 1.0,
    }
}
