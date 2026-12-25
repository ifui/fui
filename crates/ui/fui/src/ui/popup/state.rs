//! 浮层与模态对话框的共享状态助手：开关、失焦关闭、焦点隔离与通用外框绘制。

use super::*;

use super::dialog::{DIALOG_MARGIN, DIALOG_RISE};

impl<'a> Ui<'a> {
    pub(in crate::ui) fn panel_style(&self, padding: f32) -> Style {
        let t = self.ctx.theme;
        Style::column()
            .p(padding)
            .gap(t.spacing)
            .bg(t.surface)
            .border(1, t.border)
            .rounded(t.radius_lg)
            .shadow(16, 4, t.shadow)
    }

    /// Whether to close `panel`: topmost Escape, or a press outside it, its popups and `anchor`.
    pub(in crate::ui) fn dismissed(&mut self, panel: Id, anchor: Rect) -> bool {
        if self.ctx.escape_closes(panel) {
            return true;
        }
        let input = &self.ctx.input;
        // Also the release of a press that opened a menu, where the pointer was taken off it.
        let held = input.released && self.ctx.menu_held.is_some();
        let Some((x, y)) = input.pointer.filter(|_| input.pressed || held) else {
            return false;
        };
        !self.ctx.pointer_inside(panel) && !anchor.contains(x, y)
    }

    /// Shows or hides the popup `id` when `toggle`, and keeps it for this frame: a popup whose
    /// trigger is no longer declared closes. Returns whether it is open, and whether it opened
    /// this frame.
    pub(in crate::ui) fn popup_toggle(&mut self, id: Id, toggle: bool) -> (bool, bool) {
        let frame = self.ctx.frames;
        let opened = toggle && self.ctx.popups.remove(&id).is_none();
        if opened {
            self.ctx.popups.insert(id, frame);
        }
        let open = self.ctx.popups.get_mut(&id).map(|seen| *seen = frame).is_some();
        (open, opened)
    }

    /// Closes the popup `id` of the trigger at `anchor` when [dismissed](Self::dismissed), and
    /// on Escape returns focus to the trigger. Returns whether it closed.
    pub(in crate::ui) fn popup_dismissed(&mut self, id: Id, anchor: Rect) -> bool {
        if !self.dismissed(self.peek_id(Kind::Overlay), anchor) {
            return false;
        }
        // A press outside lets focus follow the pointer.
        if self.ctx.input.keys.contains(&Key::Escape) {
            self.ctx.focus = Some(id);
        }
        self.ctx.popups.remove(&id);
        true
    }

    /// Keeps the dialog `id` for this frame and returns whether it is open. Escape, and with
    /// `scrim_closes` a click on the scrim, closes it first.
    pub(super) fn dialog_open(&mut self, id: Id, scrim_closes: bool) -> bool {
        let scrim = self.peek_id(Kind::Overlay);
        let ctx = &mut *self.ctx;
        let Some(state) = ctx.dialogs.get_mut(&id) else {
            return false;
        };
        state.seen = ctx.frames;
        // A click that continues the double click which opened the dialog is not one outside
        // it: its press began before the scrim and the panel were there.
        let continued = state.clicks > 0 && ctx.clicks > state.clicks;
        if ctx.escape_closes(scrim) || (scrim_closes && ctx.clicked == Some(scrim) && !continued) {
            self.dismiss_dialog(id);
            return false;
        }
        ctx.dialogs
            .get_mut(&id)
            .unwrap()
            .restore
            .get_or_insert((ctx.focus, ctx.focus_visible));
        true
    }

    /// Closes the dialog `id` as the user's doing: see [`dialog_dismissed`](Self::dialog_dismissed).
    pub(super) fn dismiss_dialog(&mut self, id: Id) {
        self.ctx.dismissed.push(id);
        self.end_dialog(id);
    }

    /// Closes the dialog `id` and gives focus back to the widget that had it before the dialog
    /// showed, if that is still there.
    pub(super) fn end_dialog(&mut self, id: Id) {
        let restore = self.ctx.dialogs.remove(&id).and_then(|state| state.restore);
        let ctx = &mut *self.ctx;
        if ctx.entry_focus.as_ref().is_some_and(|entry| entry.dialog == id) {
            ctx.entry_focus = None;
        }
        // A close and reopen can happen without a layout of the closed dialog in between.
        for state in ctx.scroll.values_mut() {
            if state.viewport_reader == Some(id) {
                state.viewport_reader = None;
            }
            if state.viewport_query == Some(id) {
                state.viewport_query = None;
            }
        }
        let Some((Some(target), visible)) = restore else {
            return;
        };
        if ctx.full_rect_of(target).is_none() {
            return;
        }
        ctx.request_focus(target, ctx.input.keyboard_origin());
        ctx.modal_focus_restored = true;
        // The ring shows only if the keyboard was in use both when it opened and when it closed.
        ctx.focus_visible &= visible;
        // A click on the scrim must not clear it at the end of the pass.
        ctx.focus_claimed = true;
    }

