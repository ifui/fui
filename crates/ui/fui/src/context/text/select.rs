//! 文本选择、复制、光标位置与行列映射。

use super::*;

impl Context {
    /// Updates label selection and handles copy.
    pub(crate) fn select_text(&mut self, renderer: &Renderer) {
        let node_of = |list: &[(Id, u32)], id| list.iter().find(|(i, _)| *i == id).map(|&(_, n)| n);
        let hit = (self.hot)
            .and_then(|id| Some((id, node_of(&self.selectables, id)?)))
            .zip(self.input.pointer);
        // Keep the selection when pressing a handle or an edit menu.
        let text_menu = self.text_menu.is_some_and(|m| self.menus.contains_key(&m.target));
        let on_menu = text_menu || self.hot.is_some_and(|id| self.touch.contains(id));
        if self.input.pressed && !on_menu {
            self.text_selection = hit.map(|((id, node), at)| {
                let pos = self.text_offset(renderer, node, at);
                let s = self.text_of_node(node);
                let cursor = match self.clicks {
                    2 => {
                        let word = crate::edit::word_at(s, pos);
                        Cursor::span(word.start, word.end)
                    }
                    n if n >= 3 => Cursor::all(s),
                    _ => {
                        let same = self.text_selection.filter(|(i, _)| *i == id);
                        let mut cursor = same.map_or(Cursor::at(pos), |(_, c)| c);
                        cursor.move_to(pos, self.input.shift && same.is_some());
                        cursor
                    }
                };
                (id, cursor)
            });
        }
        // Long press selects the word.
        if let Some(((id, node), at)) =
            hit.filter(|((id, _), _)| self.touch.long_press == Some(*id))
        {
            let pos = self.text_offset(renderer, node, at);
            let word = crate::edit::word_at(self.text_of_node(node), pos);
            let cursor = Cursor::span(word.start, word.end);
            (self.text_selection, self.touch.owner) = (Some((id, cursor)), Some(id));
        }
        // A right click outside the selection selects the word there on Apple platforms, as
        // their text does, for the edit menu it opens.
        if let Some(((id, node), at)) = hit.filter(|((id, _), _)| self.secondary == Some(*id))
            && crate::platform::apple_keys()
        {
            let pos = self.text_offset(renderer, node, at);
            let selected = |&(s, c): &(Id, Cursor)| {
                let range = c.selection();
                s == id && c.has_selection() && (range.start..=range.end).contains(&pos)
            };
            if !self.text_selection.as_ref().is_some_and(selected) {
                let word = crate::edit::word_at(self.text_of_node(node), pos);
                self.text_selection = Some((id, Cursor::span(word.start, word.end)));
            }
        }
        if let Some((id, EditCommand::SelectAll)) = self.edit_command
            && let Some(node) = node_of(&self.selectables, id)
        {
            self.text_selection = Some((id, Cursor::all(self.text_of_node(node))));
            self.edit_command = None;
        }
        let Some((id, mut cursor)) = self.text_selection else {
            return;
        };
        let Some(node) = node_of(&self.selectables, id)
            .filter(|&node| self.layers[node as usize] >= self.modal_floor())
        else {
            self.text_selection = None;
            return;
        };
        if self.active == Some(id)
            && self.dragged()
            && let Some(at) = self.input.pointer
        {
            cursor.move_to(self.text_offset(renderer, node, at), true);
        }
        cursor = cursor.clamp(self.text_of_node(node));
        if self.touch.owner == Some(id)
            && let Some((end, at)) = self.touch.drag
        {
            cursor = move_end(cursor, end, self.text_offset(renderer, node, at));
        }
        if self.edit_command.take_if(|c| *c == (id, EditCommand::Copy)).is_some()
            && cursor.has_selection()
        {
            let text = &self.text_of_node(node)[cursor.selection()];
            self.clipboard = Some(text.to_owned());
            self.touch.owner = None;
        }
        if self.input.keys.contains(&Key::Escape) {
            cursor = Cursor::at(cursor.caret);
        }
        let range = cursor.selection();
        if !range.is_empty() {
            self.claim_keys(KeySet::of(&[Key::Escape, Key::Copy]));
        }
        if self.input.keys.contains(&Key::Copy) && self.focus.is_none() && !range.is_empty() {
            self.clipboard = Some(self.text_of_node(node)[range.clone()].to_owned());
        }
        if self.touch.owner == Some(id) && !range.is_empty() {
            let ends = [(range.start, false), (range.end, true)]
                .map(|(pos, end)| Some(self.text_point(renderer, node, pos, end)));
            let theme = self.theme_of(node as usize);
            self.touch.write(theme, false, ends, false);
        }
        self.text_selection = Some((id, cursor));
        if let Content::Text { selection, .. } | Content::Rich { selection, .. } =
            &mut self.elements[node as usize]
        {
            *selection = range.start as u32..range.end as u32;
        }
    }

