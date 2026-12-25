//! 明暗主题配色、动效开关、灰度基底、颜色混合与强调色推导。

use fui_render::Color;

use super::Theme;
use super::color::{BaseColor, contrast, luminance};
use super::typography::TYPE_SCALE;
use crate::motion::{MotionEffect, MotionEffects};

impl Theme {
    /// Returns the light theme. Its font sizes follow the platform; see
    /// [`font_size`](Theme::font_size).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Theme;
    ///
    /// let theme = Theme::light();
    /// assert!(!theme.is_dark());
    /// ```
    pub fn light() -> Theme {
        Theme {
            background: Color::hex(0xffffff),
            foreground: Color::hex(0x18181b),
            surface: Color::hex(0xffffff),
            muted: Color::hex(0xf4f4f5),
            muted_foreground: Color::hex(0x6d6d76),
            border: Color::hex(0xe4e4e7),
            border_strong: Color::hex(0xc4c4cc),
            accent: Color::hex(0x2563eb),
            accent_hover: Color::hex(0x1d4ed8),
            accent_active: Color::hex(0x1e40af),
            accent_foreground: Color::hex(0xffffff),
            secondary: Color::hex(0xe9e9eb),
            secondary_foreground: Color::hex(0x18181b),
            danger: Color::hex(0xdc2626),
            danger_hover: Color::hex(0xb91c1c),
            danger_active: Color::hex(0x991b1b),
            danger_foreground: Color::hex(0xffffff),
            success: Color::hex(0x16a34a),
            success_foreground: Color::hex(0x052e16),
            warning: Color::hex(0xd97706),
            warning_foreground: Color::hex(0x451a03),
            ring: Color::hex(0x2563eb).alpha(0.28),
            shadow: Color::hex(0x000000).alpha(0.07),
            scrim: Color::hex(0x000000).alpha(0.32),
            tooltip: Color::hex(0x18181b),
            tooltip_foreground: Color::hex(0xfafafa),
            selection: Color::hex(0x2563eb).alpha(0.22),
            ..Theme::sizes()
        }
    }

    /// Returns the dark theme. Its font sizes follow the platform, as in [`Theme::light`].
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Theme;
    ///
    /// let theme = Theme::dark();
    /// assert!(theme.is_dark());
    /// ```
    pub fn dark() -> Theme {
        Theme {
            background: Color::hex(0x18181b),
            foreground: Color::hex(0xf4f4f5),
            surface: Color::hex(0x1f1f23),
            muted: Color::hex(0x27272a),
            muted_foreground: Color::hex(0xa1a1aa),
            border: Color::hex(0x2e2e33),
            border_strong: Color::hex(0x46464e),
            accent: Color::hex(0x3b82f6),
            accent_hover: Color::hex(0x5b95f7),
            accent_active: Color::hex(0x2563eb),
            accent_foreground: Color::hex(0x000000),
            secondary: Color::hex(0x333337),
            secondary_foreground: Color::hex(0xf4f4f5),
            danger: Color::hex(0xef4444),
            danger_hover: Color::hex(0xf26363),
            danger_active: Color::hex(0xdc2626),
            danger_foreground: Color::hex(0x000000),
            success: Color::hex(0x22c55e),
            success_foreground: Color::hex(0x052e16),
            warning: Color::hex(0xf59e0b),
            warning_foreground: Color::hex(0x451a03),
            ring: Color::hex(0x3b82f6).alpha(0.4),
            shadow: Color::hex(0x000000).alpha(0.35),
            scrim: Color::hex(0x000000).alpha(0.6),
            tooltip: Color::hex(0xf4f4f5),
            tooltip_foreground: Color::hex(0x18181b),
            selection: Color::hex(0x3b82f6).alpha(0.38),
            ..Theme::sizes()
        }
    }

