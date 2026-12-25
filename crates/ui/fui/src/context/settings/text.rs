//! 文字缩放、抗锯齿、系统明暗与主题渐变解析。

use fui_render::TextAntialias;

use super::super::Context;
use crate::app::Appearance;
use crate::motion::MotionEffect;

impl Context {
    /// Sets how text is antialiased. A window follows the system until this is called.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, TextAntialias, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// // Grayscale whatever the system's settings.
    /// ctx.set_text_antialias(TextAntialias::Grayscale);
    /// ```
    pub fn set_text_antialias(&mut self, antialias: TextAntialias) {
        self.text_antialias = Some(antialias);
    }

    /// Sets whether the system currently uses a dark appearance.
    ///
    /// It applies when the appearance follows the system.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Appearance, Context, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.set_themes(Theme::light(), Theme::dark());
    /// ctx.set_system_dark(true);
    /// assert!(ctx.theme().is_dark());
    /// // A fixed light appearance does not follow the system.
    /// ctx.set_appearance(Appearance::Light);
    /// assert!(!ctx.theme().is_dark());
    /// ```
    pub fn set_system_dark(&mut self, dark: bool) {
        self.system_dark = dark;
        self.resolve_theme();
    }

    /// A change during a build triggers another pass.
    pub(crate) fn resolve_theme(&mut self) {
        let dark = match self.appearance {
            Appearance::System => self.system_dark,
            Appearance::Light => false,
            Appearance::Dark => true,
        };
        let theme = self.themes[usize::from(dark)].with_text_scale(self.text_scale_now());
        // Within a scoped theme, the app's theme waits for the scope to end.
        let shown = self.app_theme.unwrap_or(self.theme);
        // Already there, or on the way.
        let heading = self.theme_fade.map_or(shown, |(_, to, _)| to);
        if theme == heading {
            return;
        }
        self.settle = true;
        // Once something is on screen, colors fade from what it shows; sizes change at once.
        let recolored = theme.blend(&shown, 0.0) != shown;
        let fades = theme.motion_enabled(MotionEffect::Feedback)
            && self.paint.painted_with.is_some()
            && recolored;
        self.theme_fade = fades.then_some((shown, theme, 0.0));
        let next = if fades {
            shown.blend(&theme, 0.0)
        } else {
            theme
        };
        match &mut self.app_theme {
            Some(app) => *app = next,
            None => self.theme = next,
        }
    }

    /// Moves a theme fade on by the frame's time, over twice the theme's motion.
    pub(crate) fn fade_theme(&mut self) {
        let Some((from, to, done)) = &mut self.theme_fade else {
            return;
        };
        *done += self.dt / (2.0 * to.motion);
        if *done >= 1.0 || !to.motion_enabled(MotionEffect::Feedback) {
            self.theme = *to;
            self.theme_fade = None;
        } else {
            // Fast at first, settling at the end, as other transitions.
            let eased = 1.0 - (1.0 - *done) * (1.0 - *done);
            self.theme = from.blend(to, eased);
        }
    }
}
