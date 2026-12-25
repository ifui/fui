//! 已整形行的切分与插入符查询，以及字形缓存的插入符与选区查询。

use super::*;

impl ShapedLine {
    /// Adds tracking between visual clusters, without splitting a grapheme or connected letters.
    pub(super) fn apply_spacing(&mut self, text: &str, spacing: f32, digit: f32) {
        let mut cursor = GraphemeCursor::new(0, text.len(), true);
        let ascii = text.is_ascii();
        let mut previous: Option<(usize, char)> = None;
        let mut shift = 0.0;
        for i in 0..self.clusters.len() {
            let c = &self.clusters[i];
            let start = c.range.start as usize;
            let unit = &text[start..c.range.end as usize];
            let first = unit.chars().next().unwrap_or(' ');
            let tab = first == '\t';
            let advance = c.w;
            if tab || matches!(first, '\r' | '\n') {
                previous = None;
            } else if advance > 0.0 && !first.is_control() {
                // Even when fallback fonts split a grapheme, its parts must stay together.
                if let Some((j, before)) = previous {
                    let p = &mut self.clusters[j];
                    let separated = ascii || {
                        cursor.set_cursor(start.max(p.range.start as usize));
                        cursor.is_boundary(text, 0) == Ok(true)
                    };
                    if separated && !unicode::connected(before, first) {
                        // Keep both caret positions distinct and successive cluster ends ordered.
                        let gap = spacing.max(-0.5 * p.w.min(advance));
                        p.w += gap;
                        shift += gap;
                    }
                }
                previous = Some((i, first));
            }

            let end = self.clusters.get(i + 1).map_or(self.glyphs.len(), |c| c.glyph as usize);
            let c = &mut self.clusters[i];
            c.x += shift;
            c.pen += shift;
            for glyph in &mut self.glyphs[c.glyph as usize..end] {
                glyph.x += shift;
            }
            if tab {
                let width = tab_stop(c.x, digit) - c.x;
                shift += width - c.w;
                c.w = width;
            }
        }
        self.width += shift;
    }

    /// Returns the clusters starting in byte `range` of the line, so that the cuts of adjacent
    /// ranges meet. A cluster split by the range start, such as a ligature, belongs to the range
    /// before.
    pub(crate) fn cut(&self, range: Range<usize>) -> Cut {
        // A cluster belongs to the range holding its first character. `logical` finds those by
        // byte; their clusters are an unbroken stretch of the line, so its ends are where the
        // first and the last of them lie.
        let starts = |i: u32| self.clusters[i as usize].range.start as usize;
        let from = self.logical.partition_point(|&i| starts(i) < range.start);
        let to = self.logical.partition_point(|&i| starts(i) < range.end);
        let (first, end) = match self.logical.get(from..to) {
            Some([]) | None => {
                // Nothing starts in the range: it lies where the next cluster does.
                let at = self.logical.get(from).map_or(self.clusters.len(), |&i| i as usize);
                (at, at)
            }
            Some(pick) => {
                // Visual indices of the range's clusters, which are one stretch of the line.
                let low = pick.iter().copied().min().unwrap_or(0) as usize;
                let high = pick.iter().copied().max().unwrap_or(0) as usize + 1;
                (low, high)
            }
        };
        let glyph = |i: usize| self.clusters.get(i).map_or(self.glyphs.len(), |c| c.glyph as usize);
        let pen = |i: usize| self.clusters.get(i).map_or(self.width, |c| c.pen);
        Cut {
            clusters: first..end,
            glyphs: glyph(first)..glyph(end),
            start: pen(first),
            end: pen(end),
        }
    }

    /// Returns the caret x at byte `index`, on the side of the preceding character; at 0, the
    /// leading side of the first.
    pub(crate) fn caret_x(&self, text: &str, index: usize) -> f32 {
        let at =
            |c: &&LineCluster| (c.range.start as usize) < index && index <= c.range.end as usize;
        if let Some(c) = self.clusters.iter().find(at) {
            return edge(text, c, index);
        }
        let start = |c: &&LineCluster| c.range.start as usize == index;
        if let Some(c) = self.clusters.iter().find(start) {
            return edge(text, c, index);
        }
        if self.dir.is_rtl() { self.width } else { 0.0 }
    }