    fn text_of_node(&self, node: u32) -> &str {
        match &self.elements[node as usize] {
            Content::Text { text, .. } | Content::Rich { text, .. } => {
                &self.strings[text.start as usize..text.end as usize]
            }
            _ => "",
        }
    }

    /// Window x, line top and bottom of a byte position. At a line break, `end` picks the earlier
    /// line.
    fn text_point(&self, renderer: &Renderer, node: u32, pos: usize, end: bool) -> End {
        let t = self.tree.transform_of(node as usize);
        let (x, top, bottom) = if let Some(laid) = self.laid(node) {
            laid.point(renderer.font_system(), pos, end)
        } else if let Some(rows) = self.text_rows(node) {
            let lines = rows.lines();
            let at = rows.start + pos;
            let index = (lines.iter())
                .position(|&(_, b)| {
                    if end {
                        at <= b as usize
                    } else {
                        at < b as usize
                    }
                })
                .unwrap_or(lines.len() - 1);
            let x = rows.row(renderer, index).caret_x(renderer.font_system(), at);
            let y = rows.top + index as f32 * rows.advance;
            (x, y, y + rows.line)
        } else {
            return (0.0, 0.0, 0.0);
        };
        (
            t.x + x * t.scale,
            t.y + top * t.scale,
            t.y + bottom * t.scale,
        )
    }

    /// Nearest byte position to a window point.
    fn text_offset(&self, renderer: &Renderer, node: u32, at: (f32, f32)) -> usize {
        let (x, y) = self.tree.transform_of(node as usize).inverse_point(at);
        if let Some(laid) = self.laid(node) {
            return laid.offset(renderer.font_system(), (x, y));
        }
        let Some(rows) = self.text_rows(node) else {
            return 0;
        };
        // Negative becomes 0: above the top is the first line.
        let last = rows.lines().len() - 1;
        let index = (((y - rows.top) / rows.advance).floor() as usize).min(last);
        rows.row(renderer, index).offset(renderer.font_system(), x) - rows.start
    }

    /// `None` if not a text node.
    fn text_rows(&self, node: u32) -> Option<TextRows<'_>> {
        let Content::Text {
            text,
            font,
            lines,
            metrics,
            align,
            ellipsis,
            ..
        } = &self.elements[node as usize]
        else {
            return None;
        };
        let face = *font;
        let n = &self.tree.nodes[node as usize];
        Some(TextRows {
            strings: &self.strings,
            start: text.start as usize,
            whole: (text.start, text.end),
            lines: &self.lines[lines.start as usize..lines.end as usize],
            face,
            align: *align,
            ellipsis: *ellipsis,
            left: n.rect.x + n.style.padding.left,
            top: n.rect.y + n.style.padding.top,
            inner: n.rect.w - n.style.padding.left - n.style.padding.right,
            line: metrics.line,
            advance: metrics.advance,
        })
    }
}

