//! 容器交互与形变：拖拽窗口、缩放平移、列宽权重、悬停与按压态、子节点。

use super::*;

impl<'u, 'a> Container<'u, 'a> {
    /// Makes the container work as a title bar: dragging its empty space moves the window, a
    /// double click there does what it does on the title bar, such as zoom or maximize, and a
    /// right click shows the [window menu](Ui::show_window_menu). The
    /// widgets inside keep their clicks. Disabled, it does neither; a scroll area or an overlay
    /// ignores it. What only moves the window, with clicks of its own, calls
    /// [`Ui::drag_window`] instead.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let bar = ui.title_bar_insets();
    /// ui.row().w_fill().min_h(bar.height).pl(bar.left).drag_window().children(|ui| {
    ///     ui.button("Sidebar").ghost();
    /// });
    /// # });
    /// ```
    pub fn drag_window(mut self) -> Self {
        self.drag_window = true;
        self
    }

    /// Scales the container's children and their subtrees by `factor`.
    ///
    /// Scaling pivots around the container's content top-left corner, for zoomable views such as
    /// node graphs, diagrams or previews. To scale the entire interface including popups, menus
    /// and text, use [`Options::zoom`](crate::Options::zoom) or [`Ui::set_zoom`] instead. The
    /// container's own box (size, padding, background, border, radius, shadow and clip) stays in
    /// its parent's coordinate space; its children are laid out at unscaled sizes and drawn,
    /// hit-tested, focused and described to assistive technology at the scaled coordinates. A
    /// content-sized container fits the scaled bounds of its children; a fixed or filling one
    /// gives its children `1 / factor` as much local room. Pair with
    /// [`translate`](Container::translate) to pan and
    /// [`overflow_hidden`](Container::overflow_hidden) to clip to a viewport.
    ///
    /// `factor` is clamped to `0.05..=16.0` (and composed nested scales stay within that range);
    /// non-positive or non-finite values fall back to `1.0`. Text keeps its unscaled layout
    /// advances and is rasterized crisply at the scaled size. Popups, menus, tooltips, selects,
    /// comboboxes and overlays declared inside open at unscaled sizes in window coordinates,
    /// anchored to the widget's transformed bounds. [`Ui::pointer`] and [`Response::rect`] report window
    /// logical coordinates; divide their difference by [`Ui::subtree_scale`] to recover local
    /// coordinates. A scroll area or an overlay ignores this method; place a scaled container
    /// inside one, or a scroll area inside a scaled container, instead.
    ///
    /// # Examples
    ///
    /// ```
    /// # let zoom = 0.75_f32;
    /// # fui::doctest::show(move |ui| {
    /// ui.stack().fill().overflow_hidden().scale(zoom).children(|ui| {
    ///     ui.card().absolute().left(40).top(40).w(200).children(|ui| {
    ///         ui.heading("Node A");
    ///         ui.button("Run");
    ///     });
    /// });
    /// # });
    /// ```
    pub fn scale(mut self, factor: f32) -> Self {
        self.child_scale = sanitize_scale(factor);
        self
    }

    /// Shifts the container's children and their subtrees by `(x, y)` logical pixels.
    ///
    /// The shift applies in the container's own coordinate space after
    /// [`scale`](Container::scale): a child point `(lx, ly)` maps to
    /// `(content_x + x + lx * scale, content_y + y + ly * scale)`. The container's own size does
    /// not change. Non-finite values count as `0`. A scroll area or an overlay ignores it; place a
    /// translated container inside one instead.
    ///
    /// # Examples
    ///
    /// ```
    /// # let (zoom, pan) = (1.25_f32, (80.0_f32, -40.0_f32));
    /// # fui::doctest::show(move |ui| {
    /// ui.stack()
    ///     .fill()
    ///     .overflow_hidden()
    ///     .scale(zoom)
    ///     .translate(pan.0, pan.1)
    ///     .children(|ui| {
    ///         ui.card().absolute().left(20).top(20).w(180).children(|ui| {
    ///             ui.text("Panned and zoomed");
    ///         });
    ///     });
    /// # });
    /// ```
    pub fn translate(mut self, x: impl Length, y: impl Length) -> Self {
        self.child_translate = (sanitize_translate(x.px()), sanitize_translate(y.px()));
        self
    }

    /// Relative width weights for the columns of a [`grid_cols`](Ui::grid_cols) or
    /// [`grid`](Ui::grid) container.
    ///
    /// Columns share the available width in proportion to their weights; columns beyond `weights`
    /// default to `1.0`, and non-positive or non-finite values fall back to `1.0`. A child with
    /// [`col_span`](Container::col_span) receives the sum of the weights of the columns it spans.
    /// Ignored on containers that are not grids.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.grid_cols(3).col_weights(&[1.0, 2.0, 1.0]).gap(8).children(|ui| {
    ///     ui.card().children(|ui| {
    ///         ui.text("Left");
    ///     });
    ///     ui.card().children(|ui| {
    ///         ui.text("Wide center");
    ///     });
    ///     ui.card().children(|ui| {
    ///         ui.text("Right");
    ///     });
    /// });
    /// # });
    /// ```
    pub fn col_weights(mut self, weights: &[f32]) -> Self {
        if self.style.columns > 0 || self.style.column_min > 0.0 {
            self.col_weights = self.ui.ctx.tree.push_grid_weights(weights);
        }
        self
    }