    /// Returns the caret byte position nearest to `x`.
    pub(crate) fn index_at(&self, text: &str, x: f32) -> usize {
        let Some(c) = self.clusters.iter().find(|c| x < c.x + c.w).or(self.clusters.last()) else {
            return 0;
        };
        let range = c.range.start as usize..c.range.end as usize;
        let mut f = if c.w > 0.0 {
            ((x - c.x) / c.w).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if c.rtl {
            f = 1.0 - f;
        }
        let cluster = &text[range.clone()];
        let k = (f * cluster.graphemes(true).count() as f32).round() as usize;
        cluster
            .grapheme_indices(true)
            .nth(k)
            .map_or(range.end, |(i, _)| range.start + i)
    }

    /// Passes the horizontal spans of byte `range` to `span`, left to right, merged if adjacent.
    pub(crate) fn spans(&self, text: &str, range: Range<usize>, mut span: impl FnMut(f32, f32)) {
        let mut open: Option<(f32, f32)> = None;
        for c in &self.clusters {
            let (lo, hi) = (
                range.start.max(c.range.start as usize),
                range.end.min(c.range.end as usize),
            );
            if lo >= hi {
                continue;
            }
            let (a, b) = (edge(text, c, lo), edge(text, c, hi));
            let (a, b) = (a.min(b), a.max(b));
            open = match open {
                Some((x0, x1)) if (a - x1).abs() < 0.01 => Some((x0, b)),
                Some((x0, x1)) => {
                    span(x0, x1);
                    Some((a, b))
                }
                None => Some((a, b)),
            };
        }
        if let Some((x0, x1)) = open {
            span(x0, x1);
        }
    }
}

/// Returns the x of byte `index` in cluster `c`, dividing it evenly among its grapheme clusters.
fn edge(text: &str, c: &LineCluster, index: usize) -> f32 {
    let range = c.range.start as usize..c.range.end as usize;
    let cluster = &text[range.clone()];
    let total = cluster.graphemes(true).count().max(1);
    let clamped = index.clamp(range.start, range.end);
    let before = cluster
        .grapheme_indices(true)
        .take_while(|&(i, _)| range.start + i < clamped)
        .count();
    let f = before as f32 / total as f32;
    if c.rtl {
        c.x + c.w * (1.0 - f)
    } else {
        c.x + c.w * f
    }
}

impl GlyphCache {
    /// Returns the caret byte position nearest to `x` from the line start.
    pub(crate) fn index_at(
        &mut self,
        kind: FontKind,
        style: FontStyle,
        size: f32,
        text: &str,
        dir: Direction,
        x: f32,
    ) -> usize {
        if needs_line(text, style, dir) {
            return self.line(kind, style, size, text, Some(dir)).index_at(text, x);
        }
        // `pen` is where the next cluster draws; squeezing moves the boundary with it.
        let mut pen = 0.0;
        let face = (kind, style, size);
        let mut context = PunctuationContext::new(text);
        for (at, g) in text.grapheme_indices(true) {
            let mut left = pen;
            if let Some(trim) = self.trim_at(face, &mut context, text, at) {
                pen -= trim.width;
                if trim.first {
                    left = pen;
                }
            }
            let right = pen + self.measure_run(face, &mut context, at, g).0;
            if x < (left + right) / 2.0 {
                return at;
            }
            pen = right;
        }
        text.len()
    }

    /// Returns the caret x at byte `index`, from the line start.
    pub(crate) fn caret_x(
        &mut self,
        kind: FontKind,
        style: FontStyle,
        size: f32,
        text: &str,
        dir: Direction,
        index: usize,
    ) -> f32 {
        if needs_line(text, style, dir) {
            return self.line(kind, style, size, text, Some(dir)).caret_x(text, index);
        }
        let index = index.min(text.len());
        self.prefix(kind, style, size, text, index)
    }

    /// Passes the caret boundary using glyphs resolved in the full run.
    pub(super) fn prefix(
        &mut self,
        kind: FontKind,
        style: FontStyle,
        size: f32,
        text: &str,
        index: usize,
    ) -> f32 {
        let face = (kind, style, size);
        let mut context = PunctuationContext::new(text);
        let (width, _) = self.measure_run(face, &mut context, 0, &text[..index]);
        let trim = self.trim_at(face, &mut context, text, index);
        width - trim.filter(|trim| trim.first).map_or(0.0, |trim| trim.width)
    }

    /// Passes the horizontal spans of byte `range`, from the line start, to `span`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn spans(
        &mut self,
        kind: FontKind,
        style: FontStyle,
        size: f32,
        text: &str,
        dir: Direction,
        range: Range<usize>,
        mut span: impl FnMut(f32, f32),
    ) {
        // A selection may predate shorter text: clamp both ends to character boundaries.
        let boundary = |at: usize| {
            let mut at = at.min(text.len());
            while !text.is_char_boundary(at) {
                at -= 1;
            }
            at
        };
        let range = boundary(range.start)..boundary(range.end);
        if range.is_empty() {
            return;
        }
        if needs_line(text, style, dir) {
            let line = self.line(kind, style, size, text, Some(dir));
            line.spans(text, range, span);
            return;
        }
        let x0 = self.prefix(kind, style, size, text, range.start);
        let x1 = self.prefix(kind, style, size, text, range.end);
        span(x0, x1);
    }
}
