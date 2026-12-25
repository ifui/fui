//! 内外边距与绝对定位偏移。

use super::*;

impl Style {
    /// Sets all padding.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().p(12).padding, fui::Edges::all(12));
    /// ```
    pub fn p(mut self, padding: impl Length) -> Style {
        self.padding = Edges::all(padding);
        self
    }

    /// Sets the horizontal padding.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let style = Style::row().px(16);
    /// assert_eq!((style.padding.left, style.padding.top), (16.0, 0.0));
    /// ```
    pub fn px(mut self, padding: impl Length) -> Style {
        (self.padding.left, self.padding.right) = (padding.px(), padding.px());
        self
    }

    /// Sets the vertical padding.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let style = Style::row().py(8);
    /// assert_eq!((style.padding.left, style.padding.top), (0.0, 8.0));
    /// ```
    pub fn py(mut self, padding: impl Length) -> Style {
        (self.padding.top, self.padding.bottom) = (padding.px(), padding.px());
        self
    }

    /// Sets the top padding.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().pt(4).padding.top, 4.0);
    /// ```
    pub fn pt(mut self, padding: impl Length) -> Style {
        self.padding.top = padding.px();
        self
    }

    /// Sets the right padding.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().pr(4).padding.right, 4.0);
    /// ```
    pub fn pr(mut self, padding: impl Length) -> Style {
        self.padding.right = padding.px();
        self
    }

    /// Sets the bottom padding.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().pb(4).padding.bottom, 4.0);
    /// ```
    pub fn pb(mut self, padding: impl Length) -> Style {
        self.padding.bottom = padding.px();
        self
    }

    /// Sets the left padding.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().pl(4).padding.left, 4.0);
    /// ```
    pub fn pl(mut self, padding: impl Length) -> Style {
        self.padding.left = padding.px();
        self
    }

    /// Sets the four margins separately.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Edges, Style};
    ///
    /// let style = Style::column().margin(Edges { top: 24.0, ..Edges::xy(16, 8) });
    /// assert_eq!((style.margin.top, style.margin.bottom), (24.0, 8.0));
    /// ```
    pub fn margin(mut self, margin: Edges) -> Style {
        self.margin = margin;
        self
    }

    /// Sets all margins.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().m(12).margin, fui::Edges::all(12));
    /// ```
    pub fn m(mut self, margin: impl Length) -> Style {
        self.margin = Edges::all(margin);
        self
    }

    /// Sets the left and right margins.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let style = Style::row().mx(16);
    /// assert_eq!((style.margin.left, style.margin.top), (16.0, 0.0));
    /// ```
    pub fn mx(mut self, margin: impl Length) -> Style {
        (self.margin.left, self.margin.right) = (margin.px(), margin.px());
        self
    }

    /// Sets the top and bottom margins.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let style = Style::row().my(8);
    /// assert_eq!((style.margin.left, style.margin.top), (0.0, 8.0));
    /// ```
    pub fn my(mut self, margin: impl Length) -> Style {
        (self.margin.top, self.margin.bottom) = (margin.px(), margin.px());
        self
    }

    /// Sets the top margin.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().mt(4).margin.top, 4.0);
    /// ```
    pub fn mt(mut self, margin: impl Length) -> Style {
        self.margin.top = margin.px();
        self
    }

    /// Sets the right margin.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().mr(4).margin.right, 4.0);
    /// ```
    pub fn mr(mut self, margin: impl Length) -> Style {
        self.margin.right = margin.px();
        self
    }

    /// Sets the bottom margin.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().mb(4).margin.bottom, 4.0);
    /// ```
    pub fn mb(mut self, margin: impl Length) -> Style {
        self.margin.bottom = margin.px();
        self
    }

    /// Sets the left margin.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().ml(4).margin.left, 4.0);
    /// ```
    pub fn ml(mut self, margin: impl Length) -> Style {
        self.margin.left = margin.px();
        self
    }

    /// Takes the node out of its parent's layout: it takes no space, and is placed in its
    /// parent's box, padding included, by [`top`](Style::top), [`right`](Style::right),
    /// [`bottom`](Style::bottom) and [`left`](Style::left). With both sides of an axis set, it
    /// spans between them; with one, it keeps its size against that side; with neither, it is
    /// aligned by [`justify_self`](Style::justify_self) and [`align_self`](Style::align_self),
    /// at the start by default. Its margins and [`offset`](Style::offset) still apply, it
    /// scrolls with its parent's content without extending how far it scrolls, and draws
    /// over the siblings declared before it.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// // A dot on the top right corner of its parent.
    /// let dot = Style::row().size(8, 8).absolute().top(0).right(0);
    /// assert!(dot.absolute);
    /// ```
    pub fn absolute(mut self) -> Style {
        self.absolute = true;
        self
    }

    /// Sets the distance of an [absolute](Style::absolute) node from its parent's top edge.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().absolute().top(8).inset.top, Some(8.0));
    /// ```
    pub fn top(mut self, distance: impl Length) -> Style {
        self.inset.top = Some(distance.px());
        self
    }

    /// Sets the distance of an [absolute](Style::absolute) node from its parent's right edge.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().absolute().right(8).inset.right, Some(8.0));
    /// ```
    pub fn right(mut self, distance: impl Length) -> Style {
        self.inset.right = Some(distance.px());
        self
    }

    /// Sets the distance of an [absolute](Style::absolute) node from its parent's bottom edge.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().absolute().bottom(8).inset.bottom, Some(8.0));
    /// ```
    pub fn bottom(mut self, distance: impl Length) -> Style {
        self.inset.bottom = Some(distance.px());
        self
    }

    /// Sets the distance of an [absolute](Style::absolute) node from its parent's left edge.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().absolute().left(8).inset.left, Some(8.0));
    /// ```
    pub fn left(mut self, distance: impl Length) -> Style {
        self.inset.left = Some(distance.px());
        self
    }

    /// Sets the distance of an [absolute](Style::absolute) node from all four of its parent's
    /// edges: `inset(0)` covers the parent.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let cover = Style::column().absolute().inset(0);
    /// assert_eq!((cover.inset.left, cover.inset.bottom), (Some(0.0), Some(0.0)));
    /// ```
    pub fn inset(mut self, distance: impl Length) -> Style {
        let distance = Some(distance.px());
        self.inset = Inset {
            left: distance,
            right: distance,
            top: distance,
            bottom: distance,
        };
        self
    }

    /// Sets the distance of an [absolute](Style::absolute) node from its parent's left and right
    /// edges.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let bar = Style::row().absolute().inset_x(0).bottom(0);
    /// assert_eq!((bar.inset.left, bar.inset.right), (Some(0.0), Some(0.0)));
    /// ```
    pub fn inset_x(mut self, distance: impl Length) -> Style {
        (self.inset.left, self.inset.right) = (Some(distance.px()), Some(distance.px()));
        self
    }

    /// Sets the distance of an [absolute](Style::absolute) node from its parent's top and bottom
    /// edges.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// let rail = Style::column().absolute().inset_y(0).left(0);
    /// assert_eq!((rail.inset.top, rail.inset.bottom), (Some(0.0), Some(0.0)));
    /// ```
    pub fn inset_y(mut self, distance: impl Length) -> Style {
        (self.inset.top, self.inset.bottom) = (Some(distance.px()), Some(distance.px()));
        self
    }
}
