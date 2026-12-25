//! 字号、文本缩放、字体度量与行高换算。

use crate::style::Length;

use super::Theme;

impl Theme {
    /// Sets the body font size and scales the other font sizes in proportion, to whole pixels.
    /// Control and row heights are made for text up to 14 px: they grow with larger text and stay
    /// with smaller, so `with_font_size(13)` gives the same controls on every platform.
    ///
    /// `size` is at a text scale of 1: a theme with a larger [`text_scale`](Theme::text_scale),
    /// such as [`Ui::theme`](crate::Ui::theme) when the system's text is larger, keeps it.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Theme;
    ///
    /// let large = Theme::light().with_font_size(16.0);
    /// assert_eq!(large.font_size, 16.0);
    /// assert!(large.font_size_heading > Theme::light().font_size_heading);
    /// assert!(large.control_height > Theme::light().control_height);
    ///
    /// // The macOS scale, on any platform.
    /// let small = Theme::light().with_font_size(13);
    /// let sizes = (small.font_size_sm, small.font_size_heading, small.font_size_title);
    /// assert_eq!(sizes, (11.0, 17.0, 22.0));
    /// assert_eq!(small.control_height, 32.0);
    /// ```
    #[must_use]
    pub fn with_font_size(self, size: impl Length) -> Theme {
        let size = size.px();
        let base = self.with_text_scale(1.0);
        let ratio = size / base.font_size;
        let grow = size.max(HEIGHTS_FOR) / base.font_size.max(HEIGHTS_FOR);
        let theme = Theme {
            font_size: size,
            font_size_sm: (base.font_size_sm * ratio).round(),
            font_size_heading: (base.font_size_heading * ratio).round(),
            font_size_title: (base.font_size_title * ratio).round(),
            ..base.with_heights(|h| even(h * grow))
        };
        theme.with_text_scale(self.text_scale)
    }

    /// Scales text as a system's text size setting does: by `scale`, from 0.5 to 3, where 1 gives
    /// the sizes of [`Theme::light`] and [`Theme::with_font_size`].
    ///
    /// Body text and smaller sizes scale in proportion, and larger sizes grow by as many pixels as
    /// body text, so that headings grow less, as on Windows and Android. Control and row heights
    /// grow by as many pixels too, so that controls keep their padding, and do not shrink with
    /// smaller text; spacing and radii stay.
    ///
    /// The scale replaces the theme's [`text_scale`](Theme::text_scale) rather than adding to
    /// it, so a theme taken from [`Ui::theme`](crate::Ui::theme), which includes the system's
    /// text size, is not scaled twice. A window applies [`TextScale`](crate::TextScale) to its
    /// themes with this.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Theme;
    ///
    /// let theme = Theme::light().with_font_size(14).with_text_scale(1.5);
    /// assert_eq!(theme.font_size, 21.0);
    /// // A heading grows by as much as body text, 7 px.
    /// assert_eq!(theme.font_size_heading, 25.0);
    /// // Controls too, to an even height.
    /// assert_eq!(theme.control_height, 40.0);
    /// assert_eq!(theme.spacing, Theme::light().spacing);
    /// // Scaling again replaces the scale.
    /// assert_eq!(theme.with_text_scale(1.0), Theme::light().with_font_size(14));
    /// ```
    #[must_use]
    pub fn with_text_scale(self, scale: f32) -> Theme {
        let scale = match scale.is_finite() {
            true => scale.clamp(TEXT_SCALES.0, TEXT_SCALES.1),
            false => 1.0,
        };
        match scale == self.text_scale {
            true => self,
            // Back to 1, then on to `scale`, so that scales never compound.
            false => self.unscaled().scaled(scale),
        }
    }

    /// The theme, at a text scale of 1, at `scale`.
    fn scaled(self, scale: f32) -> Theme {
        if scale == 1.0 {
            return self;
        }
        let (base, body) = (self.font_size, snap(self.font_size * scale, 1024.0));
        let size = |v: f32| scale_size(v, (base, body), scale);
        let more = taller_by(base, body);
        Theme {
            font_size: body,
            font_size_sm: size(self.font_size_sm),
            font_size_heading: size(self.font_size_heading),
            font_size_title: size(self.font_size_title),
            text_scale: scale,
            ..self.with_heights(|h| match more == 0.0 {
                true => h,
                false => even(h + more),
            })
        }
    }

    /// The theme at a text scale of 1, undoing [`Theme::scaled`].
    fn unscaled(self) -> Theme {
        let scale = self.text_scale;
        if scale == 1.0 {
            return self;
        }
        let (body, base) = (self.font_size, self.base_font_size());
        let size = |v: f32| match v <= body {
            true => snap(v / scale, 64.0),
            false => snap(v - (body - base), 64.0),
        };
        Theme {
            font_size: base,
            font_size_sm: size(self.font_size_sm),
            font_size_heading: size(self.font_size_heading),
            font_size_title: size(self.font_size_title),
            text_scale: 1.0,
            ..self.with_heights(|h| self.base_height(h))
        }
    }