    /// The title and, close under it, the description at the top of a modal panel.
    pub(super) fn modal_header(
        &mut self,
        title: Option<Range<u32>>,
        description: Option<Range<u32>>,
    ) {
        if title.is_none() && description.is_none() {
            return;
        }
        let t = self.ctx.theme;
        self.column().w_fill().gap(t.spacing * 0.75).children(|ui| {
            if let Some(title) = title {
                // Between body text and a heading: the panel is small.
                let size = (t.font_size + t.font_size_heading) / 2.0;
                ui.heading_from(title).text_px(size).font_semibold();
            }
            if let Some(text) = description {
                ui.text_from(text).muted();
            }
        });
    }

    /// How far the dialog `id` is shown, from 0 to 1: it fades in as it opens and out once
    /// closed. At 0 it is not drawn.
    pub(super) fn dialog_shown(&mut self, id: Id, open: bool) -> f32 {
        self.ctx.fade_effect(id, 0, open, REVEAL, MotionEffect::Popup)
    }

    /// How far the floating panel of `key` is shown, from 0 to 1: it fades in as it opens and
    /// out once closed. At 0 it is not drawn.
    pub(crate) fn float_shown(&mut self, key: Id, open: bool) -> f32 {
        self.ctx.fade_effect(key.with("shown"), 0, open, 1.0, MotionEffect::Popup)
    }

    /// Runs `f`, which declares a panel. Once closed, while it fades out, nothing in it takes
    /// input or focus or is told to assistive technology, and focus left in it is gone.
    pub(crate) fn inert_unless<R>(&mut self, open: bool, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        self.inert_unless_with(open, f).0
    }

    /// Like [`Self::inert_unless`], also returning whether focus was inside the closed subtree
    /// and was cleared.
    pub(super) fn inert_unless_with<R>(
        &mut self,
        open: bool,
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> (R, bool) {
        let ctx = &mut *self.ctx;
        let before = (ctx.widgets.len(), ctx.focusables.len(), ctx.access.len());
        let focus = if open { ctx.focus } else { ctx.focus.take() };
        let inert = self.inert;
        self.inert |= !open;
        let result = f(self);
        self.inert = inert;
        let mut cleared = false;
        if !open {
            let ctx = &mut *self.ctx;
            let inside = ctx.widgets[before.0..].iter().any(|&(id, _)| Some(id) == focus);
            ctx.widgets.truncate(before.0);
            ctx.focusables.truncate(before.1);
            ctx.access.truncate(before.2);
            ctx.focus = if inside {
                cleared = true;
                None
            } else {
                focus
            };
        }
        (result, cleared)
    }

    /// The panel of a dialog `width` wide: in the middle of the window, fading and rising in
    /// with `shown`.
    pub(super) fn dialog_panel(&self, width: f32, shown: f32) -> (Place, Style, Option<f32>) {
        let t = self.ctx.theme;
        let (window, _) = self.renderer.logical_size();
        let width = width.min(window - 2.0 * DIALOG_MARGIN).max(0.0);
        let style = self.panel_style(t.spacing * 2.5).w(width).gap(t.spacing * 2.0);
        let style = style.shadow(28, 12, self.modal_shadow());
        let style = style.opacity(shown).offset(0, (1.0 - shown) * DIALOG_RISE);
        (Place::Center, style, Some(DIALOG_MARGIN))
    }

    /// Over the scrim a panel needs a deeper shadow than a popover to stand off it.
    pub(super) fn modal_shadow(&self) -> fui_render::Color {
        let shadow = self.ctx.theme.shadow;
        shadow.alpha((shadow.a * 2.0).min(1.0))
    }

    /// Places a scrim and a modal panel at `place`: the title with the description close under
    /// it, then the content from `f`. The scrim fades with `shown`; once closed the panel takes
    /// no input or focus while it goes.
    pub(super) fn modal<R>(
        &mut self,
        (place, style, margin): (Place, Style, Option<f32>),
        (title, description): (Option<Range<u32>>, Option<Range<u32>>),
        (open, shown): (bool, f32),
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> (R, Id, u32) {
        let t = self.ctx.theme;
        let scrim = Style::default().bg(t.scrim).opacity(shown);
        self.float_layer(Place::Fill, scrim, open, |_| {});
        if open {
            self.ctx.modal = self.ctx.widgets.last().map(|&(_, node)| node);
        }
        let outer = std::mem::replace(&mut self.in_modal, true);
        let body = |ui: &mut Ui<'a>| {
            ui.modal_header(title.clone(), description);
            f(ui)
        };
        // With a margin the panel scrolls what does not fit; without, it is a plain column.
        let (result, id, node) = self.inert_unless(open, |ui| match margin {
            Some(margin) => ui.panel_layer(place, style, margin, body),
            None => ui.float_layer(place, style, true, body),
        });
        self.in_modal = outer;
        let access = self.describe(id, node, accesskit::Role::Dialog);
        access.modal = true;
        if let Some(title) = title {
            access.label = title;
        }
        (result, id, node)
    }
}