    /// Sizes shared by both themes.
    fn sizes() -> Theme {
        let none = Color::hex(0);
        let [font_size, font_size_sm, font_size_heading, font_size_title] = TYPE_SCALE;
        Theme {
            background: none,
            foreground: none,
            surface: none,
            muted: none,
            muted_foreground: none,
            border: none,
            border_strong: none,
            accent: none,
            accent_hover: none,
            accent_active: none,
            accent_foreground: none,
            switch_thumb_off: Color::hex(0xffffff),
            secondary: none,
            secondary_foreground: none,
            danger: none,
            danger_hover: none,
            danger_active: none,
            danger_foreground: none,
            success: none,
            success_foreground: none,
            warning: none,
            warning_foreground: none,
            ring: none,
            shadow: none,
            scrim: none,
            tooltip: none,
            tooltip_foreground: none,
            selection: none,
            font_size,
            font_size_sm,
            font_size_heading,
            font_size_title,
            text_scale: 1.0,
            radius_sm: 4.0,
            radius: 6.0,
            radius_lg: 10.0,
            control_height_sm: 24.0,
            control_height: 32.0,
            control_height_lg: 40.0,
            row_height: 28.0,
            spacing: 8.0,
            motion: 0.12,
            motion_effects: MotionEffects::all(),
            disabled_opacity: 0.5,
        }
    }

    /// Returns whether the background luminance is below one half.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Rect;
    /// # fui::doctest::show(move |ui| {
    /// let dark = ui.theme().is_dark();
    /// ui.canvas(16, 16).paint(|p| {
    ///     let color = if dark { p.theme().foreground } else { p.theme().muted_foreground };
    ///     p.rounded(Rect::new(0.0, 0.0, 16.0, 16.0), 8.0, color);
    /// });
    /// # });
    /// ```
    pub fn is_dark(&self) -> bool {
        luminance(self.background) < 0.5
    }

    /// Whether the built-in motion `effect` plays: false when [`motion`](Self::motion) is 0 or
    /// the effect is turned off. Custom controls can follow it to match the built-in ones.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{MotionEffect, Theme};
    ///
    /// let theme = Theme::light().with_motion_effect(MotionEffect::Scroll, false);
    /// assert!(!theme.motion_enabled(MotionEffect::Scroll));
    /// assert!(theme.motion_enabled(MotionEffect::Feedback));
    /// assert!(!Theme { motion: 0.0, ..theme }.motion_enabled(MotionEffect::Feedback));
    /// ```
    pub fn motion_enabled(&self, effect: MotionEffect) -> bool {
        self.motion > 0.0 && self.motion_effects.enabled(effect)
    }

    /// Turns the built-in motion `effect` on or off, keeping the others. The theme's
    /// [`motion`](Self::motion) duration still turns all of them off when it is 0; setting it back
    /// restores these preferences.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{MotionEffect, Theme};
    ///
    /// let theme = Theme::light().with_motion_effect(MotionEffect::Scroll, false);
    /// assert!(!theme.motion_enabled(MotionEffect::Scroll));
    /// assert!(theme.motion_enabled(MotionEffect::Feedback));
    /// ```
    #[must_use]
    pub fn with_motion_effect(self, effect: MotionEffect, on: bool) -> Theme {
        let mut motion_effects = self.motion_effects;
        match effect {
            MotionEffect::Scroll => motion_effects.scroll = on,
            MotionEffect::Reorder => motion_effects.reorder = on,
            MotionEffect::Popup => motion_effects.popup = on,
            MotionEffect::Feedback => motion_effects.feedback = on,
        }
        Theme {
            motion_effects,
            ..self
        }
    }

    /// Sets which built-in motion effects play. The theme's [`motion`](Self::motion) duration
    /// still turns all of them off when it is 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{MotionEffect, MotionEffects, Theme};
    ///
    /// let effects = MotionEffects {
    ///     scroll: false,
    ///     ..MotionEffects::all()
    /// };
    /// let theme = Theme::light().with_motion_effects(effects);
    /// assert!(!theme.motion_enabled(MotionEffect::Scroll));
    /// assert!(theme.motion_enabled(MotionEffect::Reorder));
    /// ```
    #[must_use]
    pub fn with_motion_effects(self, motion_effects: MotionEffects) -> Theme {
        Theme {
            motion_effects,
            ..self
        }
    }