    /// The body text size at a text scale of 1. Coarser than the scaled sizes, so that their
    /// rounding comes back out.
    fn base_font_size(&self) -> f32 {
        snap(self.font_size / self.text_scale, 64.0)
    }

    /// The control or row height at a text scale of 1 that grew to `height`.
    fn base_height(&self, height: f32) -> f32 {
        let more = taller_by(self.base_font_size(), self.font_size);
        if more == 0.0 {
            return height;
        }
        // Scaled heights are even: take the even height that grows to them, as heights at 1 are.
        let below = ((height - more) / 2.0).floor() * 2.0;
        [below, below + 2.0]
            .into_iter()
            .find(|&base| even(base + more) == height)
            .unwrap_or(snap(height - more, 64.0))
    }

    /// The control and row heights mapped by `f`.
    pub(super) fn with_heights(self, f: impl Fn(f32) -> f32) -> Theme {
        Theme {
            control_height_sm: f(self.control_height_sm),
            control_height: f(self.control_height),
            control_height_lg: f(self.control_height_lg),
            row_height: f(self.row_height),
            ..self
        }
    }

    /// Returns `size`, a font size at a text scale of 1, at the theme's
    /// [`text_scale`](Theme::text_scale), as [`Theme::with_text_scale`] scales the theme's own
    /// sizes. Text sizes set on text and containers go through it; text drawn on a canvas can too.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Theme;
    ///
    /// let theme = Theme::light().with_font_size(14).with_text_scale(1.5);
    /// // Smaller than body text: in proportion.
    /// assert_eq!(theme.text_size(12), 18.0);
    /// // Larger: by as much as body text grew.
    /// assert_eq!(theme.text_size(20), 27.0);
    /// assert_eq!(Theme::light().text_size(20), 20.0);
    /// ```
    pub fn text_size(&self, size: impl Length) -> f32 {
        let (size, scale) = (size.px(), self.text_scale);
        if scale == 1.0 {
            return size;
        }
        scale_size(size, (self.base_font_size(), self.font_size), scale)
    }

    /// `height`, made for a line of text at a text scale of 1, grown as control heights grow.
    pub(crate) fn taller(&self, height: f32) -> f32 {
        match self.text_scale == 1.0 {
            true => height,
            false => even(height + taller_by(self.base_font_size(), self.font_size)),
        }
    }

    /// `height`, made for rows at a text scale of 1, grown as rows grow, so that as many fit.
    pub(crate) fn taller_rows(&self, height: f32) -> f32 {
        match self.text_scale == 1.0 {
            true => height,
            false => even(height * self.row_height / self.base_height(self.row_height)),
        }
    }

    /// The theme for content on a tooltip: its grays lie between the tooltip's two colors, so
    /// that muted text, key caps and separators show on it as they do on the window.
    pub(crate) fn on_tooltip(&self) -> Theme {
        let (surface, text) = (self.tooltip, self.tooltip_foreground);
        Theme {
            background: surface,
            foreground: text,
            muted: surface.mix(text, 0.1),
            muted_foreground: surface.mix(text, 0.6),
            border: surface.mix(text, 0.15),
            ..*self
        }
    }

    /// `width`, made for lines of text at a text scale of 1, grown with the text, so that a line
    /// holds as much.
    pub(crate) fn wider(&self, width: f32) -> f32 {
        match self.text_scale == 1.0 {
            true => width,
            false => even(width * self.font_size / self.base_font_size()),
        }
    }
}

/// Body, note, heading and title sizes: the platform's own on macOS, a size larger elsewhere,
/// where Windows and GNOME set body text at about 14 px.
pub(super) const TYPE_SCALE: [f32; 4] = if cfg!(target_os = "macos") {
    [13.0, 11.0, 17.0, 22.0]
} else {
    [14.0, 12.0, 18.0, 24.0]
};

/// Body text size the control and row heights are made for.
const HEIGHTS_FOR: f32 = 14.0;

/// The smallest and largest text scales: GNOME's range, which covers those of Windows (1–2.25)
/// and Android (0.85–2).
pub(crate) const TEXT_SCALES: (f32, f32) = (0.5, 3.0);

/// The font size `size`, at a text scale of 1, at `scale`, where body text goes from `body.0` to
/// `body.1`: smaller sizes in proportion, larger ones by as many pixels as body text.
fn scale_size(size: f32, body: (f32, f32), scale: f32) -> f32 {
    match size <= body.0 {
        true => snap(size * scale, 1024.0),
        false => snap(size + (body.1 - body.0), 1024.0),
    }
}

/// How many pixels control heights grow when body text goes from `base` to `body`: as many as the
/// text, beyond the 14 px they are made for. Smaller text keeps them, and the controls as easy to
/// hit.
fn taller_by(base: f32, body: f32) -> f32 {
    (body.max(HEIGHTS_FOR) - base.max(HEIGHTS_FOR)).max(0.0)
}

/// `v` rounded to `1 / steps` of a pixel, so that sizes scaled and scaled back are exact.
fn snap(v: f32, steps: f32) -> f32 {
    (v * steps).round() / steps
}

/// Even control heights keep centered text off half pixels.
pub(super) fn even(v: f32) -> f32 {
    (v / 2.0).round() * 2.0
}
