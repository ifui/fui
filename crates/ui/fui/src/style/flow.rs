//! 网格跨度、宽高比、主轴方向与换行。

use super::*;

impl Style {
    /// Sets the priority for keeping width when a row is too narrow.
    ///
    /// Only wrappable or truncatable content narrows, lowest priority first.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().layout_priority(1.0).layout_priority, 1.0);
    /// ```
    pub fn layout_priority(mut self, priority: f32) -> Style {
        self.layout_priority = priority;
        self
    }

    /// Spans `columns` columns of its [grid](Style::grid_cols).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().col_span(2).col_span, 2);
    /// ```
    pub fn col_span(mut self, columns: u32) -> Style {
        self.col_span = columns.max(1);
        self
    }

    /// Shifts the element right and down, or back with negative values. Nothing else moves.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().offset(4, -4).offset, (4.0, -4.0));
    /// ```
    pub fn offset(mut self, x: impl Length, y: impl Length) -> Style {
        self.offset = (x.px(), y.px());
        self
    }

    /// Sets the width to height ratio.
    ///
    /// Applies to a content-sized side, given a width or a fixed height. A ratio that is not
    /// positive is ignored.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// // A 16:9 area as wide as its container.
    /// let video = Style::column().w_fill().aspect_ratio(16.0 / 9.0);
    /// assert_eq!(video.aspect_ratio, Some(16.0 / 9.0));
    /// ```
    pub fn aspect_ratio(mut self, ratio: f32) -> Style {
        self.aspect_ratio = Some(ratio);
        self
    }

    /// Aligns children to the start across the layout (default for columns).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().items_start().cross, fui::Align::Start);
    /// ```
    pub fn items_start(mut self) -> Style {
        self.cross = Align::Start;
        self
    }

    /// Centers children across the layout (default for rows).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().items_center().cross, fui::Align::Center);
    /// ```
    pub fn items_center(mut self) -> Style {
        self.cross = Align::Center;
        self
    }

    /// Aligns children to the end across the layout.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().items_end().cross, fui::Align::End);
    /// ```
    pub fn items_end(mut self) -> Style {
        self.cross = Align::End;
        self
    }

    /// Stretches children across the layout unless their size there is fixed.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().items_stretch().cross, fui::Align::Stretch);
    /// ```
    pub fn items_stretch(mut self) -> Style {
        self.cross = Align::Stretch;
        self
    }

    /// Centers children both ways.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let style = Style::column().center();
    /// assert_eq!((style.main, style.cross), (fui::Align::Center, fui::Align::Center));
    /// ```
    pub fn center(self) -> Style {
        self.justify_center().items_center()
    }

    /// Lays out horizontally.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().flex_row().direction, fui::Direction::Row);
    /// ```
    pub fn flex_row(mut self) -> Style {
        self.direction = Direction::Row;
        self
    }

    /// Lays out vertically.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().flex_col().direction, fui::Direction::Column);
    /// ```
    pub fn flex_col(mut self) -> Style {
        self.direction = Direction::Column;
        self
    }

    /// Wraps a full row.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert!(Style::row().flex_wrap().wrap);
    /// ```
    pub fn flex_wrap(mut self) -> Style {
        self.wrap = true;
        self
    }
}
