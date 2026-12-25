//! 文本编辑操作：组合输入、替换选区、插入与删除、按词选择、整段设置以及应用编辑命令。

use super::*;

impl<'v> Editor<'v, '_> {
    /// Lays out the composition `preedit`, with the input method's cursor in it, in the text as
    /// committing it would leave it, so that it wraps and scrolls with the rest. That text goes
    /// in `shown`, which the editor shows from here on instead of its value.
    pub(in crate::ui::text_input) fn compose(
        &mut self,
        shown: &'v mut String,
        (preedit, cursor): (&str, Option<(usize, usize)>),
        highlights: &mut [(Range<u32>, Color)],
    ) -> Composition {
        let replaced = self.cursor.selection();
        shown.clear();
        shown.push_str(&self.value[..replaced.start]);
        shown.push_str(preedit);
        shown.push_str(&self.value[replaced.end..]);
        // Without a valid cursor of its own, the caret follows the composition.
        let (from, to) = cursor
            .filter(|&(a, b)| a <= b && preedit.is_char_boundary(a) && preedit.is_char_boundary(b))
            .unwrap_or((preedit.len(), preedit.len()));
        let (start, end) = (replaced.start, replaced.end);
        // Highlights after the composition move with the text they mark.
        let moved = |pos: u32| match pos as usize {
            at if at <= start => pos,
            at if at >= end => (at - end + start + preedit.len()) as u32,
            _ => start as u32,
        };
        for (range, _) in highlights {
            *range = moved(range.start)..moved(range.end);
        }
        self.value = shown;
        self.cursor = Cursor::at(start + to);
        self.goal = None;
        self.relayout();
        Composition {
            range: start..start + preedit.len(),
            converting: start + from..start + to,
        }
    }

    /// Splits the text into lines again, after it changed. A multiline input wraps again only
    /// the paragraphs that changed since its last frame.
    pub(in crate::ui::text_input) fn relayout(&mut self) {
        let Some(width) = self.wrap else {
            self.lines.clear();
            self.lines.push((0, self.value.len()));
            return;
        };
        let layout = &self.layout;
        // The size, which is positive, with the font in its sign.
        let face = layout.size.to_bits() | u32::from(layout.mono) << 31;
        let measure = (face, layout.renderer.font_system().revision());
        let width_of = |s: &str| layout.width(s);
        self.wrapped.measured = self.across;
        (self.wrapped).rewrap(self.value, width, measure, width_of, &mut self.lines);
    }

    /// Replaces `range` of the text with `insert`, puts the caret after it and records the change
    /// in the input's undo history.
    pub(in crate::ui::text_input) fn replace(
        &mut self,
        ctx: &mut Context,
        range: Range<usize>,
        insert: &str,
        join: Join,
    ) {
        self.goal = None;
        let (now, frame) = (ctx.now(), ctx.frames);
        let (history, _) =
            (ctx.histories.entry(self.id)).or_insert_with(|| (History::default(), frame));
        history.replace(self.value, &mut self.cursor, range, insert, join, now);
    }

    /// Replaces the selection with what of `text` fits the length limit. Returns whether the
    /// text changed; pasting nothing keeps the selection.
    pub(super) fn insert(&mut self, ctx: &mut Context, text: &str, join: Join) -> bool {
        if text.is_empty() {
            return false;
        }
        let selection = self.cursor.selection();
        let end = match self.max_length {
            Some(limit) => {
                let kept =
                    self.value.chars().count() - self.value[selection.clone()].chars().count();
                let room = limit.saturating_sub(kept);
                text.char_indices().nth(room).map_or(text.len(), |(i, _)| i)
            }
            None => text.len(),
        };
        let fits = end > 0 || !selection.is_empty();
        if fits {
            self.replace(ctx, selection, &text[..end], join);
        }
        fits
    }

    /// Deletes `range`. Returns whether it held any text.
    pub(super) fn delete(&mut self, ctx: &mut Context, range: Range<usize>, join: Join) -> bool {
        let deletes = !range.is_empty();
        if deletes {
            self.replace(ctx, range, "", join);
        }
        deletes
    }

    /// Selects the word at `pos`. A password is one word, so word boundaries stay hidden.
    pub(super) fn select_word(&mut self, pos: usize) {
        let word = match self.layout.password {
            true => 0..self.value.len(),
            false => edit::word_at(self.value, pos),
        };
        self.cursor = Cursor::span(word.start, word.end);
        self.goal = None;
    }

    /// Replaces the text with one set by assistive technology, within the limits of typing and
    /// pasting. Returns whether the text changed.
    pub(in crate::ui::text_input) fn set(&mut self, ctx: &mut Context, mut text: String) -> bool {
        if text.contains('\r') {
            text = text.replace("\r\n", "\n").replace('\r', "\n");
        }
        if !self.multiline {
            text = text.replace('\n', " ");
        }
        if let Some((end, _)) = self.max_length.and_then(|limit| text.char_indices().nth(limit)) {
            text.truncate(end);
        }
        let changed = *self.value != text;
        if changed {
            self.replace(ctx, 0..self.value.len(), &text, Join::Never);
        }
        changed
    }

    /// Which commands of the edit menu apply, in its order: cut, copy, paste and select all.
    pub(in crate::ui::text_input) fn commands(&self) -> [bool; 4] {
        let (password, read_only) = (self.layout.password, self.read_only);
        let selected = self.cursor.has_selection();
        let all = self.cursor.selection() == (0..self.value.len());
        [
            selected && !password && !read_only,
            selected && !password,
            !read_only,
            !all,
        ]
    }

    /// Runs a command of the edit menu, which only does what [`Self::commands`] allows.
    pub(in crate::ui::text_input) fn command(
        &mut self,
        ctx: &mut Context,
        command: EditCommand,
        response: &mut Response,
    ) {
        if !self.commands()[command as usize] {
            return;
        }
        if matches!(command, EditCommand::Copy | EditCommand::Cut) {
            ctx.clipboard = Some(self.value[self.cursor.selection()].to_owned());
        }
        let edited = match command {
            EditCommand::Cut => self.delete(ctx, self.cursor.selection(), Join::Never),
            EditCommand::Paste => {
                let text = crate::platform::clipboard_text().unwrap_or_default();
                self.insert(ctx, &flatten(&text, self.multiline), Join::Never)
            }
            EditCommand::SelectAll => {
                self.cursor = Cursor::all(self.value);
                self.goal = None;
                false
            }
            EditCommand::Copy => false,
        };
        if command != EditCommand::SelectAll {
            ctx.touch.owner = None;
        }
        if edited {
            self.relayout();
        }
        response.changed |= edited;
        response.pasted |= command == EditCommand::Paste;
    }
}
