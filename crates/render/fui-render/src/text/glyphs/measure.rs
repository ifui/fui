//! 文本测量、逐字符步进与字体度量。

use super::*;

impl GlyphCache {
    /// Returns the width of `text` in logical pixels, accounting for shaping, emoji sequences and
    /// squeezed punctuation (see [`crate::text::squeeze`]).
    pub(crate) fn measure(
        &mut self,
        kind: FontKind,
        style: FontStyle,
        size: f32,
        text: &str,
    ) -> f32 {
        self.measure_in((kind, style, size), text, 0..text.len())
    }

    pub(crate) fn measure_line(
        &mut self,
        (kind, style, size): (FontKind, FontStyle, f32),
        text: &str,
        dir: Direction,
    ) -> f32 {
        if needs_line(text, style, dir) {
            self.line(kind, style, size, text, Some(dir)).width
        } else {
            self.measure(kind, style, size, text)
        }
    }

    pub(crate) fn measure_in(
        &mut self,
        face: (FontKind, FontStyle, f32),
        text: &str,
        range: Range<usize>,
    ) -> f32 {
        let slice = &text[range.clone()];
        let mut context = PunctuationContext::new(text);
        let (width, last) = match self.range_line(face, text, range.clone()) {
            Some(RangeLine::Cut(line)) => {
                let cut = line.cut(range);
                return cut.end - cut.start;
            }
            Some(RangeLine::Alone(line)) => (line.width, line.last),
            None => self.measure_run(face, &mut context, range.start, slice),
        };
        width - self.trim_after(face, &mut context, text, range.end, last)
    }

    /// Returns the shaped line that byte `range` of `text` is laid out with; `None` lays it out
    /// per character, as text without letters or complex scripts needs no shaping.
    pub(crate) fn range_line(
        &mut self,
        face: (FontKind, FontStyle, f32),
        text: &str,
        range: Range<usize>,
    ) -> Option<RangeLine> {
        let params = (face.0, face.1, crate::text::quantize(face.2).0);
        let last = &self.last_text;
        let whole = if last.params == Some(params) && last.text == text {
            last.line.clone()
        } else {
            // A slice needs shaping only where all of `text` does.
            let line = needs_line(text, face.1, Direction::Ltr)
                .then(|| self.line_in(face, text, (text, 0), None));
            let last = &mut self.last_text;
            last.text.clear();
            last.text.push_str(text);
            (last.params, last.line) = (Some(params), line.clone());
            line
        };
        let whole = whole?;
        if !whole.rtl {
            return Some(RangeLine::Cut(whole));
        }
        if range == (0..text.len()) {
            return Some(RangeLine::Alone(whole));
        }
        let slice = &text[range.clone()];
        if !needs_line(slice, face.1, Direction::Ltr) {
            return None;
        }
        Some(RangeLine::Alone(self.line_in(
            face,
            slice,
            (text, range.start),
            None,
        )))
    }

    /// Measures a slice from byte `start` using its neighbours in the full run. Also returns the
    /// last mark, which may be squeezed against what follows.
    pub(crate) fn measure_run(
        &mut self,
        face: (FontKind, FontStyle, f32),
        context: &mut PunctuationContext<'_>,
        start: usize,
        slice: &str,
    ) -> (f32, Option<Mark>) {
        let mut width = 0.0;
        let mut prev = None;
        for (at, unit) in sequence::indexed_units(slice) {
            width += match unit {
                sequence::Unit::Char(c) => {
                    let resolved = self.lookup_run(face, context, start + at, c);
                    let mark = resolved.mark(c);
                    let trim = self.trim(face.2, prev, mark);
                    prev = mark;
                    resolved.advance - trim.map_or(0.0, |t| t.width)
                }
                sequence::Unit::Sequence(unit) => {
                    prev = None;
                    self.sequence_advance(face, context, start + at, unit)
                }
            };
        }
        (width, prev)
    }

    /// Returns the blank squeezed from mark `last`, which ends a range at byte `end` of `text`,
    /// against the character after it, as if that character were drawn in `face` too.
    pub(crate) fn trim_after(
        &mut self,
        face: (FontKind, FontStyle, f32),
        context: &mut PunctuationContext<'_>,
        text: &str,
        end: usize,
        last: Option<Mark>,
    ) -> f32 {
        if last.is_none() {
            return 0.0;
        }
        let Some((_, sequence::Unit::Char(c))) = sequence::indexed_units(&text[end..]).next()
        else {
            return 0.0;
        };
        if !squeeze::candidate(c) {
            return 0.0;
        }
        let next = self.lookup_run(face, context, end, c).mark(c);
        self.trim(face.2, last, next).map_or(0.0, |trim| trim.width)
    }

