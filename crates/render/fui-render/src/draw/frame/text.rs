//! 文本段的绘制与选区。

use super::*;

impl Frame<'_> {
    /// Draws text from `x` on the `baseline` and returns the x coordinate of its end.
    ///
    /// Coordinates and `size` are in logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let clip = frame.bounds();
    /// let ink = Color::hex(0x18181b);
    /// let end = frame.text(Font::ui(14.0), (10.0, 30.0), "Hello, FUI", ink, clip);
    /// assert!(end > 10.0);
    /// # });
    /// ```
    pub fn text(
        &mut self,
        font: Font,
        at: (f32, f32),
        text: &str,
        color: Color,
        clip: Rect,
    ) -> f32 {
        self.text_in(font, at, text, 0..text.len(), color, clip)
    }

    /// Draws the byte range as part of all of `text`, as [`Self::text`] would draw it.
    ///
    /// Shaped text is cut from all of `text` shaped in `font`, so kerning, ligatures and squeezed
    /// punctuation across the range ends stay as in the whole, and ranges drawn one after another
    /// end where all of `text` would. A cluster, such as a ligature, belongs to the range holding
    /// its first character. Text with a right-to-left run is shaped range by range instead, with
    /// punctuation chosen from all of `text`. The parts of one text drawn one after another share
    /// its layout.
    ///
    /// # Panics
    ///
    /// Panics if the range is out of bounds, reversed, or splits a character.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let text = "中文——text";
    /// let end = frame.text_in(
    ///     Font::ui(14.0), (0.0, 20.0), text, "中文".len()..text.len(),
    ///     Color::hex(0x18181b), frame.bounds(),
    /// );
    /// assert!(end > 0.0);
    /// # });
    /// ```
    pub fn text_in(
        &mut self,
        font: Font,
        (x, baseline): (f32, f32),
        text: &str,
        range: Range<usize>,
        color: Color,
        clip: Rect,
    ) -> f32 {
        let face @ (_, style, size) = font.parts();
        let (start, end) = (range.start, range.end);
        let slice = &text[range.clone()];
        // A line above or below what draws goes unshaped; glyphs can reach past the metrics by
        // about their size at worst.
        let metrics = self.metrics(font);
        let rows = self.limit_rect().intersect(clip);
        if rows.w <= 0.0
            || rows.h <= 0.0
            || baseline + metrics.descent + size < rows.y
            || baseline - metrics.ascent - size > rows.bottom()
        {
            return x;
        }
        let mut context = PunctuationContext::new(text);
        match self.glyphs.range_line(face, text, range.clone()) {
            Some(RangeLine::Cut(line)) => {
                let cut = line.cut(range);
                let at = (x - cut.start, baseline);
                self.draw_glyphs(style, size, at, &line.glyphs[cut.glyphs], color, clip);
                return x + cut.end - cut.start;
            }
            Some(RangeLine::Alone(line)) => {
                let pen = self.draw_line(style, size, (x, baseline), &line, color, clip);
                return pen - self.glyphs.trim_after(face, &mut context, text, end, line.last);
            }
            None => {}
        }
        let mut pen = x;
        let mut prev = None;
        let right = clip.right().min(self.limit_rect().right());
        for (at, unit) in sequence::indexed_units(slice) {
            let at = start + at;
            match unit {
                sequence::Unit::Char(c) => {
                    let resolved = self.glyphs.lookup_run(face, &mut context, at, c);
                    let mark = resolved.mark(c);
                    if let Some(trim) = self.glyphs.trim(size, prev, mark) {
                        pen -= trim.width;
                    }
                    prev = mark;
                    if pen <= right {
                        let at = (pen, baseline);
                        let synthesized = (self.slanted(style, resolved.slot), resolved.widen);
                        let found = (resolved.slot, resolved.glyph);
                        self.draw_glyph(synthesized, size, at, c, found, color, clip);
                    }
                    pen += resolved.advance;
                }
                sequence::Unit::Sequence(unit) if pen <= right => {
                    prev = None;
                    pen += self.draw_sequence(
                        face,
                        &mut context,
                        (pen, baseline),
                        (at, unit),
                        color,
                        clip,
                    );
                }
                sequence::Unit::Sequence(unit) => {
                    prev = None;
                    pen += self.glyphs.sequence_advance(face, &mut context, at, unit);
                }
            }
        }
        pen - self.glyphs.trim_after(face, &mut context, text, end, prev)
    }

    /// Draws one line of a paragraph with direction `dir` and returns the x of its right end.
    ///
    /// Complex scripts are shaped and reordered. `at` is the left end on the baseline. To draw
    /// part of a line, as styled runs of one line do, use [`Self::text_line_in`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Direction, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let clip = frame.bounds();
    /// let text = "مرحبا world";
    /// let dir = Direction::of(text);
    /// let ink = Color::hex(0x18181b);
    /// let face = Font::ui(14.0);
    /// frame.text_line(face, (10.0, 30.0), text, dir, ink, clip);
    /// # });
    /// ```
    pub fn text_line(
        &mut self,
        font: Font,
        at: (f32, f32),
        text: &str,
        dir: Direction,
        color: Color,
        clip: Rect,
    ) -> f32 {
        let (kind, style, size) = font.parts();
        if needs_line(text, style, dir) {
            let line = self.glyphs.line(kind, style, size, text, Some(dir));
            self.draw_line(style, size, at, &line, color, clip)
        } else {
            self.text(font, at, text, color, clip)
        }
    }

    /// Draws `range`, a part of the line `text`, in direction `dir` and returns the x coordinate
    /// of its right end.
    ///
    /// All of `text` is shaped as one line, so kerning, joined letters and bidirectional order
    /// stay as in it: parts drawn one after another meet exactly where the whole places them, and
    /// a stretch drawn on its own is not reordered. A cluster, such as a ligature, belongs to the
    /// range holding its first character. To draw a row of a wrapped paragraph, whose order the
    /// rest of the paragraph gives it, use [`Self::text_row`].
    ///
    /// # Panics
    ///
    /// Panics if the range is out of bounds, reversed, or splits a character.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Direction, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let text = "مرحبا world";
    /// let dir = Direction::of(text);
    /// let face = Font::ui(14.0);
    /// let ink = Color::hex(0x18181b);
    /// let clip = frame.bounds();
    /// let part = (text, 0.."مرحبا".len());
    /// let end = frame.text_line_in(face, (10.0, 30.0), part, dir, ink, clip);
    /// assert!(end > 10.0 && end < 10.0 + frame.measure_line(face, text, dir));
    /// # });
    /// ```
    pub fn text_line_in(
        &mut self,
        font: Font,
        (x, baseline): (f32, f32),
        (text, range): (&str, Range<usize>),
        dir: Direction,
        color: Color,
        clip: Rect,
    ) -> f32 {
        let (kind, style, size) = font.parts();
        if !needs_line(text, style, dir) {
            // Laid out per character, a part sits where the whole puts it.
            return self.text_in(font, (x, baseline), text, range, color, clip);
        }
        let line = self.glyphs.line(kind, style, size, text, Some(dir));
        let cut = line.cut(range);
        let at = (x - cut.start, baseline);
        self.draw_glyphs(style, size, at, &line.glyphs[cut.glyphs], color, clip);
        x + cut.end - cut.start
    }

    /// Draws the row `range` of the paragraph `text` and returns the x of its right end.
    ///
    /// The row is shaped in direction `dir` with the directions the rest of the paragraph gives
    /// its letters, as a row of a wrapped paragraph keeps them: a row of an Arabic paragraph
    /// starting with a Latin word still runs right to left, and a bracket among the Latin words
    /// of a row stays with them even when the words around it lie on other rows. Unlike
    /// [`Self::text_line_in`], rows drawn one after another are lines of their own.
    ///
    /// # Panics
    ///
    /// Panics if the range is out of bounds, reversed, or splits a character.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Direction, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let text = "abc (def) שלום";
    /// let face = Font::ui(14.0);
    /// let ink = Color::hex(0x18181b);
    /// let clip = frame.bounds();
    /// let row = 0.."(def)".len() + 4;
    /// let end = frame.text_row(face, (10.0, 30.0), (text, row), Direction::Rtl, ink, clip);
    /// assert!(end > 10.0);
    /// # });
    /// ```
    pub fn text_row(
        &mut self,
        font: Font,
        at: (f32, f32),
        (text, range): (&str, Range<usize>),
        dir: Direction,
        color: Color,
        clip: Rect,
    ) -> f32 {
        let (kind, style, size) = font.parts();
        match self.glyphs.line_row((kind, style, size), text, range.clone(), dir) {
            Some(line) => self.draw_line(style, size, at, &line, color, clip),
            None => self.text_line(font, at, &text[range], dir, color, clip),
        }
    }

    /// Measures the row `range` of the paragraph `text` in direction `dir`, as [`Self::text_row`]
    /// draws it.
    ///
    /// # Panics
    ///
    /// Panics if the range is out of bounds, reversed, or splits a character.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Direction, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let text = "abc (def) שלום";
    /// let face = Font::ui(14.0);
    /// let row = frame.measure_row(face, (text, 4..9), Direction::Rtl);
    /// let all = frame.measure_line(face, text, Direction::Rtl);
    /// assert!(row > 0.0 && row < all);
    /// # });
    /// ```
    pub fn measure_row(
        &mut self,
        font: Font,
        (text, range): (&str, Range<usize>),
        dir: Direction,
    ) -> f32 {
        let (kind, style, size) = font.parts();
        match self.glyphs.line_row((kind, style, size), text, range.clone(), dir) {
            Some(line) => line.width,
            None => self.measure_line(font, &text[range], dir),
        }
    }

    /// Calls `span` with the horizontal extent of each visual piece of the selected bytes `range`
    /// of the paragraph `text`, left to right, from the left edge of its row `row`.
    ///
    /// The row keeps the order the rest of the paragraph gives it, as [`Self::text_row`] draws it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Direction, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let face = Font::ui(14.0);
    /// let text = "abc (def) שלום";
    /// let mut width = 0.0;
    /// frame.selection_spans_row(face, (text, 4..9), Direction::Rtl, 4..9, |left, right| {
    ///     width += right - left;
    /// });
    /// assert!(width > 0.0);
    /// # });
    /// ```
    pub fn selection_spans_row(
        &mut self,
        font: Font,
        (text, row): (&str, Range<usize>),
        dir: Direction,
        range: Range<usize>,
        span: impl FnMut(f32, f32),
    ) {
        let (kind, style, size) = font.parts();
        let start = row.start;
        let selected = range.start.saturating_sub(start)..range.end.saturating_sub(start);
        match self.glyphs.line_row((kind, style, size), text, row.clone(), dir) {
            Some(line) => line.spans(&text[row], selected, span),
            None => self.selection_spans(font, &text[row], dir, selected, span),
        }
    }
}
