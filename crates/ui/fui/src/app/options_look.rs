//! 外观与输入：外观、文字缩放、主题、按键映射、语言与缩放。

use super::*;

impl Options {
    /// Sets the appearance.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Appearance, Options};
    ///
    /// let options = Options::new("Reader").appearance(Appearance::Dark);
    /// assert_eq!(options.appearance, Appearance::Dark);
    /// ```
    #[must_use]
    pub fn appearance(mut self, appearance: Appearance) -> Options {
        self.appearance = appearance;
        self
    }

    /// Sets the text size: the system's, as by default, or a fixed scale.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Options, TextScale};
    ///
    /// let options = Options::new("Kiosk").text_scale(TextScale::Fixed(1.0));
    /// assert_eq!(options.text_scale, TextScale::Fixed(1.0));
    /// ```
    #[must_use]
    pub fn text_scale(mut self, scale: TextScale) -> Options {
        self.text_scale = scale;
        self
    }

    /// Sets one theme for both light and dark appearance.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Color, Options, Theme};
    ///
    /// let brand = Theme::light().with_accent(Color::hex(0x16a34a));
    /// let options = Options::new("Notes").theme(brand);
    /// assert_eq!(options.themes, (brand, brand));
    /// ```
    #[must_use]
    pub fn theme(self, theme: Theme) -> Options {
        self.themes(theme, theme)
    }

    /// Sets the light and dark themes.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Color, Options, Theme};
    ///
    /// let accent = Color::hex(0x16a34a);
    /// let light = Theme::light().with_accent(accent);
    /// let dark = Theme::dark().with_accent(accent);
    /// let options = Options::new("Notes").themes(light, dark);
    /// assert!(options.themes.1.is_dark());
    /// ```
    #[must_use]
    pub fn themes(mut self, light: Theme, dark: Theme) -> Options {
        self.themes = (light, dark);
        self
    }

    /// Sets the [`Keymap`]. Only the main window's is used.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Keymap, Options};
    ///
    /// fui::actions! {
    ///     enum Command {
    ///         Save = "save",
    ///     }
    /// }
    ///
    /// let options = Options::new("Notes").keymap(Keymap::new().bind("mod-s", Command::Save));
    /// assert_eq!(options.keymap.keys(Command::Save).count(), 1);
    /// ```
    #[must_use]
    pub fn keymap(mut self, keymap: Keymap) -> Options {
        self.keymap = keymap;
        self
    }

    /// Sets the built-in [`Locale`] text.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Locale, Options};
    ///
    /// let options = Options::new("笔记").locale(Locale::zh_cn());
    /// assert_eq!(options.locale.ok, "确定");
    /// ```
    #[must_use]
    pub fn locale(mut self, locale: Locale) -> Options {
        self.locale = locale;
        self
    }

    /// Sets the interface zoom factor (1.0 for none), shared by all windows: from 0.5 to 3, as the
    /// text size is, and 1 when not finite. Change it later with
    /// [`Ui::set_zoom`](crate::Ui::set_zoom).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Editor").zoom(1.25);
    /// assert_eq!(options.zoom, 1.25);
    /// ```
    #[must_use]
    pub fn zoom(mut self, zoom: f32) -> Options {
        self.zoom = crate::context::zoom_within(zoom);
        self
    }
}
