//! 对齐、间距分布与弹性换行。

use super::*;

impl Style {
    /// Sets each side's padding.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// use fui::Edges;
    ///
    /// let style = Style::column().padding(Edges {
    ///     top: 24.0,
    ///     ..Edges::xy(16, 8)
    /// });
    /// assert_eq!((style.padding.top, style.padding.bottom), (24.0, 8.0));
    /// ```
    pub fn padding(mut self, padding: Edges) -> Style {
        self.padding = padding;
        self
    }

    /// Sets the spacing between children and between wrapped lines.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().gap(12).gap, 12.0);
    /// ```
    pub fn gap(mut self, gap: impl Length) -> Style {
        self.gap = gap.px();
        self
    }

    /// Places children at the start (default).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().justify_start().main, fui::Align::Start);
    /// ```
    pub fn justify_start(mut self) -> Style {
        self.main = Align::Start;
        self
    }

    /// Centers children along the layout direction.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().justify_center().main, fui::Align::Center);
    /// ```
    pub fn justify_center(mut self) -> Style {
        self.main = Align::Center;
        self
    }

    /// Places children at the end.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().justify_end().main, fui::Align::End);
    /// ```
    pub fn justify_end(mut self) -> Style {
        self.main = Align::End;
        self
    }

    /// Spreads free space between children ([`Align::Between`]).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().justify_between().main, fui::Align::Between);
    /// ```
    pub fn justify_between(mut self) -> Style {
        self.main = Align::Between;
        self
    }

    /// Spreads free space around children ([`Align::Around`]).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().justify_around().main, fui::Align::Around);
    /// ```
    pub fn justify_around(mut self) -> Style {
        self.main = Align::Around;
        self
    }

    /// Spreads free space evenly ([`Align::Evenly`]).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().justify_evenly().main, fui::Align::Evenly);
    /// ```
    pub fn justify_evenly(mut self) -> Style {
        self.main = Align::Evenly;
        self
    }

    /// Aligns text baselines in a row ([`Align::Baseline`]).
    ///
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().items_baseline().cross, fui::Align::Baseline);
    /// ```
    pub fn items_baseline(mut self) -> Style {
        self.cross = Align::Baseline;
        self
    }

    /// Aligns itself to the start across the layout (top in a stack).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Align, Style};
    ///
    /// assert_eq!(Style::row().self_start().align_self, Some(Align::Start));
    /// ```
    pub fn self_start(mut self) -> Style {
        self.align_self = Some(Align::Start);
        self
    }

    /// Centers itself across the layout (vertically in a stack).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Align, Style};
    ///
    /// assert_eq!(Style::row().self_center().align_self, Some(Align::Center));
    /// ```
    pub fn self_center(mut self) -> Style {
        self.align_self = Some(Align::Center);
        self
    }

    /// Aligns itself to the end across the layout (bottom in a stack).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Align, Style};
    ///
    /// assert_eq!(Style::row().self_end().align_self, Some(Align::End));
    /// ```
    pub fn self_end(mut self) -> Style {
        self.align_self = Some(Align::End);
        self
    }

    /// Stretches itself across the layout (vertically in a stack) if its size there is not fixed.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Align, Style};
    ///
    /// assert_eq!(Style::row().self_stretch().align_self, Some(Align::Stretch));
    /// ```
    pub fn self_stretch(mut self) -> Style {
        self.align_self = Some(Align::Stretch);
        self
    }

    /// Aligns itself left in a stack. Ignored elsewhere.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Align, Style};
    ///
    /// assert_eq!(Style::row().justify_self_start().justify_self, Some(Align::Start));
    /// ```
    pub fn justify_self_start(mut self) -> Style {
        self.justify_self = Some(Align::Start);
        self
    }

    /// Centers itself horizontally in a stack. Ignored elsewhere.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Align, Style};
    ///
    /// assert_eq!(Style::row().justify_self_center().justify_self, Some(Align::Center));
    /// ```
    pub fn justify_self_center(mut self) -> Style {
        self.justify_self = Some(Align::Center);
        self
    }

    /// Aligns itself right in a stack. Ignored elsewhere.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Align, Style};
    ///
    /// assert_eq!(Style::row().justify_self_end().justify_self, Some(Align::End));
    /// ```
    pub fn justify_self_end(mut self) -> Style {
        self.justify_self = Some(Align::End);
        self
    }

    /// Sets the horizontal gap, overriding `gap`.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// // Tags 6 apart, lines 12 apart.
    /// let tags = Style::row().flex_wrap().gap_x(6).gap_y(12);
    /// assert_eq!((tags.gap_x, tags.gap_y), (Some(6.0), Some(12.0)));
    /// ```
    pub fn gap_x(mut self, gap: impl Length) -> Style {
        self.gap_x = Some(gap.px());
        self
    }

    /// Sets the vertical gap, overriding `gap`.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::grid_cols(2).gap(8).gap_y(16).gap_y, Some(16.0));
    /// ```
    pub fn gap_y(mut self, gap: impl Length) -> Style {
        self.gap_y = Some(gap.px());
        self
    }
}
