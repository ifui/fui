//! 抽屉（Drawer）的构建器、拖拽手势与关闭动画。

use super::*;

/// Width of a drawer's content, unless set, in logical pixels at a text scale of 1.
const DRAWER_WIDTH: f32 = 480.0;

/// Size of a drawer's handle, and the height of the strip that is dragged by it.
const DRAWER_HANDLE: (f32, f32) = (36.0, 4.0);

const DRAWER_GRIP: f32 = 20.0;

/// Dragged this far down, or a third of its height, a drawer closes when let go.
const DRAWER_DISMISS: f32 = 120.0;

impl<'a> Ui<'a> {
    /// A drawer: a panel that slides up from the bottom of the window, as tall as its content,
    /// over a dimmed window. For a short task on a small screen, or one that keeps the page in
    /// view above it.
    ///
    /// [`open_dialog`](Ui::open_dialog) and [`close_dialog`](Ui::close_dialog) open and close
    /// it by `key`. Escape, a click on the scrim, and dragging it down by its handle close it
    /// too, which [`dialog_dismissed`](Ui::dialog_dismissed) tells.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut goal = 350;
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Set goal").clicked() {
    ///     ui.open_dialog("goal");
    /// }
    /// ui.drawer("goal").title("Move goal").children(|ui| {
    ///     ui.number_input(&mut goal, 0..=1000);
    ///     if ui.button("Submit").primary().w_fill().clicked() {
    ///         ui.close_dialog("goal");
    ///     }
    /// });
    /// # });
    /// ```
    pub fn drawer(&mut self, key: impl Hash) -> Drawer<'_, 'a> {
        let width = self.ctx.theme.wider(DRAWER_WIDTH);
        Drawer {
            ui: self,
            id: dialog_id(key),
            title: None,
            description: None,
            width,
        }
    }
}

/// A drawer being declared, created by [`Ui::drawer`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// ui.drawer("share").title("Share").description("Anyone with the link can view.").children(|ui| {
///     if ui.button("Copy link").w_fill().clicked() {
///         ui.close_dialog("share");
///     }
/// });
/// # });
/// ```
#[must_use = "a drawer is declared by `children`"]
pub struct Drawer<'u, 'a> {
    ui: &'u mut Ui<'a>,
    id: Id,
    title: Option<Range<u32>>,
    description: Option<Range<u32>>,
    width: f32,
}

/// Kept while a drawer is dragged, and while it goes back or away after.
#[derive(Clone, Copy, Default)]
struct Drag {
    /// Where the pointer took hold, less how far the drawer was already down.
    from: Option<f32>,
    /// How far down the drawer is from its place.
    down: f32,
    /// Height of the drawer when last laid out: on its way out nothing in it is measured.
    height: f32,
}

