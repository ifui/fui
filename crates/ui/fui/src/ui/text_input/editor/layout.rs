//! 文本输入的度量与布局：字体测量、双向文本行、密码掩码、软换行，以及行内坐标与光标位置的互换。

use super::*;

pub(in crate::ui::text_input) struct Layout<'r> {
    pub(in crate::ui::text_input) renderer: &'r Renderer,
    pub(in crate::ui::text_input) size: f32,
    pub(in crate::ui::text_input) advance: f32,
    /// Width of the text area a line is placed in, in logical pixels.
    pub(in crate::ui::text_input) area_width: f32,
    /// Measured as dots; positions remain byte positions in the real text.
    pub(in crate::ui::text_input) password: bool,
    /// In the monospace font.
    pub(in crate::ui::text_input) mono: bool,
}

impl Layout<'_> {
    pub(super) fn width(&self, s: &str) -> f32 {
        self.renderer.font_system().measure(self.face(), s)
    }

    /// The line `pos` is on: the last one starting at or before it.
    pub(super) fn line_of(lines: &[(usize, usize)], pos: usize) -> usize {
        lines.partition_point(|&(start, _)| start <= pos).saturating_sub(1)
    }

    /// The row a caret at `pos` is drawn on, where a soft wrap shares `pos` between two rows: the
    /// earlier one for an `affinity` of `RowEnd`, otherwise the later one as `line_of`.
    pub(super) fn row_of(lines: &[(usize, usize)], pos: usize, affinity: Affinity) -> usize {
        let row = Self::line_of(lines, pos);
        match affinity == Affinity::RowEnd && row > 0 && lines[row - 1].1 == pos {
            true => row - 1,
            false => row,
        }
    }

    pub(super) fn face(&self) -> Font {
        match self.mono {
            true => Font::mono(self.size),
            false => Font::ui(self.size),
        }
    }

    pub(super) fn shown_width(&self, text: &str) -> f32 {
        if self.password {
            masked(text, |dots| self.width(dots))
        } else {
            self.width(text)
        }
    }

    /// How far `line`, drawn in `dir`, is inset from the text area's left edge: nothing running
    /// left to right, and the room its line leaves when it runs right to left.
    fn align_left(&self, line: &str, dir: Direction) -> f32 {
        if !dir.is_rtl() {
            return 0.0;
        }
        let used = self.renderer.font_system().measure_line(self.face(), line, dir);
        crate::wrap::align_offset(
            crate::style::Align::Start,
            (self.area_width - used).max(0.0),
            dir,
        )
    }

    /// Moves to the next visual grapheme or word in the direction of the key, from `pos` drawn
    /// against its `affinity` side. Returns the new position and the side its caret is drawn
    /// against.
    pub(super) fn horizontal(
        &self,
        text: &str,
        lines: &[(usize, usize)],
        (pos, affinity): (usize, Affinity),
        right: bool,
        word: bool,
    ) -> (usize, Affinity) {
        let mut row = Self::row_of(lines, pos, affinity);
        // A row drawn in logical order moves logically, as long as the caret stays on it or lands
        // on another such row; otherwise it must enter that row by its painted edge.
        let visual = |row: usize| bidi(text, lines[row]);
        if self.password || !visual(row) {
            let next = match (right, word) {
                (true, true) => edit::next_word(text, pos),
                (false, true) => edit::prev_word(text, pos),
                (true, false) => edit::next_grapheme(text, pos),
                (false, false) => edit::prev_grapheme(text, pos),
            };
            let landed = Self::line_of(lines, next);
            if self.password || landed == row || !visual(landed) {
                return (next, Affinity::Before);
            }
        }

        // Whether a line break, not a soft wrap, separates row `r` from the next.
        let broken = |r: usize| text[lines[r].1..lines[r + 1].0].contains(['\n', '\r']);
        // The first and last rows of the paragraph row `r` is in.
        let paragraph = |r: usize| {
            let (mut first, mut last) = (r, r);
            while first > 0 && !broken(first - 1) {
                first -= 1;
            }
            while last + 1 < lines.len() && !broken(last) {
                last += 1;
            }
            (first, last)
        };
        // Right moves down the text when the text starts left to right, and up otherwise.
        let ahead = right != crate::wrap::paragraph_dir(text, 0).is_rtl();
        // On the caret's row, start from where it is painted; on the next rows, from the edge
        // the caret enters by, so that the nearest stop is the one painted closest to that edge.
        let mut from = None;
        loop {
            let (start, end) = lines[row];
            let line = &text[start..end];
            let dir = crate::wrap::paragraph_dir(text, start);
            let at = pos.clamp(start, end) - start;
            let x = from.unwrap_or_else(|| self.caret_x(line, dir, at, affinity));
            // A soft wrap shares its offset between two rows, and the caret there is painted on
            // the following one, wherever that row's bidi order puts it: reach it only by entering
            // that row. Nor does entering a row land on the caret's own offset.
            let shared = lines.get(row + 1).is_some_and(|next| next.0 == end);
            let skip =
                |i: usize| (shared && i == line.len()) || (from.is_some() && start + i == pos);
            if let Some((next, side)) = self.visual_neighbor(line, dir, x, right, word, skip) {
                return (start + next, side);
            }
            // An empty line has no stops to compare but its start.
            if from.is_some() && line.is_empty() && start != pos {
                return (start, Affinity::Before);
            }
            // Within a paragraph the key goes on to the row its direction leads to.
            let down = right != dir.is_rtl();
            let within = if down {
                (row + 1 < lines.len() && !broken(row)).then(|| row + 1)
            } else {
                (row > 0 && !broken(row - 1)).then(|| row - 1)
            };
            row = match within {
                Some(next) => next,
                // At the paragraph's end it moves to the next paragraph in the text's direction,
                // whatever that paragraph's own direction, so paragraphs of both directions
                // cannot send the caret back and forth. It enters by the end from which the key
                // crosses that paragraph.
                None => {
                    let (first, last) = paragraph(row);
                    let next = if ahead {
                        Some(last + 1)
                    } else {
                        first.checked_sub(1)
                    };
                    let Some(next) = next.filter(|&next| next < lines.len()) else {
                        return (pos, affinity);
                    };
                    let (first, last) = paragraph(next);
                    let dir = crate::wrap::paragraph_dir(text, lines[next].0);
                    if right != dir.is_rtl() { first } else { last }
                }
            };
            from = Some(if right {
                f32::NEG_INFINITY
            } else {
                f32::INFINITY
            });
        }
    }

    /// The stop nearest `from` in the direction of the key, and the side its caret is drawn
    /// against.
    ///
    /// Each boundary of `line` is a stop against the character before it and one against the
    /// character after it. They are drawn apart where those characters are, as where the
    /// direction changes, and there every place on screen is a stop. Where two stops share a
    /// place, the key stops against the character it just crossed, on that character's far side.
    fn visual_neighbor(
        &self,
        line: &str,
        dir: Direction,
        from: f32,
        right: bool,
        word: bool,
        skip: impl Fn(usize) -> bool,
    ) -> Option<(usize, Affinity)> {
        const SAME: f32 = 1.0 / 1024.0;
        let fonts = self.renderer.font_system();
        let mut stops = if word {
            let mut stops = vec![0];
            stops.extend(
                line.split_word_bound_indices()
                    .filter(|(_, part)| part.chars().any(char::is_alphanumeric))
                    .map(|(i, part)| {
                        if right != Direction::of(part).is_rtl() {
                            i + part.len()
                        } else {
                            i
                        }
                    }),
            );
            stops.sort_unstable();
            stops.dedup();
            stops
        } else {
            line.grapheme_indices(true).map(|(i, _)| i).collect()
        };
        stops.push(line.len());
        stops.retain(|&i| !skip(i));
        // The nearest stop: its x, whether it is on the far side of its character, and itself.
        let mut best: Option<(f32, bool, usize, Affinity)> = None;
        fonts.clusters(self.face(), line, dir, |cluster| {
            let (a, b) = (cluster.range.start, cluster.range.end);
            let first = stops.partition_point(|&i| i < a);
            let last = stops.partition_point(|&i| i <= b);
            let count = line[a..b].graphemes(true).count().max(1);
            for &i in &stops[first..last] {
                // A cluster's start is against it, its end and inner boundaries before them.
                let side = if i == a && a < b {
                    Affinity::After
                } else {
                    Affinity::Before
                };
                // Split it as the shaper does, by grapheme cluster, so a caret inside a
                // multi-codepoint cluster lands where the cluster's own edge puts it.
                let fraction = line[a..i].graphemes(true).count() as f32 / count as f32;
                let fraction = if cluster.rtl {
                    1.0 - fraction
                } else {
                    fraction
                };
                let x = cluster.x + cluster.width * fraction;
                if (if right { x - from } else { from - x }) <= SAME {
                    continue;
                }
                let far = if right {
                    x >= cluster.x + cluster.width - SAME
                } else {
                    x <= cluster.x + SAME
                };
                let better = best.is_none_or(|(best_x, best_far, ..)| {
                    let nearer = if right {
                        x < best_x - SAME
                    } else {
                        x > best_x + SAME
                    };
                    nearer || ((x - best_x).abs() <= SAME && far && !best_far)
                });
                if better {
                    best = Some((x, far, i, side));
                }
            }
        });
        best.map(|(.., i, side)| (i, side))
    }

    /// The caret x at byte `at` of `line`, drawn against its `affinity` side.
    fn caret_x(&self, line: &str, dir: Direction, at: usize, affinity: Affinity) -> f32 {
        let fonts = self.renderer.font_system();
        if affinity == Affinity::After && at < line.len() {
            let mut after = None;
            fonts.clusters(self.face(), line, dir, |cluster| {
                if cluster.range.start == at {
                    after = Some(match cluster.rtl {
                        true => cluster.x + cluster.width,
                        false => cluster.x,
                    });
                }
            });
            if let Some(x) = after {
                return x;
            }
        }
        fonts.caret_x(self.face(), line, dir, at)
    }

    /// The position of `pos`, drawn against its `affinity` side, from the text area's top left,
    /// before scrolling.
    pub(super) fn point(
        &self,
        text: &str,
        lines: &[(usize, usize)],
        (pos, affinity): (usize, Affinity),
    ) -> (f32, f32) {
        if self.password {
            let at = text[..pos.min(text.len())].chars().count() * DOT.len();
            let fonts = self.renderer.font_system();
            let x = masked(text, |dots| {
                fonts.caret_x(self.face(), dots, crate::wrap::paragraph_dir(dots, 0), at)
            });
            return (x, 0.0);
        }
        let i = Self::row_of(lines, pos, affinity);
        let (start, end) = lines[i];
        let dir = crate::wrap::paragraph_dir(text, start);
        let at = pos.clamp(start, end) - start;
        let line = &text[start..end];
        let left = self.align_left(line, dir);
        (
            left + self.caret_x(line, dir, at, affinity),
            i as f32 * self.advance,
        )
    }

    /// The byte position nearest `(x, y)`, from the text area's top left, before scrolling, and
    /// the side whose caret is drawn nearer.
    pub(super) fn offset(
        &self,
        text: &str,
        lines: &[(usize, usize)],
        (x, y): (f32, f32),
    ) -> (usize, Affinity) {
        if self.password {
            let fonts = self.renderer.font_system();
            let dot = masked(text, |dots| {
                fonts.index_at(self.face(), dots, crate::wrap::paragraph_dir(dots, 0), x)
            }) / DOT.len();
            let pos = text.char_indices().nth(dot).map_or(text.len(), |(i, _)| i);
            return (pos, Affinity::Before);
        }
        let i = ((y / self.advance).floor().max(0.0) as usize).min(lines.len() - 1);
        let (start, end) = lines[i];
        let (line, dir) = (&text[start..end], crate::wrap::paragraph_dir(text, start));
        // A right-to-left line is drawn inset from the left edge; measure from where it starts.
        let x = x - self.align_left(line, dir);
        let at = self.renderer.font_system().index_at(self.face(), line, dir, x);
        // Past the end of a row that a soft wrap continues, the caret stays on that row.
        let wrapped = at == line.len() && lines.get(i + 1).is_some_and(|next| next.0 == end);
        // Where the direction changes, the position nearest `x` may be drawn against the
        // character after it.
        let side = if wrapped {
            Affinity::RowEnd
        } else if bidi(text, (start, end)) {
            let before = self.caret_x(line, dir, at, Affinity::Before);
            let after = self.caret_x(line, dir, at, Affinity::After);
            if (x - after).abs() < (x - before).abs() {
                Affinity::After
            } else {
                Affinity::Before
            }
        } else {
            Affinity::Before
        };
        (start + at, side)
    }
}
