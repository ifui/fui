//! 文本测量、插入符查询与已整形行的绘制。

use super::*;

impl Frame<'_> {
    /// Measures one line in `dir`, as [`Self::text_line`] draws it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Direction, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let width = frame.measure_line(Font::ui(14.0), "שלום 123", Direction::Rtl);
    /// assert!(width > 0.0);
    /// # });
    /// ```
    pub fn measure_line(&mut self, font: Font, text: &str, dir: Direction) -> f32 {
        self.glyphs.measure_line(font.parts(), text, dir)
    }

    /// Returns the caret x before byte `index`, relative to the left end of a line.
    ///
    /// Where directions meet, the caret sits beside the character before `index`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Direction, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let face = Font::ui(14.0);
    /// let end = frame.caret_x(face, "OK", Direction::Ltr, 2);
    /// assert_eq!(end, frame.measure(Font::ui(14.0), "OK"));
    /// # });
    /// ```
    pub fn caret_x(&mut self, font: Font, text: &str, dir: Direction, index: usize) -> f32 {
        let (kind, style, size) = font.parts();
        self.glyphs.caret_x(kind, style, size, text, dir, index)
    }

    /// Returns the byte index of the caret nearest to `x`, relative to the left end of a line.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Direction, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let face = Font::ui(14.0);
    /// assert_eq!(frame.index_at(face, "OK", Direction::Ltr, -5.0), 0);
    /// assert_eq!(frame.index_at(face, "OK", Direction::Ltr, 500.0), 2);
    /// # });
    /// ```
    pub fn index_at(&mut self, font: Font, text: &str, dir: Direction, x: f32) -> usize {
        let (kind, style, size) = font.parts();
        self.glyphs.index_at(kind, style, size, text, dir, x)
    }

    /// Calls `span` with the horizontal extent of each visual piece of the byte `range`, left to
    /// right, relative to the left end of the line.
    ///
    /// Mixed directions can yield several pieces. A range past the end of `text` is cut there.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Direction, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let face = Font::ui(14.0);
    /// let mut pieces = 0;
    /// frame.selection_spans(face, "Hello", Direction::Ltr, 1..3, |_, _| pieces += 1);
    /// assert_eq!(pieces, 1);
    /// # });
    /// ```
    pub fn selection_spans(
        &mut self,
        font: Font,
        text: &str,
        dir: Direction,
        range: std::ops::Range<usize>,
        span: impl FnMut(f32, f32),
    ) {
        let (kind, style, size) = font.parts();
        self.glyphs.spans(kind, style, size, text, dir, range, span);
    }

    /// Draws a shaped line and returns its right end in logical pixels.
    pub(super) fn draw_line(
        &mut self,
        style: FontStyle,
        size: f32,
        (x, baseline): (f32, f32),
        line: &ShapedLine,
        color: Color,
        clip: Rect,
    ) -> f32 {
        self.draw_glyphs(style, size, (x, baseline), &line.glyphs, color, clip);
        x + line.width
    }

    /// Draws glyphs of a shaped line whose start is at `x`.
    pub(super) fn draw_glyphs(
        &mut self,
        style: FontStyle,
        size: f32,
        (x, baseline): (f32, f32),
        glyphs: &[LineGlyph],
        color: Color,
        clip: Rect,
    ) {
        let right = clip.right().min(self.limit_rect().right());
        for g in glyphs {
            let gx = x + g.x;
            if gx > right {
                break;
            }
            let fonts = &self.glyphs.fonts;
            let synthesized = if fonts.is_emoji_slot(g.slot) {
                (false, 0)
            } else if fonts.is_derived_slot(g.slot) {
                (self.slanted(style, g.slot), 0)
            } else {
                (self.slanted(style, g.slot), style.step.max(0) as u8)
            };
            self.draw_glyph(
                synthesized,
                size,
                (gx, baseline - g.y),
                g.base,
                (g.slot, g.id),
                color,
                clip,
            );
        }
    }

    /// Draws an emoji sequence and returns its advance, falling back to its visible characters.
    pub(super) fn draw_sequence(
        &mut self,
        (kind, style, size): (FontKind, FontStyle, f32),
        context: &mut PunctuationContext<'_>,
        (x, baseline): (f32, f32),
        (at, unit): (usize, &str),
        color: Color,
        clip: Rect,
    ) -> f32 {
        if let Some(shaped) = self.glyphs.shaped(size, unit) {
            let base = unit.chars().next().unwrap_or(' ');
            self.draw_shaped((size, size), (x, baseline), (&shaped, base), color, clip);
            return shaped.advance() * size;
        }
        let mut pen = x;
        for (i, c) in unit.char_indices().filter(|&(_, c)| !sequence::ignorable(c)) {
            let resolved = self.glyphs.lookup_run((kind, style, size), context, at + i, c);
            let synthesized = (self.slanted(style, resolved.slot), resolved.widen);
            let found = (resolved.slot, resolved.glyph);
            self.draw_glyph(synthesized, size, (pen, baseline), c, found, color, clip);
            pen += resolved.advance;
        }
        pen - x
    }

    /// `base` is the first character of the sequence.
    pub(crate) fn draw_shaped(
        &mut self,
        (size, optical_size): (f32, f32),
        (x, baseline): (f32, f32),
        (shaped, base): (&Shaped, char),
        color: Color,
        clip: Rect,
    ) {
        let mut pen = x;
        for &(glyph, dx, dy, advance) in &shaped.glyphs {
            let at = (pen + dx * size, baseline - dy * size);
            let found = (shaped.slot, glyph);
            self.draw_glyph_at_size(
                (false, 0, 0, 0),
                (size, optical_size),
                at,
                base,
                found,
                color,
                clip,
            );
            pen += advance * size;
        }
    }

    /// Returns the width of a piece of text in logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Font;
    /// # fui_render::doctest::frame(|frame| {
    /// let width = frame.measure(Font::ui(14.0), "OK");
    /// assert!(width > 0.0);
    /// # });
    /// ```
    pub fn measure(&mut self, font: Font, text: &str) -> f32 {
        let (kind, style, size) = font.parts();
        self.glyphs.measure(kind, style, size, text)
    }

    /// Measures the byte range as [`Self::text_in`] draws it.
    ///
    /// # Panics
    ///
    /// Panics if the range is out of bounds, reversed, or splits a character.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Font;
    /// # fui_render::doctest::frame(|frame| {
    /// let text = "中文——text";
    /// let width = frame.measure_in(Font::ui(14.0), text, "中文".len()..text.len());
    /// assert!(width > 0.0);
    /// # });
    /// ```
    pub fn measure_in(&mut self, font: Font, text: &str, range: Range<usize>) -> f32 {
        self.glyphs.measure_in(font.parts(), text, range)
    }

    /// Returns the advance of `c` drawn with `style`, in logical pixels.
    ///
    /// A run may draw contextual punctuation with a different font, and [`Self::advances`]
    /// gives the widths of that run as drawn.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Font;
    /// # fui_render::doctest::frame(|frame| {
    /// let digit = frame.advance(Font::mono(14.0), '0');
    /// let letter = frame.advance(Font::mono(14.0), 'm');
    /// assert_eq!(digit, letter);
    /// # });
    /// ```
    pub fn advance(&mut self, font: Font, c: char) -> f32 {
        let (kind, style, size) = font.parts();
        self.glyphs.lookup_styled(kind, style, size, c).advance
    }

    /// Returns the advance of each of `chars` drawn with `style` in one run, as
    /// [`Self::text`] places them, in logical pixels.
    ///
    /// Shaped text gives a cluster's advance (kerning and ligatures included) to its first
    /// character, as does an emoji sequence; the others get 0. The entries add up to
    /// [`Self::measure`] of the same text, and each running sum is where the next character
    /// is drawn.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Font;
    /// # fui_render::doctest::frame(|frame| {
    /// let chars: Vec<char> = "Wave".chars().collect();
    /// let advances = frame.advances(Font::ui(14.0), &chars);
    /// let width = frame.measure(Font::ui(14.0), "Wave");
    /// assert!((advances.iter().sum::<f32>() - width).abs() < 0.01);
    /// # });
    /// ```
    pub fn advances(&mut self, font: Font, chars: &[char]) -> Vec<f32> {
        let (kind, style, size) = font.parts();
        let mut out = Vec::with_capacity(chars.len());
        self.glyphs.advances(kind, style, size, chars, &mut out);
        out
    }

    /// Returns one advance per character in the byte range as [`Self::text_in`] draws it, the
    /// entries of [`Self::advances`] for all of `text` that the range covers.
    ///
    /// # Panics
    ///
    /// Panics if the range is out of bounds, reversed, or splits a character.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Font;
    /// # fui_render::doctest::frame(|frame| {
    /// let text = "中文——text";
    /// let advances = frame.advances_in(Font::ui(14.0), text, "中文".len()..text.len());
    /// assert_eq!(advances.len(), 6);
    /// # });
    /// ```
    pub fn advances_in(&mut self, font: Font, text: &str, range: Range<usize>) -> Vec<f32> {
        let mut out = vec![0.0; text[range.clone()].chars().count()];
        self.glyphs.fill_advances(font.parts(), text, range, &mut out);
        out
    }
}
