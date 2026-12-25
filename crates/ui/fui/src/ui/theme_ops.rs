//! 主题、外观、语言、缩放与文字抗锯齿设置。

use super::*;

impl<'a> Ui<'a> {
    /// Returns the current theme, scoped within [`Ui::with_theme`]. Read it before a setting chain,
    /// which borrows `ui`. Its sizes include the window's text size
    /// ([`TextScale`](crate::TextScale)), so a custom control sized from them matches the built-in
    /// ones.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// ui.row().p(8).bg(t.muted).rounded(t.radius).children(|ui| {
    ///     ui.text("Important").text_color(t.accent);
    /// });
    /// # });
    /// ```
    pub fn theme(&self) -> Theme {
        self.ctx.theme
    }

    /// Builds and paints what `f` adds with `theme`, while the rest of the window keeps the app's
    /// theme, which does not change. Derived from [`Ui::theme`], it follows appearance changes
    /// and theme transitions.
    ///
    /// `theme` is shown at the window's text size, as [`Theme::with_text_scale`] scales it. Sizes
    /// set with its methods, such as [`Theme::with_font_size`], follow the text size; sizes set as
    /// fields are taken as they are at the theme's [`text_scale`](Theme::text_scale).
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut query = String::new();
    /// # fui::doctest::show(move |ui| {
    /// // Lower controls and smaller text, at the window's text size.
    /// let compact = ui.theme().compact().with_font_size(12);
    /// ui.with_theme(compact, |ui| {
    ///     ui.text_input(&mut query).placeholder("Search");
    /// });
    /// # });
    /// ```
    pub fn with_theme<R>(&mut self, theme: Theme, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let ctx = &mut *self.ctx;
        let theme = theme.with_text_scale(ctx.text_scale_now());
        let start = ctx.tree.nodes.len() as u32;
        let scope = ctx.theme_scopes.len();
        ctx.theme_scopes.push(ThemeScope {
            nodes: start..start,
            theme,
            ink: Ink::of(&theme),
        });
        let outer = std::mem::replace(&mut ctx.theme, theme);
        let outermost = ctx.app_theme.is_none();
        if outermost {
            ctx.app_theme = Some(outer);
        }
        let result = f(self);
        let ctx = &mut *self.ctx;
        ctx.theme_scopes[scope].nodes.end = ctx.tree.nodes.len() as u32;
        // The app's theme may have been set within.
        ctx.theme = match outermost {
            true => ctx.app_theme.take().unwrap_or(outer),
            false => outer,
        };
        result
    }

    /// Sets both light and dark themes to `theme`, effective immediately.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Theme;
    /// # let mut size = 14.0;
    /// # fui::doctest::show(move |ui| {
    /// if ui.slider(&mut size, 12.0..=20.0).changed() {
    ///     ui.set_theme(Theme::light().with_font_size(size));
    /// }
    /// # });
    /// ```
    pub fn set_theme(&mut self, theme: Theme) {
        self.ctx.set_theme(theme);
    }

    /// Sets the light and dark themes, effective immediately.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Color, Theme};
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Green").clicked() {
    ///     let accent = Color::hex(0x16a34a);
    ///     ui.set_themes(
    ///         Theme::light().with_accent(accent),
    ///         Theme::dark().with_accent(accent),
    ///     );
    /// }
    /// # });
    /// ```
    pub fn set_themes(&mut self, light: Theme, dark: Theme) {
        self.ctx.set_themes(light, dark);
    }

    /// Sets light, dark or system appearance, effective immediately.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Appearance;
    /// # let mut appearance = Appearance::System;
    /// # fui::doctest::show(move |ui| {
    /// let options = [
    ///     (Appearance::System, "System"),
    ///     (Appearance::Light, "Light"),
    ///     (Appearance::Dark, "Dark"),
    /// ];
    /// if ui.select(&mut appearance, &options).changed() {
    ///     ui.set_appearance(appearance);
    /// }
    /// # });
    /// ```
    pub fn set_appearance(&mut self, appearance: Appearance) {
        self.ctx.set_appearance(appearance);
    }

