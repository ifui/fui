//! 条件样式与阴影外溢判断。

use super::*;

impl Style {
    /// Applies `f` when `condition` is true.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let selected = true;
    /// let style = Style::row().when(selected, |s| s.p(4));
    /// assert_eq!(style.padding.left, 4.0);
    /// ```
    pub fn when(self, condition: bool, f: impl FnOnce(Style) -> Style) -> Style {
        if condition { f(self) } else { self }
    }

    /// Applies `f` if there is a value.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let width: Option<f32> = Some(200.0);
    /// let style = Style::column().when_some(width, |s, w| s.w(w));
    /// assert_eq!(style.width, fui::Sizing::Fixed(200.0));
    /// ```
    pub fn when_some<T>(self, value: Option<T>, f: impl FnOnce(Style, T) -> Style) -> Style {
        match value {
            Some(v) => f(self, v),
            None => self,
        }
    }

    /// Whether an outer decoration prevents treating this box as a plain fill.
    pub(crate) fn has_outset(&self) -> bool {
        self.ring.is_some_and(|(w, _)| w > 0.0) || self.visible_shadow().is_some()
    }

    /// Returns the shadow only if it can paint outside the box.
    pub(crate) fn visible_shadow(&self) -> Option<BoxShadow> {
        self.outer_shadow().filter(|s| {
            s.color.a > 0.0 && (s.blur > 0.0 || s.offset != (0.0, 0.0) || s.spread > 0.0)
        })
    }

    /// Keeps transparent ends so they can take part in style transitions.
    pub(crate) fn outer_shadow(&self) -> Option<BoxShadow> {
        let s = self.shadow?;
        let offset = (self.shadow_offset_x, s.offset);
        let spread = self.shadow_spread;
        (s.blur >= 0.0 && [s.blur, offset.0, offset.1, spread].into_iter().all(f32::is_finite))
            .then_some(BoxShadow {
                blur: s.blur,
                offset,
                spread,
                color: s.color,
            })
    }
}
