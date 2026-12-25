//! 文本测量、插入符查询与选区。

use super::*;

impl FontSystem {
    /// Returns the width of `text` in logical pixels, the same as [`Frame::measure`].
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Font, FontSet, FontSystem};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let fonts = FontSystem::new(&FontSet::default())?;
    /// let font = Font::ui(14.0);
    /// assert!(fonts.measure(font, "wider") > fonts.measure(font, "wide"));
    /// # Ok(())
    /// # }
    /// ```
    pub fn measure(&self, font: Font, text: &str) -> f32 {
        let (kind, style, size) = font.parts();
        self.0.borrow_mut().measure(kind, style, size, text)
    }

    /// Measures one line of a paragraph of direction `dir`, as [`Frame::text_line`] draws it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Direction, Font, FontSet, FontSystem};
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let fonts = FontSystem::new(&FontSet::default())?;
    /// let width = fonts.measure_line(Font::ui(14.0), "שלום 123", Direction::Rtl);
    /// assert!(width > 0.0);
    /// # Ok(())
    /// # }
    /// ```
    pub fn measure_line(&self, font: Font, text: &str, dir: Direction) -> f32 {
        self.0.borrow_mut().measure_line(font.parts(), text, dir)
    }

    /// Returns the width of the byte `range` of `text` in logical pixels, measured as part of all
    /// of `text`, as [`Frame::measure_in`] does.
    ///
    /// # Panics
    ///
    /// Panics if `range` is out of bounds, reversed, or splits a character.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Font, FontSet, FontSystem};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let fonts = FontSystem::new(&FontSet::default())?;
    /// let text = "中文——text";
    /// let width = fonts.measure_in(Font::ui(14.0), text, "中文".len()..text.len());
    /// assert!(width > 0.0);
    /// # Ok(())
    /// # }
    /// ```
    pub fn measure_in(&self, font: Font, text: &str, range: std::ops::Range<usize>) -> f32 {
        self.0.borrow_mut().measure_in(font.parts(), text, range)
    }

    /// Passes the clusters of `text`, shaped as one line of a paragraph with direction `dir`,
    /// to `each`, from left to right; see [`TextCluster`].
    ///
    /// A grid of cells gives each cluster the cells its width needs, and draws it with
    /// [`Frame::cell_text`].
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Direction, Font, FontSet, FontSystem};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let fonts = FontSystem::new(&FontSet::default())?;
    /// let font = Font::mono(14.0);
    /// let cell = fonts.metrics(font).cell;
    /// let mut columns = 0;
    /// fonts.clusters(font, "ab", Direction::Ltr, |cluster| {
    ///     columns += (cluster.width / cell).round().max(1.0) as usize;
    /// });
    /// assert_eq!(columns, 2);
    /// # Ok(())
    /// # }
    /// ```
    pub fn clusters(&self, font: Font, text: &str, dir: Direction, each: impl FnMut(TextCluster)) {
        self.0.borrow_mut().clusters(font.parts(), text, dir, each);
    }

    /// Returns the caret x before byte `index`, as [`Frame::caret_x`] does, for layout before
    /// drawing.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Direction, Font, FontSet, FontSystem};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let fonts = FontSystem::new(&FontSet::default())?;
    /// let font = Font::ui(14.0);
    /// let end = fonts.caret_x(font, "abc", Direction::Ltr, 3);
    /// assert!((end - fonts.measure(font, "abc")).abs() < 0.5);
    /// # Ok(())
    /// # }
    /// ```
    pub fn caret_x(&self, font: Font, text: &str, dir: Direction, index: usize) -> f32 {
        let (kind, style, size) = font.parts();
        self.0.borrow_mut().caret_x(kind, style, size, text, dir, index)
    }

    /// Measures the row `range` of the paragraph `text` in direction `dir`, as
    /// [`Frame::measure_row`] does, for layout before drawing.
    ///
    /// # Panics
    ///
    /// Panics if the range is out of bounds, reversed, or splits a character.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Direction, Font, FontSet, FontSystem};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let fonts = FontSystem::new(&FontSet::default())?;
    /// let width = fonts.measure_row(Font::ui(14.0), "abc (def)", 4..9, Direction::Ltr);
    /// assert!(width > 0.0);
    /// # Ok(())
    /// # }
    /// ```
    pub fn measure_row(
        &self,
        font: Font,
        text: &str,
        range: std::ops::Range<usize>,
        dir: Direction,
    ) -> f32 {
        let (kind, style, size) = font.parts();
        let row = self.0.borrow_mut().line_row((kind, style, size), text, range.clone(), dir);
        match row {
            Some(line) => line.width,
            None => self.measure_line(font, &text[range], dir),
        }
    }

    /// Returns the caret x before byte `index` of the paragraph `text`, from the left edge of its
    /// row `range`, as [`Frame::text_row`] draws it and [`Self::caret_x`] places a whole line's.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Direction, Font, FontSet, FontSystem};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let fonts = FontSystem::new(&FontSet::default())?;
    /// let font = Font::ui(14.0);
    /// let x = fonts.caret_x_row(font, "abc (def)", 4..9, Direction::Ltr, 4);
    /// assert_eq!(x, 0.0);
    /// # Ok(())
    /// # }
    /// ```
    pub fn caret_x_row(
        &self,
        font: Font,
        text: &str,
        range: std::ops::Range<usize>,
        dir: Direction,
        index: usize,
    ) -> f32 {
        let index = index.clamp(range.start, range.end);
        let start = range.start;
        let (kind, style, size) = font.parts();
        let row = self.0.borrow_mut().line_row((kind, style, size), text, range.clone(), dir);
        match row {
            Some(line) => line.caret_x(&text[range], index - start),
            None => {
                self.0.borrow_mut().caret_x(kind, style, size, &text[range], dir, index - start)
            }
        }
    }

    /// Returns the byte of `text` whose caret is nearest `x` from the left edge of its row
    /// `range`, cut to the row, as [`Self::index_at`] does for a whole line.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Direction, Font, FontSet, FontSystem};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let fonts = FontSystem::new(&FontSet::default())?;
    /// let font = Font::ui(14.0);
    /// let text = "abc (def)";
    /// assert_eq!(fonts.index_at_row(font, text, 4..9, Direction::Ltr, -5.0), 4);
    /// assert_eq!(fonts.index_at_row(font, text, 4..9, Direction::Ltr, 500.0), 9);
    /// # Ok(())
    /// # }
    /// ```
    pub fn index_at_row(
        &self,
        font: Font,
        text: &str,
        range: std::ops::Range<usize>,
        dir: Direction,
        x: f32,
    ) -> usize {
        let start = range.start;
        let (kind, style, size) = font.parts();
        let row = self.0.borrow_mut().line_row((kind, style, size), text, range.clone(), dir);
        match row {
            Some(line) => start + line.index_at(&text[range], x),
            None => start + self.0.borrow_mut().index_at(kind, style, size, &text[range], dir, x),
        }
    }

    /// Returns the byte index whose caret is nearest `x`, as [`Frame::index_at`] does, for hit
    /// testing before drawing.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Direction, Font, FontSet, FontSystem};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let fonts = FontSystem::new(&FontSet::default())?;
    /// let font = Font::ui(14.0);
    /// assert_eq!(fonts.index_at(font, "abc", Direction::Ltr, 0.0), 0);
    /// assert_eq!(fonts.index_at(font, "abc", Direction::Ltr, 1000.0), 3);
    /// # Ok(())
    /// # }
    /// ```
    pub fn index_at(&self, font: Font, text: &str, dir: Direction, x: f32) -> usize {
        let (kind, style, size) = font.parts();
        self.0.borrow_mut().index_at(kind, style, size, text, dir, x)
    }

    /// Passes the left and right edge of each stretch of the selected bytes `range` to `span`,
    /// as [`Frame::selection_spans`] does, for layout before drawing.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Direction, Font, FontSet, FontSystem};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let fonts = FontSystem::new(&FontSet::default())?;
    /// let mut width = 0.0;
    /// fonts.selection_spans(Font::ui(14.0), "abc", Direction::Ltr, 0..2, |left, right| {
    ///     width += right - left;
    /// });
    /// assert!(width > 0.0);
    /// # Ok(())
    /// # }
    /// ```
    pub fn selection_spans(
        &self,
        font: Font,
        text: &str,
        dir: Direction,
        range: std::ops::Range<usize>,
        span: impl FnMut(f32, f32),
    ) {
        let (kind, style, size) = font.parts();
        self.0.borrow_mut().spans(kind, style, size, text, dir, range, span);
    }
}