    /// Sets the text size of every window, effective immediately: the system's, as by default, or
    /// a fixed scale.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::TextScale;
    /// # let mut scale = TextScale::System;
    /// # fui::doctest::show(move |ui| {
    /// let options = [
    ///     (TextScale::System, "System"),
    ///     (TextScale::Fixed(1.0), "Default"),
    ///     (TextScale::Fixed(1.25), "Large"),
    /// ];
    /// if ui.select(&mut scale, &options).changed() {
    ///     ui.set_text_scale(scale);
    /// }
    /// # });
    /// ```
    pub fn set_text_scale(&mut self, scale: TextScale) {
        self.ctx.set_text_scale(scale);
    }

    /// Sets how this window's text is antialiased, effective immediately. It follows the system
    /// until this is called.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{SubpixelOrder, TextAntialias};
    /// # let mut antialias = TextAntialias::System;
    /// # fui::doctest::show(move |ui| {
    /// let options = [
    ///     (TextAntialias::System, "System"),
    ///     (TextAntialias::Grayscale, "Grayscale"),
    ///     (TextAntialias::Subpixel(SubpixelOrder::Rgb), "Subpixel"),
    /// ];
    /// if ui.select(&mut antialias, &options).changed() {
    ///     ui.set_text_antialias(antialias);
    /// }
    /// # });
    /// ```
    pub fn set_text_antialias(&mut self, antialias: TextAntialias) {
        self.ctx.set_text_antialias(antialias);
    }

    /// Returns the framework's own text ([`Locale`](crate::Locale)).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let locale = ui.locale();
    /// ui.text(format_args!("Buttons: {} / {}", locale.ok, locale.cancel));
    /// # });
    /// ```
    pub fn locale(&self) -> crate::Locale {
        self.ctx.locale
    }

    /// Sets the framework's own text in every window, effective immediately.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Locale;
    /// # let mut chinese = false;
    /// # fui::doctest::show(move |ui| {
    /// if ui.switch(&mut chinese, "中文").changed() {
    ///     ui.set_locale(if chinese { Locale::zh_cn() } else { Locale::en() });
    /// }
    /// # });
    /// ```
    pub fn set_locale(&mut self, locale: crate::Locale) {
        self.ctx.set_locale(locale);
    }

    /// Returns the interface zoom factor (1.0 for none).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text(format_args!("Zoom: {:.0}%", ui.zoom() * 100.0));
    /// # });
    /// ```
    pub fn zoom(&self) -> f32 {
        self.ctx.zoom
    }

    /// Sets the interface zoom factor (1.0 for none) in every window, effective immediately.
    ///
    /// Scales everything drawn while keeping physical window size unchanged, so logical layout
    /// size shrinks or grows and glyphs re-rasterize sharply. From 0.5 to 3, as the text size is,
    /// and 1 when not finite.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Zoom In").clicked() {
    ///     ui.set_zoom((ui.zoom() + 0.1).min(2.0));
    /// }
    /// # });
    /// ```
    pub fn set_zoom(&mut self, zoom: f32) {
        self.ctx.set_zoom(zoom);
    }

    /// Switches the installed [translations](crate::i18n::Translations) to the language that
    /// best matches `tag`, and the framework's own text with them, in every window. Returns
    /// whether a language matched.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::i18n::Translations;
    /// use fui::t;
    ///
    /// Translations::new().add("en-US", "title = Notes").add("zh-CN", "title = 笔记").install();
    /// # fui::doctest::show(move |ui| {
    /// for tag in fui::i18n::languages() {
    ///     if ui.button(&tag).clicked() {
    ///         ui.set_language(&tag);
    ///     }
    /// }
    /// ui.heading(t!("title"));
    /// # });
    /// ```
    #[cfg(feature = "i18n")]
    pub fn set_language(&mut self, tag: &str) -> bool {
        let found = crate::i18n::set_language(tag);
        if let Some(locale) = crate::i18n::current_locale() {
            self.ctx.set_locale(locale);
        }
        found
    }
}