/// Laid-out lines of a text node, for mapping bytes and coordinates.
struct TextRows<'c> {
    strings: &'c str,
    /// Start of the text in `strings`.
    start: usize,
    /// Range of the whole text: the only line when unwrapped.
    whole: (u32, u32),
    /// Line ranges in `strings`, empty when unwrapped.
    lines: &'c [(u32, u32)],
    face: Font,
    align: crate::style::Align,
    ellipsis: bool,
    /// Content top left and width, in window coordinates.
    left: f32,
    top: f32,
    inner: f32,
    /// Line height and gap.
    line: f32,
    advance: f32,
}

impl TextRows<'_> {
    fn lines(&self) -> &[(u32, u32)] {
        if self.lines.is_empty() {
            std::slice::from_ref(&self.whole)
        } else {
            self.lines
        }
    }

    /// A row's range in `strings`, direction and starting x.
    fn row(&self, renderer: &Renderer, row: usize) -> Row<'_> {
        let (a, b) = self.lines()[row];
        let (a, b) = (a as usize, b as usize);
        let whole_end = self.whole.1 as usize;
        let text = &self.strings[self.start..whole_end];
        let mut paragraphs = crate::wrap::Paragraphs::new(text);
        let prose = paragraphs.range(a - self.start);
        let dir = paragraphs.dir(a - self.start);
        let prose = self.start + prose.start..self.start + prose.end;
        let fonts = renderer.font_system();
        let shaped =
            a >= prose.start && b <= prose.end && prose.len() <= crate::wrap::PARAGRAPH_LIMIT;
        let marker = match self.ellipsis && row + 1 == self.lines().len() {
            true => fonts.measure(self.face, crate::wrap::ELLIPSIS),
            false => 0.0,
        };
        let (_, offset) = crate::wrap::label_offsets(
            self.align,
            self.inner,
            dir,
            || match shaped {
                true => {
                    let text = &self.strings[prose.clone()];
                    fonts.measure_row(self.face, text, a - prose.start..b - prose.start, dir)
                }
                false => match (self.face.letter_spacing != 0.0).then_some(dir) {
                    Some(dir) => fonts.measure_line(self.face, &self.strings[a..b], dir),
                    None => fonts.measure(self.face, &self.strings[a..b]),
                },
            },
            marker,
        );
        Row {
            strings: self.strings,
            a,
            b,
            dir,
            x: self.left + offset,
            face: self.face,
            start: prose.start,
            end: prose.end,
            shaped,
        }
    }
}

/// A row of a text node, and the paragraph it is drawn in.
struct Row<'s> {
    /// All the strings the text is in.
    strings: &'s str,
    /// The row's byte range in the strings.
    a: usize,
    b: usize,
    dir: Direction,
    /// Window x of the row's left edge.
    x: f32,
    face: Font,
    /// The range of the paragraph the row belongs to, in the strings.
    start: usize,
    end: usize,
    /// Whether the paragraph is shaped as one line for its rows.
    shaped: bool,
}

impl Row<'_> {
    /// The window x of byte `at`, cut to the row.
    fn caret_x(&self, fonts: &FontSystem, at: usize) -> f32 {
        let at = at.clamp(self.a, self.b);
        let x = match self.shaped {
            true => {
                let text = &self.strings[self.start..self.end];
                let range = self.a - self.start..self.b - self.start;
                fonts.caret_x_row(self.face, text, range, self.dir, at - self.start)
            }
            false => fonts.caret_x(
                self.face,
                &self.strings[self.a..self.b],
                self.dir,
                at - self.a,
            ),
        };
        self.x + x
    }

    /// The byte nearest to window x, in the row's part of the strings.
    fn offset(&self, fonts: &FontSystem, x: f32) -> usize {
        match self.shaped {
            true => {
                let text = &self.strings[self.start..self.end];
                let range = self.a - self.start..self.b - self.start;
                self.start + fonts.index_at_row(self.face, text, range, self.dir, x - self.x)
            }
            false => {
                self.a
                    + fonts.index_at(
                        self.face,
                        &self.strings[self.a..self.b],
                        self.dir,
                        x - self.x,
                    )
            }
        }
    }
}
