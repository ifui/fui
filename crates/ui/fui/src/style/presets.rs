//! 由主题驱动的组合样式预设：焦点环、表单边框、列表项与禁用淡化。

use crate::theme::Theme;

use super::Style;

/// Width of the focus ring, in logical pixels.
pub(crate) const FOCUS_RING: f32 = 3.0;

/// Horizontal padding of a row, in logical pixels.
pub(crate) const ITEM_PADDING: f32 = 8.0;

impl Style {
    /// Adds the theme's focus ring at strength `t` from 0 to 1, as every focusable widget shows
    /// it. The ring follows the corner radius, and goes inside the box where the window's edge or
    /// a scroll area's would cut it, as around a window button in a corner. Give it the strength
    /// from [`Response::focus_ring`](crate::Response::focus_ring), which fades in.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Style, Theme};
    ///
    /// let theme = Theme::light();
    /// let style = Style::row().rounded(theme.radius).focus_ring(&theme, 1.0);
    /// assert!(style.ring.is_some());
    /// assert!(Style::row().focus_ring(&theme, 0.0).ring.is_none());
    /// ```
    pub fn focus_ring(self, theme: &Theme, t: f32) -> Style {
        if t <= 0.0 {
            return self;
        }
        self.ring(FOCUS_RING, theme.ring.alpha(theme.ring.a * t))
    }

    /// The border and focus ring of a control that takes a value: the border strengthens under
    /// the pointer (`hover`) and turns to the accent with focus (`focus`), the ring shows at
    /// strength `ring`, and both are in the danger color when the value is `invalid`.
    pub(crate) fn field_frame(
        self,
        theme: &Theme,
        (hover, focus, ring): (f32, f32, f32),
        invalid: bool,
    ) -> Style {
        if !invalid {
            let border = theme.border.mix(theme.border_strong, hover).mix(theme.accent, focus);
            return self.border(1, border).focus_ring(theme, ring);
        }
        let style = self.border(1, theme.danger);
        match ring > 0.0 {
            true => style.ring(FOCUS_RING, theme.danger.alpha(theme.ring.a * ring)),
            false => style,
        }
    }

    /// A row as in a menu, list, tree, sidebar or accordion: the theme's row height, which grows
    /// with larger text, a small radius, and the muted fill at strength `lit` from 0 to 1, as
    /// under the pointer.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Style, Theme};
    ///
    /// let theme = Theme::light();
    /// let hovered = Style::item(&theme, 1.0);
    /// assert_eq!(hovered.min_height, theme.row_height);
    /// ```
    pub fn item(theme: &Theme, lit: f32) -> Style {
        Style::row()
            .w_fill()
            .min_h(theme.row_height)
            .gap(8)
            .px(ITEM_PADDING)
            .rounded(theme.radius_sm)
            .bg(theme.muted.alpha(lit))
    }

    /// Fades the subtree when `disabled`, as every disabled widget looks.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Style, Theme};
    ///
    /// let theme = Theme::light();
    /// assert_eq!(Style::row().dimmed(&theme, true).opacity, theme.disabled_opacity);
    /// ```
    pub fn dimmed(self, theme: &Theme, disabled: bool) -> Style {
        match disabled {
            true => self.opacity(theme.disabled_opacity),
            false => self,
        }
    }
}
