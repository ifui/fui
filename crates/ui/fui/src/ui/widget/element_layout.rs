//! `Element` 的布局选项：自身对齐、布局优先级、跨列、偏移与条件链式调用。

use super::*;

impl<'u, 'a, W: Widget> Element<'u, 'a, W> {
    /// Aligns to the cross-axis start (top in a [stack](Ui::stack)), overriding the container.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().h(80).gap(8).children(|ui| {
    ///     ui.text("Centered like the others");
    ///     ui.button("Top").self_start();
    /// });
    /// # });
    /// ```
    pub fn self_start(mut self) -> Self {
        self.align_self = Some(Align::Start);
        self
    }

    /// Centers this widget on the cross axis (vertically in a stack).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().w(240).children(|ui| {
    ///     ui.text("Left like the others");
    ///     ui.button("Centered").self_center();
    /// });
    /// # });
    /// ```
    pub fn self_center(mut self) -> Self {
        self.align_self = Some(Align::Center);
        self
    }

    /// Aligns this widget to the end of the cross axis (the bottom in a stack).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().w(240).gap(8).children(|ui| {
    ///     ui.text("A form");
    ///     ui.button("Save").primary().self_end();
    /// });
    /// # });
    /// ```
    pub fn self_end(mut self) -> Self {
        self.align_self = Some(Align::End);
        self
    }

    /// Stretches this widget on the cross axis if it has no fixed size there.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().w(240).gap(8).children(|ui| {
    ///     ui.button("As wide as its text");
    ///     ui.button("As wide as the column").self_stretch();
    /// });
    /// # });
    /// ```
    pub fn self_stretch(mut self) -> Self {
        self.align_self = Some(Align::Stretch);
        self
    }

    /// Sets the priority for keeping width when a row is too narrow.
    ///
    /// Text that can wrap or shorten narrows lowest first; the default is 0.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().w(200).gap(8).children(|ui| {
    ///     // The path is shortened before the name is.
    ///     ui.text("report-final.pdf").truncate().layout_priority(1.0);
    ///     ui.text("/Users/ada/Documents/work").truncate().muted();
    /// });
    /// # });
    /// ```
    pub fn layout_priority(mut self, priority: f32) -> Self {
        self.layout_priority = Some(priority);
        self
    }

    /// Spans `columns` columns of the [grid](Ui::grid_cols).
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut note = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.grid_cols(2).gap(8).children(|ui| {
    ///     ui.button("Cancel");
    ///     ui.button("Save").primary();
    ///     ui.text_input(&mut note).col_span(2);
    /// });
    /// # });
    /// ```
    pub fn col_span(mut self, columns: u32) -> Self {
        self.col_span = Some(columns.max(1));
        self
    }

    /// Draws this widget `x` right and `y` down of its layout position, moving nothing else.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.stack().children(|ui| {
    ///     ui.row().size(40, 40).rounded(20).bg_muted().children(|_| {});
    ///     // Half outside the corner.
    ///     ui.badge(3).justify_self_end().offset(6, -6);
    /// });
    /// # });
    /// ```
    pub fn offset(mut self, x: impl Length, y: impl Length) -> Self {
        self.offset = Some((x.px(), y.px()));
        self
    }

    placed! {
        m(margin: impl Length) => ".m(8)";
        mx(margin: impl Length) => ".mx(8)";
        my(margin: impl Length) => ".my(8)";
        mt(margin: impl Length) => ".mt(8)";
        mr(margin: impl Length) => ".mr(8)";
        mb(margin: impl Length) => ".mb(8)";
        ml(margin: impl Length) => ".ml(8)";
        absolute() => ".absolute().top(0).right(0)";
        top(distance: impl Length) => ".absolute().top(-4)";
        right(distance: impl Length) => ".absolute().right(-4)";
        bottom(distance: impl Length) => ".absolute().bottom(0)";
        left(distance: impl Length) => ".absolute().left(0)";
        inset(distance: impl Length) => ".absolute().inset(4)";
        inset_x(distance: impl Length) => ".absolute().inset_x(0).bottom(0)";
        inset_y(distance: impl Length) => ".absolute().inset_y(0).left(0)";
    }

    /// In a [stack](Ui::stack), aligns to the left.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.stack().size(200, 80).center().children(|ui| {
    ///     ui.text("Centered");
    ///     ui.badge("Left").justify_self_start();
    /// });
    /// # });
    /// ```
    pub fn justify_self_start(mut self) -> Self {
        self.justify_self = Some(Align::Start);
        self
    }

    /// In a [stack](Ui::stack), centers horizontally.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.stack().size(200, 80).children(|ui| {
    ///     ui.badge("Top center").justify_self_center();
    /// });
    /// # });
    /// ```
    pub fn justify_self_center(mut self) -> Self {
        self.justify_self = Some(Align::Center);
        self
    }

    /// In a [stack](Ui::stack), aligns to the right.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.stack().children(|ui| {
    ///     ui.row().size(40, 40).rounded(20).bg_muted().children(|_| {});
    ///     ui.badge(3).justify_self_end();
    /// });
    /// # });
    /// ```
    pub fn justify_self_end(mut self) -> Self {
        self.justify_self = Some(Align::End);
        self
    }

    /// Applies `f` when `condition` is true.
    ///
    /// # Examples
    ///
    /// ```
    /// # let blocked = 2;
    /// # fui::doctest::show(move |ui| {
    /// let danger = ui.theme().danger;
    /// ui.text(format_args!("{blocked} problems")).when(blocked > 0, |t| t.text_color(danger));
    /// # });
    /// ```
    pub fn when(self, condition: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if condition { f(self) } else { self }
    }

    /// Applies `f` to the value when there is one.
    ///
    /// # Examples
    ///
    /// ```
    /// # let width: Option<f32> = Some(120.0);
    /// # fui::doctest::show(move |ui| {
    /// ui.button("OK").when_some(width, |b, w| b.w(w));
    /// # });
    /// ```
    pub fn when_some<T>(self, value: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self {
        match value {
            Some(v) => f(self, v),
            None => self,
        }
    }
}
