//! 浮层、面板层、留白与分隔线。

use super::*;

impl<'a> Ui<'a> {
    /// Places a custom widget. The [`Element`] takes a tooltip and disabled state.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Response, Ui, Widget};
    ///
    /// struct Chip(&'static str);
    ///
    /// impl Widget for Chip {
    ///     fn show(self, ui: &mut Ui<'_>) -> Response {
    ///         ui.button(self.0).outline().small().response()
    ///     }
    /// }
    /// # fui::doctest::show(move |ui| {
    /// if ui.add(Chip("Unread")).tooltip("Show unread only").clicked() {
    ///     // Filter.
    /// }
    /// # });
    /// ```
    pub fn add<W: Widget>(&mut self, widget: W) -> Element<'_, 'a, W> {
        Element::scoped(self, widget)
    }

    /// Opens a floating layer; returns `f`'s result, the layer id and node. An `interactive` layer
    /// takes the pointer, others let it through. Text styles and list rows' single-line text are
    /// not inherited.
    pub(crate) fn float_layer<R>(
        &mut self,
        place: impl Into<OverlayPlace>,
        style: Style,
        interactive: bool,
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> (R, Id, u32) {
        let id = self.next_id(Kind::Overlay);
        let OverlayPlace(place, widget, at_pointer) = place.into();
        self.ctx.track_overlay_anchor(place, widget);
        let node = match at_pointer {
            true => self.ctx.tree.open_pointer_float(style, place),
            false => self.ctx.tree.open_float(style, place),
        };
        self.ctx.elements.push(Content::Box);
        if interactive {
            self.ctx.widgets.push((id, node));
        }
        let inherited = (
            self.text_color.take(),
            self.text_size.take(),
            self.line_height.take(),
            std::mem::take(&mut self.tabular_nums),
            std::mem::take(&mut self.font),
            std::mem::take(&mut self.single_line),
            std::mem::replace(&mut self.subtree_scale, 1.0),
        );
        let result = self.nested(id, f);
        (
            self.text_color,
            self.text_size,
            self.line_height,
            self.tabular_nums,
            self.font,
            self.single_line,
            self.subtree_scale,
        ) = inherited;
        self.ctx.tree.close();
        (result, id, node)
    }

    /// A floating panel with a scrolling body, at least `margin` from the window's edges and the
    /// anchor, taking at most the room on the roomier side of its anchor. Padding goes inside the
    /// scroll area, whose clip would otherwise cut focus rings.
    pub(crate) fn panel_layer<R>(
        &mut self,
        place: impl Into<OverlayPlace>,
        style: Style,
        margin: f32,
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> (R, Id, u32) {
        let (width, height) = self.renderer.logical_size();
        let place = place.into();
        let window = Rect::new(0.0, 0.0, width, height);
        let room = float_room(place.0, window);
        let border = style.border.map_or(0.0, |(width, _)| width);
        let body = Style::column()
            .w_fill()
            .gap(style.gap)
            .padding(style.padding)
            .max_h((room - 2.0 * margin - 2.0 * border).max(0.0));
        let panel = Style {
            gap: 0.0,
            padding: Default::default(),
            ..style
        };
        self.float_layer(place, panel, true, |ui| {
            ui.scroll_area(body, false, ScrollSetup::default(), f)
        })
    }

    /// Returns the content width of the current container, to choose a layout by available space.
    ///
    /// A new width rebuilds within the frame. Before the first layout, the window width.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().w_fill().children(|ui| {
    ///     let wide = ui.available_width() >= 480.0;
    ///     let style = if wide { fui::Style::row() } else { fui::Style::column() };
    ///     ui.container(style.gap(12)).children(|ui| {
    ///         ui.text("Name");
    ///         ui.text("Details that sit beside the name only when there is room");
    ///     });
    /// });
    /// # });
    /// ```
    pub fn available_width(&mut self) -> f32 {
        let (id, node) = (self.parent, self.ctx.tree.current());
        let window = self.renderer.logical_size().0 / self.subtree_scale;
        if node == NONE {
            return window;
        }
        self.ctx.measured.push((id, node));
        self.ctx.widths.get(&id).map_or(window, |&(width, _)| width)
    }

    /// Adds space that takes the rest of the container.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().w_fill().children(|ui| {
    ///     ui.text("Title");
    ///     ui.spacer();
    ///     ui.button("Close");
    /// });
    /// # });
    /// ```
    pub fn spacer(&mut self) {
        self.next_id(Kind::Spacer);
        self.leaf(Style::default().fill(), (0.0, 0.0), Content::Box);
    }

    /// Starts a new line in a wrapping row, such as [`flow`](Self::flow): what follows goes to the
    /// next line, which the row's gap sets apart from the one above, as a line break does in text.
    /// A break where a line begins adds no empty line, and in a [`grid`](Self::grid) or a container
    /// that does not wrap it does nothing. A child that fills with `w_fill` takes only the rest of
    /// its own line.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.flow().w_fill().gap(8).children(|ui| {
    ///     ui.text("First line");
    ///     ui.line_break();
    ///     ui.text("Second line");
    /// });
    /// # });
    /// ```
    pub fn line_break(&mut self) {
        self.next_id(Kind::Spacer);
        let node = self.leaf(Style::default().absolute(), (0.0, 0.0), Content::Box);
        self.ctx.tree.nodes[node as usize].breaks = true;
    }

    /// Adds a full-width horizontal divider.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Above");
    /// ui.separator();
    /// ui.text("Below");
    /// # });
    /// ```
    pub fn separator(&mut self) {
        self.rule(Style::default().w_fill().h(1));
    }

    /// A line down a row, as tall as the row, between groups of buttons in a toolbar.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().children(|ui| {
    ///     ui.button("Undo");
    ///     ui.button("Redo");
    ///     ui.vertical_separator();
    ///     ui.button("Find");
    /// });
    /// # });
    /// ```
    pub fn vertical_separator(&mut self) {
        self.rule(Style::default().w(1).h_fill());
    }

    pub(super) fn rule(&mut self, style: Style) {
        self.next_id(Kind::Separator);
        let color = self.ctx.theme.border;
        self.leaf(style.bg(color), (0.0, 0.0), Content::Rule);
    }
}