impl<'a> Drawer<'_, 'a> {
    /// The title, which also names the drawer for screen readers.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.drawer("filters").title("Filters").children(|ui| {
    ///     ui.text("No filters yet");
    /// });
    /// # });
    /// ```
    pub fn title(mut self, title: impl Display) -> Self {
        self.title = Some(self.ui.push_text(title));
        self
    }

    /// A line under the title, in muted text.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let drawer = ui.drawer("goal").title("Move goal");
    /// drawer.description("Set your daily activity goal.").children(|ui| {
    ///     ui.text("350 kcal");
    /// });
    /// # });
    /// ```
    pub fn description(mut self, text: impl Display) -> Self {
        self.description = Some(self.ui.push_text(text));
        self
    }

    /// The width of the content, 480 by default; the drawer itself is as wide as the window,
    /// and the content is in the middle of it. A window narrower than this is filled.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.drawer("notes").title("Notes").w(640).children(|ui| {
    ///     ui.text("Nothing written yet");
    /// });
    /// # });
    /// ```
    pub fn w(mut self, width: impl crate::style::Length) -> Self {
        self.width = width.px();
        self
    }

    /// Declares the content with `f` while open: a column under the title.
    ///
    /// Returns the result of `f`, or `None` when closed.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let done = ui.drawer("rate").title("How was it?").children(|ui| {
    ///     ui.button("Send").primary().w_fill().clicked()
    /// });
    /// if done == Some(true) {
    ///     ui.close_dialog("rate");
    /// }
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
        let ui = self.ui;
        let t = ui.ctx.theme;
        let mut open = ui.dialog_open(self.id, true);
        let (body, grip) = (self.id.with("body"), self.id.with("grip"));
        let pad = t.spacing * 2.5;
        // The panel reaches a corner's depth below the window, so that only its top is round.
        let under = t.radius_lg * 2.0;

        // Dragged by the grip: it follows the pointer down, and when let go it closes if it
        // is far enough down, or else goes back up.
        let held = ui.respond(grip);
        let mut drag = ui.local((self.id, "drag"), Drag::default);
        if let Some(content) = ui.ctx.full_rect_of(body).filter(|r| r.h > 0.0) {
            drag.height = content.h + DRAWER_GRIP + pad;
        }
        let height = drag.height;
        let input = &ui.ctx.input;
        if held.pressed && open {
            // Keep the last position if the cursor leaves while the grip is held.
            if let Some((_, y)) = input.pointer {
                let from = *drag.from.get_or_insert(y - drag.down);
                drag.down = (y - from).max(0.0);
            }
            ui.ctx.hold_length(self.id, 1, drag.down);
        } else {
            let released = drag.from.take().is_some() && input.released && !input.cancel;
            if open && released && drag.down > DRAWER_DISMISS.min(height / 3.0) {
                ui.dismiss_dialog(self.id);
                open = false;
            } else if open && drag.down > 0.0 {
                drag.down =
                    ui.ctx.animate_length_effect(self.id, 1, 0.0, REVEAL, MotionEffect::Popup);
            }
        }
        let shown = ui.dialog_shown(self.id, open);
        let kept = if shown > 0.0 { drag } else { Drag::default() };
        ui.local_mut((self.id, "drag"), Drag::default, |slot| *slot = kept);
        if shown <= 0.0 {
            return None;
        }

        // It slides in from below the window, and out the same way from where it was let go.
        let (window, depth) = ui.renderer.logical_size();
        // Before it has been measured it waits wholly below the window.
        let away = match height > 0.0 {
            true => (1.0 - shown) * (height - drag.down).max(0.0) + drag.down,
            false => depth,
        };
        let style = Style::column()
            .w(window)
            .items_center()
            .pb(pad + under)
            .bg(t.surface)
            .border(1, t.border)
            .rounded(t.radius_lg * 1.5)
            .shadow(24, -4, t.shadow)
            .offset(0, under + away);
        let width = self.width.min(window - 2.0 * pad).max(0.0);
        let (title, description) = (self.title, self.description);
        // The scrim clears as the drawer is dragged away.
        let dim = shown * (1.0 - (drag.down / height.max(1.0)).min(1.0));
        let panel = (Place::Edge(Side::Bottom), style, None);
        let (result, ..) = ui.modal(panel, (None, None), (open, dim), |ui| {
            let strip = Style::row().w_fill().h(DRAWER_GRIP).center();
            let node = ui.open(strip, crate::element::Content::Box);
            ui.ctx.widgets.push((grip, node));
            ui.ctx.grabbers.push(grip);
            if held.hovered || held.pressed {
                ui.ctx.cursor = crate::CursorIcon::ResizeVertical;
            }
            let handle = Style::default()
                .size(DRAWER_HANDLE.0, DRAWER_HANDLE.1)
                .rounded(DRAWER_HANDLE.1 / 2.0)
                .bg(t.border_strong);
            ui.leaf(handle, (0.0, 0.0), crate::element::Content::Box);
            ui.ctx.tree.close();
            let column = Style::column().w(width).gap(t.spacing * 2.0);
            let node = ui.open(column, crate::element::Content::Box);
            ui.ctx.widgets.push((body, node));
            ui.modal_header(title.clone(), description);
            let result = f(ui);
            ui.ctx.tree.close();
            result
        });
        // The dialog is the last thing described: name it by the title.
        if let (Some(title), Some(access)) = (title, ui.ctx.access.last_mut()) {
            access.label = title;
        }
        open.then_some(result)
    }
}
