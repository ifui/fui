//! 圆角与紧凑密度等主题尺度调整。

use crate::style::Length;

use super::Theme;
use super::typography::even;

impl Theme {
    /// Sets the control radius, scaling small and large radii with it. 0 gives square corners.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Theme;
    ///
    /// let soft = Theme::light().with_radius(9.0);
    /// assert_eq!((soft.radius_sm, soft.radius, soft.radius_lg), (6.0, 9.0, 15.0));
    /// let square = Theme::light().with_radius(0.0);
    /// assert_eq!(square.radius_lg, 0.0);
    /// ```
    #[must_use]
    pub fn with_radius(self, radius: impl Length) -> Theme {
        let radius = radius.px().max(0.0);
        Theme {
            radius_sm: (radius * 2.0 / 3.0).round(),
            radius,
            radius_lg: (radius * 5.0 / 3.0).round(),
            ..self
        }
    }

    /// Returns a denser variant: controls and rows about 1/8 lower, spacing 1/4 smaller, same
    /// fonts.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Theme;
    ///
    /// let dense = Theme::light().compact();
    /// assert_eq!((dense.control_height, dense.spacing), (28.0, 6.0));
    /// assert_eq!(dense.row_height, 24.0);
    /// assert_eq!(dense.font_size, Theme::light().font_size);
    /// ```
    #[must_use]
    pub fn compact(self) -> Theme {
        let base = self.with_text_scale(1.0);
        let dense = Theme {
            spacing: (self.spacing * 0.75).round(),
            ..base.with_heights(|h| even(h * 0.875))
        };
        dense.with_text_scale(self.text_scale)
    }
}