    /// Sets the grays: backgrounds, text, borders and muted fills, from one of the Tailwind gray
    /// families. A dark theme takes the family's dark grays. The accent and the danger, success
    /// and warning colors stay as they are; [`with_accent`](Self::with_accent) sets the accent.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{BaseColor, Color, Theme};
    ///
    /// let slate = Theme::light().with_base_color(BaseColor::Slate);
    /// assert_eq!(slate.foreground, Color::hex(0x0f172a));
    /// // The default themes are zinc.
    /// assert_eq!(Theme::dark().with_base_color(BaseColor::Zinc), Theme::dark());
    /// ```
    #[must_use]
    pub fn with_base_color(self, base: BaseColor) -> Theme {
        let hex = Color::hex;
        if self.is_dark() {
            let [
                background,
                foreground,
                surface,
                muted,
                muted_foreground,
                border,
                strong,
                secondary,
            ] = base.dark().map(hex);
            Theme {
                background,
                foreground,
                surface,
                muted,
                muted_foreground,
                border,
                border_strong: strong,
                secondary,
                secondary_foreground: foreground,
                tooltip: foreground,
                tooltip_foreground: background,
                ..self
            }
        } else {
            let [
                foreground,
                muted,
                muted_foreground,
                border,
                strong,
                secondary,
                lightest,
            ] = base.light().map(hex);
            Theme {
                background: hex(0xffffff),
                foreground,
                surface: hex(0xffffff),
                muted,
                muted_foreground,
                border,
                border_strong: strong,
                secondary,
                secondary_foreground: foreground,
                tooltip: foreground,
                tooltip_foreground: lightest,
                ..self
            }
        }
    }

    /// The colors of `self` moved `t` of the way (0–1) towards those of `to`; everything else is
    /// `to`'s. For fading from one theme to another.
    pub(crate) fn blend(&self, to: &Theme, t: f32) -> Theme {
        let mix = |from: Color, to: Color| from.mix(to, t);
        Theme {
            background: mix(self.background, to.background),
            foreground: mix(self.foreground, to.foreground),
            surface: mix(self.surface, to.surface),
            muted: mix(self.muted, to.muted),
            muted_foreground: mix(self.muted_foreground, to.muted_foreground),
            border: mix(self.border, to.border),
            border_strong: mix(self.border_strong, to.border_strong),
            accent: mix(self.accent, to.accent),
            accent_hover: mix(self.accent_hover, to.accent_hover),
            accent_active: mix(self.accent_active, to.accent_active),
            accent_foreground: mix(self.accent_foreground, to.accent_foreground),
            switch_thumb_off: mix(self.switch_thumb_off, to.switch_thumb_off),
            secondary: mix(self.secondary, to.secondary),
            secondary_foreground: mix(self.secondary_foreground, to.secondary_foreground),
            danger: mix(self.danger, to.danger),
            danger_hover: mix(self.danger_hover, to.danger_hover),
            danger_active: mix(self.danger_active, to.danger_active),
            danger_foreground: mix(self.danger_foreground, to.danger_foreground),
            success: mix(self.success, to.success),
            success_foreground: mix(self.success_foreground, to.success_foreground),
            warning: mix(self.warning, to.warning),
            warning_foreground: mix(self.warning_foreground, to.warning_foreground),
            ring: mix(self.ring, to.ring),
            shadow: mix(self.shadow, to.shadow),
            scrim: mix(self.scrim, to.scrim),
            tooltip: mix(self.tooltip, to.tooltip),
            tooltip_foreground: mix(self.tooltip_foreground, to.tooltip_foreground),
            selection: mix(self.selection, to.selection),
            ..*to
        }
    }

    /// Sets the accent and derives its states, ring and selection, and the color of text on it:
    /// white or black, whichever reads better, so that it reaches the 4.5:1 contrast of WCAG.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Color, Theme};
    ///
    /// let green = Theme::light().with_accent(Color::hex(0x16a34a));
    /// assert_eq!(green.accent, Color::hex(0x16a34a));
    /// assert_eq!(green.accent_foreground, Color::hex(0x000000));
    /// assert_ne!(green.accent_hover, green.accent);
    /// ```
    #[must_use]
    pub fn with_accent(self, accent: Color) -> Theme {
        let (white, black) = (Color::hex(0xffffff), Color::hex(0x000000));
        let (hover, active) = if self.is_dark() {
            (accent.mix(white, 0.16), accent.mix(black, 0.16))
        } else {
            (accent.mix(black, 0.14), accent.mix(black, 0.28))
        };
        let accent_foreground = if contrast(accent, white) >= contrast(accent, black) {
            white
        } else {
            black
        };
        Theme {
            accent,
            accent_hover: hover,
            accent_active: active,
            accent_foreground,
            ring: accent.alpha(self.ring.a),
            selection: accent.alpha(self.selection.a),
            ..self
        }
    }
}
