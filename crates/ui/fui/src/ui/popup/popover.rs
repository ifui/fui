//! 弹出层（Popover）的状态管理与基础绘制，供下拉面板、菜单等浮层复用。

use super::*;

impl<'a> Ui<'a> {
    /// A popover below `trigger`, toggled by clicking it. [`side`](Popover::side) and
    /// [`align`](Popover::align) place it elsewhere around the trigger.
    ///
    /// It holds any widgets, a form among them: text keeps its focus while you type, and a
    /// select or a date picker in it opens over it.
    ///
    /// Escape, a press outside, choosing a [`menu_item`](Ui::menu_item) in it and
    /// [`close_popover`](Ui::close_popover) also close it. Escape returns focus to the trigger.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut unread = false;
    /// # fui::doctest::show(move |ui| {
    /// let filter = ui.button("Filter").response();
    /// ui.popover(&filter).children(|ui| {
    ///     ui.checkbox(&mut unread, "Unread only");
    /// });
    /// # });
    /// ```
    pub fn popover(&mut self, trigger: &Response) -> Popover<'_, 'a> {
        Popover {
            ui: self,
            trigger: *trigger,
            side: Side::Bottom,
            align: Align::Start,
            width: None,
        }
    }

    /// Closes the popover being declared.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut name = String::from("Untitled");
    /// # fui::doctest::show(move |ui| {
    /// let rename = ui.button("Rename").response();
    /// ui.popover(&rename).children(|ui| {
    ///     if ui.text_input(&mut name).submitted() {
    ///         ui.close_popover();
    ///     }
    /// });
    /// # });
    /// ```
    pub fn close_popover(&mut self) {
        if let Some(id) = self.popover {
            self.ctx.popups.remove(&id);
        }
    }
}

/// A popover being declared, created by [`Ui::popover`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// let more = ui.button("More").response();
/// ui.popover(&more).children(|ui| {
///     ui.menu_item("Duplicate");
///     ui.menu_item("Archive");
/// });
/// # });
/// ```
#[must_use = "a popover is declared by `children`"]
pub struct Popover<'u, 'a> {
    ui: &'u mut Ui<'a>,
    trigger: Response,
    side: Side,
    align: Align,
    width: Option<Sizing>,
}

impl<'a> Popover<'_, 'a> {
    /// The side of the trigger to appear on, below it by default. Without room there, it
    /// appears on the opposite side.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Side;
    /// # fui::doctest::show(move |ui| {
    /// let info = ui.button("Info").response();
    /// ui.popover(&info).side(Side::Top).children(|ui| {
    ///     ui.text("Shown above the button");
    /// });
    /// # });
    /// ```
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Where along that side: [`Align::Start`] lines it up with the start of the trigger, the
    /// default, [`Align::Center`] centers it on the trigger and [`Align::End`] lines up the ends.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Align;
    /// # fui::doctest::show(move |ui| {
    /// let share = ui.button("Share").response();
    /// ui.popover(&share).align(Align::Center).children(|ui| {
    ///     ui.text("Centered under the button");
    /// });
    /// # });
    /// ```
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The width; a plain length is a fixed width. By default it is as wide as its content, so
    /// set one for content that fills the width, such as a form.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut name = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let rename = ui.button("Rename").response();
    /// ui.popover(&rename).w(260).children(|ui| {
    ///     ui.field("Name").children(|ui| ui.text_input(&mut name).w_fill().changed());
    /// });
    /// # });
    /// ```
    pub fn w(mut self, width: impl Into<Sizing>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Declares the content with `f` and passes it the clipped scroll viewport.
    ///
    /// Uses the same window coordinates and layout timing as [`Dialog::children_with_viewport`].
    /// The viewport is `None` before it is measured and during fade-out.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let trigger = ui.button("Details").response();
    /// ui.popover(&trigger).children_with_viewport(|ui, viewport| {
    ///     let detail = ui.button("More").response();
    ///     let _in_view = viewport.is_some_and(|view| view.intersect(detail.rect()).h > 0.0);
    /// });
    /// # });
    /// ```
    pub fn children_with_viewport<R>(
        self,
        f: impl FnOnce(&mut Ui<'a>, Option<Rect>) -> R,
    ) -> Option<R> {
        let owner = self.trigger.id.with("popover");
        self.children(with_body_viewport(owner, f))
    }

    /// Declares the content with `f` while open.
    ///
    /// Returns the result of `f`, or `None` when closed. Once closed, it fades out: `f` still
    /// runs for those frames to draw it, but nothing in it takes input.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut sort = 0;
    /// # fui::doctest::show(move |ui| {
    /// let order = ui.button("Sort").response();
    /// ui.popover(&order).children(|ui| {
    ///     ui.radio(&mut sort, 0, "Name");
    ///     ui.radio(&mut sort, 1, "Date");
    /// });
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
        let ui = self.ui;
        let (id, clicked) = (self.trigger.id, self.trigger.clicked);
        let (open, _) = ui.popup_toggle(id, clicked);
        let open = open && (clicked || !ui.popup_dismissed(id, self.trigger.last_rect));
        let shown = ui.float_shown(id.with("popover"), open);
        if shown <= 0.0 {
            return None;
        }
        // Room for a short form: more inside and between its parts than a menu has.
        let spacing = ui.ctx.theme.spacing;
        let mut style = ui.panel_style(spacing * 2.0).gap(spacing * 1.5).opacity(shown);
        if let Some(width) = self.width {
            style = style.w(width);
        }
        let outer = (ui.popover.replace(id), std::mem::take(&mut ui.chosen));
        let place = Place::Anchored {
            anchor: self.trigger.last_rect,
            side: self.side,
            align: self.align,
        }
        .following(self.trigger.id);
        // Menu items in it can open submenus.
        let panel = ui.peek_id(Kind::Overlay);
        let ((result, panel, node), _) = ui.inert_unless(open, |ui| {
            ui.menu_scope(panel, |ui| ui.menu_body(panel, place, style, f))
        });
        if ui.chosen && open {
            ui.ctx.popups.remove(&id);
        }
        (ui.popover, ui.chosen) = outer;
        if !open {
            return None;
        }
        ui.describe(panel, node, accesskit::Role::Group);
        Some(result)
    }
}
