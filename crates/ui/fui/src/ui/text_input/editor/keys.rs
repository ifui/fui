//! 键盘导航：按字符、词、行与段落移动光标、扩展选区、上下移动并保持期望列，以及把按键转换成编辑命令。

use super::*;

impl<'v> Editor<'v, '_> {
    /// Applies what was typed and the keys pressed this frame, and records a change or a
    /// submission in `response`.
    pub(in crate::ui::text_input) fn keys(&mut self, ctx: &mut Context, response: &mut Response) {
        let (multiline, read_only, password) =
            (self.multiline, self.read_only, self.layout.password);
        let mut changed = false;
        // Reported apart from the text, which an image on the clipboard leaves empty.
        let pasted = ctx.input.widget_pasted();
        response.pasted |= !read_only && pasted;
        if !read_only {
            // A paste is an undo step of its own; typed text joins the typing before it.
            let join = if pasted { Join::Never } else { Join::Typing };
            let text = std::mem::take(ctx.input.widget_text_mut());
            if self.insert(ctx, &flatten(&text, multiline), join) {
                changed = true;
                self.relayout();
            }
            *ctx.input.widget_text_mut() = text;
        }
        let shift = ctx.input.shift;
        for i in 0..ctx.input.widget_keys().len() {
            let key = ctx.input.widget_keys()[i];
            let edited = match key {
                Key::Backspace | Key::Delete | Key::Cut | Key::Undo | Key::Redo if read_only => {
                    false
                }
                Key::Enter if multiline && read_only => false,
                Key::Backspace => {
                    let range = edit::backward(self.value, self.cursor);
                    self.delete(ctx, range, Join::Deleting)
                }
                Key::Delete => {
                    let range = edit::forward(self.value, self.cursor);
                    self.delete(ctx, range, Join::Deleting)
                }
                Key::Cut if self.cursor.has_selection() && !password => {
                    ctx.clipboard = Some(self.value[self.cursor.selection()].to_owned());
                    self.delete(ctx, self.cursor.selection(), Join::Never)
                }
                Key::Enter if multiline => self.insert(ctx, "\n", Join::Typing),
                Key::Undo | Key::Redo => {
                    let (value, cursor) = (&mut *self.value, &mut self.cursor);
                    ctx.histories.get_mut(&self.id).is_some_and(|(history, _)| match key {
                        Key::Undo => history.undo(value, cursor),
                        _ => history.redo(value, cursor),
                    })
                }
                _ => false,
            };
            if edited {
                changed = true;
                self.goal = None;
                self.relayout();
                continue;
            }
            self.navigate(ctx, key, shift, response);
        }
        response.changed |= changed;
    }

    /// Moves the caret or the selection for `key`, or runs the key's command.
    pub(super) fn navigate(
        &mut self,
        ctx: &mut Context,
        key: Key,
        shift: bool,
        response: &mut Response,
    ) {
        let (value, password) = (&*self.value, self.layout.password);
        let caret = self.cursor.caret;
        let row = Layout::row_of(&self.lines, caret, self.cursor.affinity);
        let line = self.lines[row];
        // Only a vertical move keeps the preferred column; any other move sets it aside.
        let vertical = self.multiline && matches!(key, Key::Up | Key::Down);
        let moving = matches!(
            key,
            Key::Left
                | Key::Right
                | Key::WordLeft
                | Key::WordRight
                | Key::Home
                | Key::End
                | Key::Up
                | Key::Down
                | Key::SelectAll
        );
        if moving && !vertical {
            self.goal = None;
        }
        match key {
            Key::Left | Key::Right if self.cursor.has_selection() && !shift => {
                // Each end is drawn against the selected text, at the edge of the selection.
                let range = self.cursor.selection();
                let (x0, y0) =
                    self.layout.point(value, &self.lines, (range.start, Affinity::After));
                let (x1, y1) = self.layout.point(value, &self.lines, (range.end, Affinity::Before));
                let left_is_start = if y0 == y1 {
                    x0 <= x1
                } else {
                    !crate::wrap::paragraph_dir(value, range.start).is_rtl()
                };
                let (pos, side) = match left_is_start == (key == Key::Left) {
                    true => (range.start, Affinity::After),
                    false => (range.end, Affinity::Before),
                };
                self.cursor.move_to_side(pos, side, false);
            }
            Key::WordLeft if password => self.cursor.move_to(0, shift),
            Key::WordRight if password => self.cursor.move_to(value.len(), shift),
            Key::Left | Key::Right | Key::WordLeft | Key::WordRight => {
                let right = matches!(key, Key::Right | Key::WordRight);
                let word = matches!(key, Key::WordLeft | Key::WordRight);
                let from = (caret, self.cursor.affinity);
                let (next, side) = self.layout.horizontal(value, &self.lines, from, right, word);
                self.cursor.move_to_side(next, side, shift);
            }
            Key::Home => self.cursor.move_to(line.0, shift),
            Key::End => {
                // A soft wrap shares its index between two rows: stay at the end of this one.
                let wrapped = self.lines.get(row + 1).is_some_and(|next| next.0 == line.1);
                let side = if wrapped {
                    Affinity::RowEnd
                } else {
                    Affinity::Before
                };
                self.cursor.move_to_side(line.1, side, shift);
            }
            Key::Up | Key::Down if self.multiline => {
                let (x, y) = self.caret_point();
                // A short row clamps the caret, not the column the next row is entered at.
                let x = *self.goal.get_or_insert(x);
                let dy = if key == Key::Up { -1.0 } else { 1.0 };
                let target = y + self.layout.advance * (dy + 0.5);
                let (pos, side) = if target < 0.0 {
                    (0, Affinity::Before)
                } else if target >= self.lines.len() as f32 * self.layout.advance {
                    (value.len(), Affinity::Before)
                } else {
                    self.offset((x, target))
                };
                self.cursor.move_to_side(pos, side, shift);
            }
            Key::Up => self.cursor.move_to(0, shift),
            Key::Down => self.cursor.move_to(value.len(), shift),
            Key::SelectAll => self.cursor = Cursor::all(value),
            Key::Copy if self.cursor.has_selection() && !password => {
                ctx.clipboard = Some(value[self.cursor.selection()].to_owned());
            }
            // A multiline Enter that could not insert a newline submits nothing.
            Key::Enter => response.submitted |= !self.multiline,
            // With something open to close, such as a list under the text, Escape is for that.
            Key::Escape if !ctx.has_closer() => ctx.focus = None,
            _ => {}
        }
    }
}
