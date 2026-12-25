//! 模态对话框（Dialog）的构建器、打开/关闭状态与遮蔽层处理。

use super::*;

/// Logical pixels at a text scale of 1, as are the two below.
const DIALOG_WIDTH: f32 = 512.0;

pub(super) const DIALOG_MARGIN: f32 = 16.0;

/// How far below its place a dialog starts as it fades in, in logical pixels.
pub(super) const DIALOG_RISE: f32 = 8.0;

impl<'a> Ui<'a> {
    /// Opens the dialog `key`; [`Ui::dialog`] or [`Ui::alert_dialog`] shows it from the next pass.
    ///
    /// However the dialog, sheet or drawer closes, focus then goes back to the widget that had
    /// it when it showed, such as the button that opened it, if that widget is still there.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("About").clicked() {
    ///     ui.open_dialog("about");
    /// }
    /// ui.dialog("about").title("About").children(|ui| {
    ///     ui.text("Version 1.0");
    /// });
    /// # });
    /// ```
    pub fn open_dialog(&mut self, key: impl Hash) {
        let ctx = &mut *self.ctx;
        let state = ctx.dialogs.entry(dialog_id(key)).or_insert_with(|| DialogState {
            seen: ctx.frames,
            clicks: ctx.clicks,
            opening: Some(ctx.input.keyboard_origin()),
            restore: None,
        });
        state.seen = ctx.frames;
    }

    /// Closes the dialog `key`.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.dialog("about").title("About").children(|ui| {
    ///     if ui.button("Close").clicked() {
    ///         ui.close_dialog("about");
    ///     }
    /// });
    /// # });
    /// ```
    pub fn close_dialog(&mut self, key: impl Hash) {
        self.end_dialog(dialog_id(key));
    }

    /// Whether the user closed the dialog `key` in this frame, with Escape, a click on the scrim,
    /// by dragging a drawer down, or with the cancel button of an alert dialog. It is not true
    /// for [`close_dialog`](Self::close_dialog), nor for confirming an alert dialog, which the
    /// app does itself. Ask after the dialog is declared, as for `confirmed`: it is for what
    /// should follow a dismissal, such as discarding a draft.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut draft = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.dialog("rename").title("Rename").children(|ui| {
    ///     ui.text_input(&mut draft);
    /// });
    /// if ui.dialog_dismissed("rename") {
    ///     draft.clear();
    /// }
    /// # });
    /// ```
    pub fn dialog_dismissed(&self, key: impl Hash) -> bool {
        self.ctx.dismissed.contains(&dialog_id(key))
    }

    /// Whether the dialog `key` is open.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Shortcut;
    /// # fui::doctest::show(move |ui| {
    /// if !ui.is_dialog_open("settings") && ui.shortcut_pressed(Shortcut::command(',')) {
    ///     ui.open_dialog("settings");
    /// }
    /// # });
    /// ```
    pub fn is_dialog_open(&self, key: impl Hash) -> bool {
        self.ctx.dialogs.contains_key(&dialog_id(key))
    }

    /// A modal dialog over the window, shown while the dialog `key` is open.
    ///
    /// Open it with [`Ui::open_dialog`]. Escape or a click on the scrim closes it, which
    /// [`Ui::dialog_dismissed`] tells.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut name = String::new();
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Rename…").clicked() {
    ///     ui.open_dialog("rename");
    /// }
    /// ui.dialog("rename").title("Rename").children(|ui| {
    ///     ui.text_input(&mut name).autofocus();
    ///     if ui.button("Rename").primary().clicked() {
    ///         ui.close_dialog("rename");
    ///     }
    /// });
    /// # });
    /// ```
    pub fn dialog(&mut self, key: impl Hash) -> Dialog<'_, 'a> {
        Dialog {
            ui: self,
            id: dialog_id(key),
            title: None,
        }
    }
}

/// A dialog being declared, created by [`Ui::dialog`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// ui.dialog("help").title("Keyboard shortcuts").children(|ui| {
///     ui.text("⌘N  New note");
/// });
/// # });
/// ```
#[must_use = "a dialog is declared by `children`"]
pub struct Dialog<'u, 'a> {
    ui: &'u mut Ui<'a>,
    id: Id,
    title: Option<Range<u32>>,
}

impl<'a> Dialog<'_, 'a> {
    /// The title, which also names the dialog for assistive technology.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.dialog("export").title("Export").children(|ui| {
    ///     ui.text("Choose a format.");
    /// });
    /// # });
    /// ```
    pub fn title(mut self, title: impl Display) -> Self {
        self.title = Some(self.ui.push_text(title));
        self
    }

    /// Declares the content with `f` and passes it the dialog's scroll viewport.
    ///
    /// The viewport is the scroll area's clip in the same logical coordinates as [`Response::rect`].
    /// The title scrolls inside it, and content can scroll through its padding. The rectangle is
    /// from the latest layout, or `None` before it is measured or during fade-out.
    /// A viewport inside a closing parent panel is also `None`.
    /// This measures clipping by layout, not occlusion by another overlay.
    /// As with [`Self::children`], the result is `None` when the dialog is closed.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.dialog("downloads").title("Downloads").children_with_viewport(|ui, viewport| {
    ///     let row = ui.button("Pause").response();
    ///     let r = row.rect();
    ///     let _fully_visible = viewport.is_some_and(|view| {
    ///         r.w > 0.0 && r.h > 0.0 && view.intersect(r) == r
    ///     });
    /// });
    /// # });
    /// ```
    pub fn children_with_viewport<R>(
        self,
        f: impl FnOnce(&mut Ui<'a>, Option<Rect>) -> R,
    ) -> Option<R> {
        let owner = self.id;
        self.children(with_body_viewport(owner, f))
    }

    /// Declares the content with `f` while open.
    ///
    /// Returns the result of `f`, or `None` when closed. Once closed, the dialog fades out:
    /// `f` still runs for those frames to draw it, but nothing in it takes input.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let saved = ui.dialog("save").title("Save changes?").children(|ui| {
    ///     ui.button("Save").primary().clicked()
    /// });
    /// if saved == Some(true) {
    ///     ui.close_dialog("save");
    /// }
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
        let ui = self.ui;
        let open = ui.dialog_open(self.id, true);
        let shown = ui.dialog_shown(self.id, open);
        if shown <= 0.0 {
            return None;
        }
        let panel = ui.dialog_panel(ui.ctx.theme.wider(DIALOG_WIDTH), shown);
        let opening = if open && !ui.inert {
            ui.ctx.dialogs.get_mut(&self.id).and_then(|state| state.opening.take())
        } else {
            None
        };
        let ((result, scrim, target), _, panel) =
            ui.modal(panel, (self.title, None), (open, shown), |ui| {
                let saved = std::mem::replace(&mut ui.entry_target, opening.map(|_| None));
                let scrim = ui.ctx.modal;
                let result = f(ui);
                let target = std::mem::replace(&mut ui.entry_target, saved).flatten();
                (result, scrim, target)
            });
        if let (Some(keyboard), Some(scrim), Some(target)) = (opening, scrim, target)
            && ui.ctx.modal == Some(scrim)
            && ui.ctx.dialogs.get(&self.id).is_some_and(|state| state.opening.is_none())
        {
            ui.ctx.entry_focus = Some(DialogFocus {
                dialog: self.id,
                target,
                scrim,
                panel,
                keyboard,
            });
        }
        open.then_some(result)
    }
}
