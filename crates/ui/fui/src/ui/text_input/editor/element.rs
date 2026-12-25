//! `Editor` 的元素内容组装：把输入的值、占位符、输入法预编辑、选区与光标整理成绘制内容，并回传可视行与光标位置。

use super::*;

impl<'v> Editor<'v, '_> {
    /// Returns what the input draws: its text or `placeholder`, the composition of an input
    /// method, the lines, the caret and the selection. Also returns the text shown, whether it is
    /// the placeholder, and the caret in the text area. The lines go back to the context for the
    /// next input.
    pub(in crate::ui::text_input) fn element(
        &mut self,
        ui: &mut Ui<'_>,
        (placeholder, highlights): (Range<u32>, Range<u32>),
        (focused, caret, composition): (bool, bool, Option<&Composition>),
        caret_point: (f32, f32),
        scroll: (f32, f32),
    ) -> (Content, Range<u32>, bool, Rect) {
        let (value, password) = (self.value.as_str(), self.layout.password);
        let lines = std::mem::take(&mut self.lines);
        let placeholder_shown = value.is_empty();
        // A password shows a dot per character: positions count dots.
        let shown = |pos: usize| match password {
            true => value[..pos].chars().count() * DOT.len(),
            false => pos,
        };
        let text = if placeholder_shown {
            placeholder
        } else if password {
            masked(value, |dots| ui.push_text(dots))
        } else {
            ui.push_text(value)
        };
        let within = |r: &Range<usize>| shown(r.start) as u32..shown(r.end) as u32;
        let (preedit, converting) =
            composition.map_or((0..0, 0..0), |c| (within(&c.range), within(&c.converting)));
        let ctx = &mut *ui.ctx;
        let first = ctx.input_lines.len() as u32;
        if placeholder_shown {
            ctx.input_lines.push((text.start, text.end));
        } else {
            let base = text.start;
            let absolute =
                lines.iter().map(|&(a, b)| (base + shown(a) as u32, base + shown(b) as u32));
            ctx.input_lines.extend(absolute);
        }
        let line_range = first..ctx.input_lines.len() as u32;
        match self.wrap {
            Some(_) => {
                let wrapped = std::mem::take(&mut self.wrapped);
                ctx.wraps.insert(self.id, (wrapped, lines, ctx.frames));
            }
            None => ctx.scratch_lines = lines,
        }
        let selection = if placeholder_shown {
            0..0
        } else {
            within(&self.cursor.selection())
        };
        let caret_at = if placeholder_shown {
            (0.0, 0.0)
        } else {
            (caret_point.0 - scroll.0, caret_point.1 - scroll.1)
        };
        let caret_rect = Rect::new(caret_at.0, caret_at.1, 1.0, self.layout.advance);
        let element = Content::Input {
            text: text.clone(),
            preedit,
            converting,
            selection,
            lines: line_range,
            // Over a password's dots, they would tell where its characters are.
            highlights: match placeholder_shown || password {
                true => 0..0,
                false => highlights,
            },
            caret_at,
            scroll,
            advance: self.layout.advance,
            placeholder: placeholder_shown,
            focused,
            caret,
            size: self.layout.size,
            mono: self.layout.mono,
        };
        (element, text, placeholder_shown, caret_rect)
    }
}
