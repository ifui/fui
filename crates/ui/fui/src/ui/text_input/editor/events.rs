//! 输入框每帧的事件处理：把指针、触摸、拖放、编辑命令与键盘输入应用到文本和光标上。

use super::*;
use crate::input::KeySet;
use crate::ui::TextMenu;

impl Editor<'_, '_> {
    /// Applies this frame's pointer, touch, dragged-text, edit-command and key input to the text
    /// and caret; returns whether the input is focused and claims editing keys.
    pub(in crate::ui::text_input) fn events(
        &mut self,
        ctx: &mut Context,
        response: &mut Response,
        multiline: bool,
        disabled: bool,
        read_only: bool,
        to_text: impl Fn((f32, f32)) -> (f32, f32) + Copy,
    ) -> bool {
        let id = self.id;
        if let Some(at) = ctx.input.pointer.map(to_text).filter(|_| !disabled) {
            // A click inside the same input while a composition is active abandons the preedit:
            // the OS IME keeps composing at the old caret while the rendered underline would jump
            // to the new click offset. Clear the preedit so both sides start fresh.
            if ctx.input.pressed && ctx.hot == Some(id) && !ctx.input.preedit.is_empty() {
                ctx.input.preedit.clear();
                ctx.input.preedit_cursor = None;
            }
            self.pointer(ctx, id, at);
        }
        if let Some(at) = ctx.input.pointer.map(to_text).filter(|_| response.secondary_clicked) {
            self.secondary(ctx, id, at);
        }
        if !disabled
            && !read_only
            && response.hovered
            && let (Some(text), Some(at)) = (
                ctx.input.dropped_text.clone(),
                ctx.input.pointer.map(to_text),
            )
        {
            response.changed |= self.drop_text(ctx, id, at, &text);
        }
        if !disabled {
            ctx.editables.push(id);
        }
        if ctx.touch.long_press == Some(id)
            && let Some(at) = ctx.input.pointer.map(to_text)
        {
            self.long_press(ctx, id, at);
        }
        let focused = ctx.focus == Some(id) && !disabled;
        if focused && ctx.touch.owner == Some(id) {
            self.touch(ctx, to_text);
        }
        if let Some((_, command)) = ctx.edit_command.take_if(|(target, _)| *target == id) {
            self.command(ctx, command, response);
        }
        if focused {
            ctx.claim_keys(KeySet::EDITING);
        }
        if ctx.tabbed == Some(id) {
            ctx.tabbed = None;
            // Tabbed into, one line is replaced by what is typed next; many keep their caret, as
            // typing over all of them would lose them.
            if !multiline {
                self.cursor = Cursor::all(self.value);
                self.goal = None;
            }
        }
        if focused {
            // No key runs while the OS IME has an active composition: the IME consumes them, and
            // the committed text, caret and selection stay where they are.
            if !ctx.input.preedit.is_empty() {
                ctx.input.widget_keys_mut().clear();
            }
            self.keys(ctx, response);
        }
        if ctx.secondary == Some(id) || ctx.text_menu.is_some_and(|m| m.target == id) {
            let commands = self.commands();
            ctx.text_menu = Some(TextMenu::input(id, commands, ctx.theme));
        }
        focused
    }
}