    /// Appends the advance of each of `chars` in logical pixels to `out`, placing them as
    /// [`Self::measure`] and drawing do, so that the entries add up to the measured width.
    ///
    /// Shaped text gives each cluster's advance to its first character; an emoji sequence also
    /// counts on its first character. The others get 0. A squeezed blank comes off the character
    /// before it, so that each running sum is where the next character starts.
    pub(crate) fn advances(
        &mut self,
        kind: FontKind,
        style: FontStyle,
        size: f32,
        chars: &[char],
        out: &mut Vec<f32>,
    ) {
        let text: String = chars.iter().collect();
        let start = out.len();
        out.resize(start + chars.len(), 0.0);
        self.fill_advances((kind, style, size), &text, 0..text.len(), &mut out[start..]);
    }

    pub(crate) fn fill_advances(
        &mut self,
        face: (FontKind, FontStyle, f32),
        text: &str,
        range: Range<usize>,
        entries: &mut [f32],
    ) {
        let (start, end) = (range.start, range.end);
        let slice = &text[range.clone()];
        let mut context = PunctuationContext::new(text);
        match self.range_line(face, text, range.clone()) {
            Some(RangeLine::Cut(line)) => {
                // Each cluster spans from where it is placed to where the next one is.
                let cut = line.cut(range);
                let mut starts = slice.char_indices().map(|(at, _)| start + at).peekable();
                let mut index = 0;
                for i in cut.clusters {
                    let cluster = &line.clusters[i];
                    while starts.next_if(|&at| at < cluster.range.start as usize).is_some() {
                        index += 1;
                    }
                    let next = line.clusters.get(i + 1).map_or(line.width, |next| next.pen);
                    entries[index] += next - cluster.pen;
                }
                return;
            }
            Some(RangeLine::Alone(line)) => {
                let starts: Vec<usize> = slice.char_indices().map(|(at, _)| at).collect();
                let entry = |cluster: &LineCluster| {
                    starts.partition_point(|&at| at < cluster.range.start as usize)
                };
                for cluster in &line.clusters {
                    if let Some(entry) = entries.get_mut(entry(cluster)) {
                        *entry += cluster.w;
                    }
                }
                // The last mark is the last cluster placed.
                let trim = self.trim_after(face, &mut context, text, end, line.last);
                if let Some(entry) = line.clusters.last().and_then(|c| entries.get_mut(entry(c))) {
                    *entry -= trim;
                }
                return;
            }
            None => {}
        }
        let mut index = 0;
        let mut prev = None;
        for (at, unit) in sequence::indexed_units(slice) {
            match unit {
                sequence::Unit::Char(c) => {
                    let resolved = self.lookup_run(face, &mut context, start + at, c);
                    let mark = resolved.mark(c);
                    if let Some(trim) = self.trim(face.2, prev, mark) {
                        entries[index - 1] -= trim.width;
                    }
                    prev = mark;
                    entries[index] = resolved.advance;
                    index += 1;
                }
                sequence::Unit::Sequence(unit) => {
                    prev = None;
                    entries[index] = self.sequence_advance(face, &mut context, start + at, unit);
                    index += unit.chars().count();
                }
            }
        }
        if prev.is_some() {
            entries[index - 1] -= self.trim_after(face, &mut context, text, end, prev);
        }
    }

    /// Returns the sequence advance, using the visible characters when shaping fails.
    pub(crate) fn sequence_advance(
        &mut self,
        face: (FontKind, FontStyle, f32),
        context: &mut PunctuationContext<'_>,
        at: usize,
        unit: &str,
    ) -> f32 {
        match self.shaped(face.2, unit) {
            Some(shaped) => shaped.advance() * face.2,
            None => unit
                .char_indices()
                .filter(|&(_, c)| !sequence::ignorable(c))
                .map(|(i, c)| self.lookup_run(face, context, at + i, c).advance)
                .sum(),
        }
    }

    /// Returns the metrics of `kind` at `size` logical pixels; see
    /// [`FontSystem::metrics`](crate::FontSystem::metrics). Italics share them, as an italic with
    /// other advances is never used.
    pub(crate) fn metrics(&self, kind: FontKind, size: f32) -> Metrics {
        let key = (kind, size.to_bits());
        if let Some(&found) = self.metrics.borrow().get(&key) {
            return found;
        }
        let metrics = self.compute_metrics(kind, size);
        let mut cache = self.metrics.borrow_mut();
        if cache.len() >= METRICS_ENTRIES {
            cache.clear();
        }
        cache.insert(key, metrics);
        metrics
    }

    pub(super) fn compute_metrics(&self, kind: FontKind, size: f32) -> Metrics {
        let face = self.fonts.primary_face(kind).expect("the primary font is always loaded");
        let font = face.at(face.optical_size(size));
        let scale = size / face.units_per_em();
        let line = font.metrics().h_line().unwrap_or_default();
        let cell = font.glyph_metrics().h_advance(GlyphId::new(face.glyph('0').into())) * scale;
        let (x_height, cap_height) = heights(&font, size);
        Metrics {
            ascent: line.ascender.to_f32() * scale,
            descent: -line.descender.to_f32() * scale,
            cell,
            x_height,
            cap_height,
        }
    }
}
