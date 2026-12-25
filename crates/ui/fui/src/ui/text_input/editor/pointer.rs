//! 指针与触摸交互：按下定位光标、拖拽选择、长按选词、双击与右键选词，以及拖放文字到输入框。

use super::*;

impl<'v> Editor<'v, '_> {
    /// A press places the caret, a double click selects a word, a triple click everything, and
    /// a drag extends the selection. `at` is the pointer in the text area.
    pub(in crate::ui::text_input) fn pointer(&mut self, ctx: &mut Context, id: Id, at: (f32, f32)) {
        if ctx.input.pressed && ctx.hot == Some(id) {
            ctx.focus = Some(id);
            ctx.focus_claimed = true;
            ctx.focus_visible = false;
            self.goal = None;
            let (pos, side) = self.offset(at);
            match ctx.clicks {
                2 => self.select_word(pos),
                n if n >= 3 => self.cursor = Cursor::all(self.value),
                _ => self.cursor.move_to_side(pos, side, ctx.input.shift),
            }
        } else if ctx.active == Some(id) && ctx.dragged() {
            self.goal = None;
            let (pos, side) = self.offset(at);
            self.cursor.move_to_side(pos, side, true);
        }
    }

    /// A long press at `at` selects the word there and shows the touch handles.
    pub(in crate::ui::text_input) fn long_press(
        &mut self,
        ctx: &mut Context,
        id: Id,
        at: (f32, f32),
    ) {
        let (pos, _) = self.offset(at);
        self.select_word(pos);
        (ctx.focus, ctx.touch.owner) = (Some(id), Some(id));
    }

    /// A right click outside the selection selects the word there on Apple platforms, as their
    /// text fields do, and puts the caret there elsewhere, for the edit menu it opens.
    pub(in crate::ui::text_input) fn secondary(
        &mut self,
        ctx: &mut Context,
        id: Id,
        at: (f32, f32),
    ) {
        (ctx.focus, ctx.focus_claimed, ctx.focus_visible) = (Some(id), true, false);
        let (pos, side) = self.offset(at);
        let selection = self.cursor.selection();
        if self.cursor.has_selection() && (selection.start..=selection.end).contains(&pos) {
            return;
        }
        self.goal = None;
        match crate::platform::apple_keys() {
            true => self.select_word(pos),
            false => self.cursor.move_to_side(pos, side, false),
        }
    }

    /// Text dropped from another program goes in at `at`, as an undo step of its own, and the
    /// input takes focus. Returns whether the text changed.
    pub(in crate::ui::text_input) fn drop_text(
        &mut self,
        ctx: &mut Context,
        id: Id,
        at: (f32, f32),
        text: &str,
    ) -> bool {
        (ctx.focus, ctx.focus_claimed, ctx.focus_visible) = (Some(id), true, false);
        let (pos, side) = self.offset(at);
        self.cursor.move_to_side(pos, side, false);
        self.goal = None;
        let inserted = self.insert(ctx, &flatten(text, self.multiline), Join::Never);
        if inserted {
            self.relayout();
        }
        inserted
    }

    /// Follows a dragged selection handle. `to_text` maps a window position into the text area.
    pub(in crate::ui::text_input) fn touch(
        &mut self,
        ctx: &Context,
        to_text: impl Fn((f32, f32)) -> (f32, f32),
    ) {
        if let Some((end, at)) = ctx.touch.drag {
            self.cursor = move_end(self.cursor, end, self.offset(to_text(at)).0);
            self.goal = None;
        }
    }
}
