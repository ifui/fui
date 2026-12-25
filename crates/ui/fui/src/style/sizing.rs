//! 尺寸约束：宽高、填充及最小/最大尺寸。

use super::*;

impl Style {
    /// Sets the width rule.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().w(240).width, fui::Sizing::Fixed(240.0));
    /// ```
    pub fn w(mut self, width: impl Into<Sizing>) -> Style {
        self.width = width.into();
        self
    }

    /// Sets the height rule.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().h(32).height, fui::Sizing::Fixed(32.0));
    /// ```
    pub fn h(mut self, height: impl Into<Sizing>) -> Style {
        self.height = height.into();
        self
    }

    /// Sets the width and height rules.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let style = Style::column().size(120, 80);
    /// assert_eq!(style.height, fui::Sizing::Fixed(80.0));
    /// ```
    pub fn size(mut self, width: impl Into<Sizing>, height: impl Into<Sizing>) -> Style {
        (self.width, self.height) = (width.into(), height.into());
        self
    }

    /// Takes the remaining width ([`Sizing::FILL`]).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().w_fill().width, fui::Sizing::FILL);
    /// ```
    pub fn w_fill(self) -> Style {
        self.w(Sizing::FILL)
    }

    /// Takes the remaining height.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().h_fill().height, fui::Sizing::FILL);
    /// ```
    pub fn h_fill(self) -> Style {
        self.h(Sizing::FILL)
    }

    /// Takes the remaining width and height.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let style = Style::column().fill();
    /// assert_eq!((style.width, style.height), (fui::Sizing::FILL, fui::Sizing::FILL));
    /// ```
    pub fn fill(self) -> Style {
        self.w_fill().h_fill()
    }

    /// Sets the minimum width, which overrides the width rule and content.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let style = Style::column().w_fill().min_w(200);
    /// assert_eq!(style.min_width, 200.0);
    /// ```
    pub fn min_w(mut self, size: impl Length) -> Style {
        self.min_width = size.px();
        self
    }

    /// Sets the maximum width, wrapping text to it. [`min_w`](Style::min_w) wins.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let bubble = Style::column().max_w(320);
    /// assert_eq!(bubble.max_width, 320.0);
    /// ```
    pub fn max_w(mut self, size: impl Length) -> Style {
        self.max_width = size.px();
        self
    }

    /// Sets the minimum height, which overrides the height rule and content.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().min_h(120).min_height, 120.0);
    /// ```
    pub fn min_h(mut self, size: impl Length) -> Style {
        self.min_height = size.px();
        self
    }

    /// Sets the maximum height. [`min_h`](Style::min_h) wins over it.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().max_h(400).max_height, 400.0);
    /// ```
    pub fn max_h(mut self, size: impl Length) -> Style {
        self.max_height = size.px();
        self
    }
}