    /// Relative height weights for the rows of a [`grid_cols`](Ui::grid_cols) or
    /// [`grid`](Ui::grid) container with a definite height (fixed, filling or `min_h` taller than
    /// the content).
    ///
    /// Rows share the available height in proportion to their weights while keeping at least their
    /// content height; rows beyond `weights` default to `1.0`, and non-positive or non-finite
    /// values fall back to `1.0`. Ignored on content-sized or non-grid containers.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.grid_cols(2).h(240).row_weights(&[1.0, 2.0]).gap(8).children(|ui| {
    ///     for label in ["A", "B", "C", "D"] {
    ///         ui.card().children(|ui| {
    ///             ui.text(label);
    ///         });
    ///     }
    /// });
    /// # });
    /// ```
    pub fn row_weights(mut self, weights: &[f32]) -> Self {
        if self.style.columns > 0 || self.style.column_min > 0.0 {
            self.row_weights = self.ui.ctx.tree.push_grid_weights(weights);
        }
        self
    }

    /// Applies `f` when `condition` is true.
    ///
    /// # Examples
    ///
    /// ```
    /// # let selected = true;
    /// # fui::doctest::show(move |ui| {
    /// ui.row().p(8).when(selected, |c| c.bg_muted()).children(|ui| {
    ///     ui.text("Inbox");
    /// });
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
    /// # let width: Option<f32> = Some(200.0);
    /// # fui::doctest::show(move |ui| {
    /// ui.column().when_some(width, |c, w| c.w(w)).children(|ui| {
    ///     ui.text("Sized when a width is given");
    /// });
    /// # });
    /// ```
    pub fn when_some<T>(self, value: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self {
        match value {
            Some(v) => f(self, v),
            None => self,
        }
    }

    /// The look while the mouse pointer is over the container or a widget inside; a touch does
    /// not hover. `f` may change the background, border, radius, shadow, ring or opacity, eased
    /// over the theme's motion duration. Call it after the other style methods. Scroll areas and
    /// overlays ignore it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// ui.row().w_fill().p(8).rounded_md().hover(|s| s.bg(t.muted)).children(|ui| {
    ///     ui.text("Highlighted on hover");
    /// });
    /// # });
    /// ```
    pub fn hover(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.hover = Look::diff(&self.style, &f(self.style));
        self
    }

    /// The look while the primary button is held on the container or a widget inside, on top of
    /// [`hover`](Container::hover).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// let card = ui.column().p(12).bordered().rounded_lg();
    /// card.hover(|s| s.border(1, t.border_strong)).active(|s| s.bg(t.muted)).children(|ui| {
    ///     ui.text("Pressed look");
    /// });
    /// # });
    /// ```
    pub fn active(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.active = Look::diff(&self.style, &f(self.style));
        self
    }

    /// The look while a control inside has the keyboard focus.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # let mut query = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// let group = ui.row().w_fill().h(32).px(8).gap(6).items_center().bordered().rounded_md();
    /// group.focus_within(|s| s.ring(3, t.ring)).children(|ui| {
    ///     ui.icon(IconName::Search).text_color(t.muted_foreground);
    ///     ui.text_input(&mut query).placeholder("Search").w_fill().unframed();
    /// });
    /// # });
    /// ```
    pub fn focus_within(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.focus = Look::diff(&self.style, &f(self.style));
        self
    }

    /// Places the container with the children declared by `f`, and returns the result of `f`.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut count = 0;
    /// # fui::doctest::show(move |ui| {
    /// let clicked = ui.row().gap(8).children(|ui| {
    ///     ui.text(format_args!("{count}"));
    ///     ui.button("Add").clicked()
    /// });
    /// if clicked {
    ///     count += 1;
    /// }
    /// # });
    /// ```
    pub fn children<R>(mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        self.place(f, false).0
    }

    /// Like [`children`](Container::children), also returning the container's interaction result.
    /// It is hovered and pressed while the pointer is over it or a widget inside. A click on a
    /// control inside, such as a button, belongs to that control; one on an image, icon, avatar,
    /// badge, key, progress bar or spinner inside belongs to the container.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::CursorIcon;
    /// # let mut opened = false;
    /// # fui::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// let card = ui.card().hover(|s| s.border(1, t.border_strong));
    /// let (_, card) = card.children_with_response(|ui| {
    ///     ui.heading("Report");
    ///     ui.text("Updated today").muted();
    /// });
    /// if card.hovered() {
    ///     ui.set_cursor(CursorIcon::Pointer);
    /// }
    /// if card.clicked() {
    ///     opened = true;
    /// }
    /// # });
    /// ```
    pub fn children_with_response<R>(mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> (R, Response) {
        self.place(f, true)
    }
}
