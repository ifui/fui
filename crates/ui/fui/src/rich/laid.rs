//! 已布局段落的坐标映射：在窗口坐标与段落内字节位置之间互相换算（偏移、光标点与行范围）。

use super::*;

/// A laid-out paragraph, for mapping between bytes and window positions.
pub(crate) struct Laid<'c> {
    pub(crate) strings: &'c str,
    /// The paragraph's runs, the first of which is `first_run` in `Context::runs`.
    pub(crate) runs: &'c [Run],
    pub(crate) first_run: u32,
    pub(crate) pieces: &'c [Piece],
    pub(crate) lines: &'c [(u32, u32)],
    /// Start of the paragraph in `strings`.
    pub(crate) start: usize,
    /// Content top left, in window coordinates.
    pub(crate) left: f32,
    pub(crate) top: f32,
    pub(crate) line: f32,
    pub(crate) advance: f32,
}

impl Laid<'_> {
    fn row_pieces(&self, row: usize) -> &[Piece] {
        let row = row as u32;
        let from = self.pieces.partition_point(|p| p.row < row);
        let to = self.pieces.partition_point(|p| p.row <= row);
        &self.pieces[from..to]
    }

    fn font(&self, piece: &Piece) -> Font {
        self.runs[(piece.run - self.first_run) as usize].look.font
    }

    /// Returns the nearest byte position, from the paragraph's start, to the window point.
    pub(crate) fn offset(&self, fonts: &FontSystem, (x, y): (f32, f32)) -> usize {
        let last = self.lines.len().saturating_sub(1);
        // Above the top is the first line.
        let row = (((y - self.top) / self.advance).floor().max(0.0) as usize).min(last);
        let Some(&(a, _)) = self.lines.get(row) else {
            return 0;
        };
        let pieces = self.row_pieces(row);
        let x = x - self.left;
        // The piece under x, else the nearest one.
        let Some(piece) = pieces.iter().find(|p| x < p.span().1).or(pieces.last()) else {
            return a as usize - self.start;
        };
        let s = &self.strings[piece.range()];
        let at = match s {
            "\t" => usize::from((x - piece.x > piece.w / 2.0) != piece.rtl),
            _ => fonts.index_at(self.font(piece), s, piece.dir(), x - piece.x),
        };
        piece.text.0 as usize + at - self.start
    }

    /// Returns the window x, line top and bottom of byte `pos` from the paragraph's start. At a
    /// line break, `end` picks the earlier line.
    pub(crate) fn point(&self, fonts: &FontSystem, pos: usize, end: bool) -> (f32, f32, f32) {
        let at = (self.start + pos) as u32;
        let row = (self.lines.iter())
            .position(|&(_, b)| if end { at <= b } else { at < b })
            .unwrap_or(self.lines.len().saturating_sub(1));
        let y = self.top + row as f32 * self.advance;
        let pieces = self.row_pieces(row);
        let inside = |p: &&Piece| p.text.0 < at && at <= p.text.1;
        let starting = |p: &&Piece| p.text.0 == at;
        let x = match pieces.iter().find(inside).or_else(|| pieces.iter().find(starting)) {
            Some(p) => {
                let s = &self.strings[p.range()];
                let index = (at - p.text.0) as usize;
                p.x + match s {
                    "\t" => p.tab_x(index),
                    _ => fonts.caret_x(self.font(p), s, p.dir(), index),
                }
            }
            None => pieces.first().map_or(0.0, |p| p.span().0),
        };
        (self.left + x, y, y + self.line)
    }
}
