//! 布局入口：行列、网格与子项间距。

use super::*;

impl Style {
    /// Returns a row, its children centered vertically.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let style = Style::row();
    /// assert_eq!(style.cross, fui::Align::Center);
    /// ```
    pub fn row() -> Style {
        Style {
            direction: Direction::Row,
            cross: Align::Center,
            ..Style::default()
        }
    }

    /// Returns a [stack](Direction::Stack), aligned top left by default.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Direction, Style};
    ///
    /// let style = Style::stack().center();
    /// assert_eq!(style.direction, Direction::Stack);
    /// ```
    pub fn stack() -> Style {
        Style {
            direction: Direction::Stack,
            ..Style::default()
        }
    }

    /// Horizontal and vertical gaps.
    pub(crate) fn gaps(&self) -> (f32, f32) {
        (
            self.gap_x.unwrap_or(self.gap),
            self.gap_y.unwrap_or(self.gap),
        )
    }

    /// Gap along the layout direction.
    pub(crate) fn main_gap(&self) -> f32 {
        match self.direction {
            Direction::Row => self.gaps().0,
            Direction::Column => self.gaps().1,
            Direction::Stack => 0.0,
        }
    }

    /// Returns a full-width grid of `columns` equal columns, filled row by row.
    ///
    /// [`col_span`](Style::col_span) makes a child take several columns.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let style = Style::grid_cols(3).gap(8);
    /// assert_eq!((style.columns, style.wrap), (3, true));
    /// ```
    pub fn grid_cols(columns: u32) -> Style {
        Style {
            direction: Direction::Row,
            width: Sizing::FILL,
            wrap: true,
            columns: columns.max(1),
            ..Style::default()
        }
    }

    /// Returns a column, aligned top left.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().direction, fui::Direction::Column);
    /// ```
    pub fn column() -> Style {
        Style::default()
    }

    /// Returns a full-width grid of as many equal columns as fit, each at least `column_min` wide.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let style = Style::grid(160).gap(12);
    /// assert!(style.wrap);
    /// ```
    pub fn grid(column_min: impl Length) -> Style {
        Style {
            direction: Direction::Row,
            width: Sizing::FILL,
            wrap: true,
            column_min: column_min.px().max(1.0),
            ..Style::default()
        }
    }
}
