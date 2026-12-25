//! 几何换算：光标的位置与矩形、文本区内的点换算为字节位置、文本可见范围，以及把光标滚动到可见区域。

use super::*;

impl<'v> Editor<'v, '_> {
    /// The position of `pos` from the text area's top left, before scrolling.
    pub(in crate::ui::text_input) fn point(&self, pos: usize) -> (f32, f32) {
        self.inside(self.layout.point(self.value, &self.lines, (pos, Affinity::Before)))
    }

    /// The position of the caret, drawn against its side, from the text area's top left.
    pub(in crate::ui::text_input) fn caret_point(&self) -> (f32, f32) {
        let Cursor {
            caret, affinity, ..
        } = self.cursor;
        self.inside(self.layout.point(self.value, &self.lines, (caret, affinity)))
    }

    /// Keeps a position of a wrapped input at its right edge, which spaces at the end of a line
    /// hang past.
    pub(super) fn inside(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let edge = self.wrap.map_or(f32::INFINITY, |width| (width - CARET).max(0.0));
        (x.min(edge), y)
    }

    /// The byte position nearest `at`, from the text area's top left, before scrolling, and the
    /// side its caret is drawn against.
    pub(super) fn offset(&self, at: (f32, f32)) -> (usize, Affinity) {
        self.layout.offset(self.value, &self.lines, at)
    }

    /// How far the text scrolls, across and down, with room for the caret at the end of a line. A
    /// wrapped input scrolls only down, so a long text is not measured across.
    pub(in crate::ui::text_input) fn extent(&self) -> (f32, f32) {
        match self.multiline {
            true => {
                let across = if self.across {
                    self.wrapped.widest() + CARET
                } else {
                    0.0
                };
                (across, self.lines.len() as f32 * self.layout.advance)
            }
            false => (
                self.layout.shown_width(self.value) + CARET,
                self.layout.advance,
            ),
        }
    }

    /// Scrolls so that the caret at `caret` stays inside a `view` of this size; `line` is the
    /// caret's height.
    pub(in crate::ui::text_input) fn scroll_to(
        &self,
        caret: (f32, f32),
        scroll: (f32, f32),
        view: (f32, f32),
        line: f32,
    ) -> (f32, f32) {
        if view.0 <= 0.0 || view.1 <= 0.0 {
            return scroll;
        }
        let fit = |pos: f32, len: f32, scroll: f32, extent: f32, view: f32| {
            let scroll = scroll.min(pos).max(pos + len - view);
            scroll.min((extent - view).max(0.0)).max(0.0)
        };
        let extent = self.extent();
        let x = match self.across {
            // Moved to the left out of view, among lines, to where the start of the line shows
            // it: from the start, rather than with the line scrolled away before it.
            true if self.multiline && caret.0 < scroll.0 && caret.0 + CARET <= view.0 => 0.0,
            true => fit(caret.0, CARET, scroll.0, extent.0, view.0),
            false => 0.0,
        };
        let y = match self.multiline {
            true => fit(caret.1, line, scroll.1, extent.1, view.1),
            false => 0.0,
        };
        (x, y)
    }
}
