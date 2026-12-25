//! Drawing in monospaced cells: single characters, shaped clusters, emoji sequences and
//! ligature runs, each kept on its cells so that columns stay aligned.

use super::{Frame, full_width};
use crate::geometry::{pixel, pixel_round};
use crate::text::antialias::Raster;
use crate::text::glyphs::{GlyphKey, MAX_SQUEEZE, squeeze_for};
use crate::{Color, Direction, Font, Rect, TextCluster};

mod fit;
mod shaped;

/// How many cells a glyph owns and how many empty cells to its right it may borrow when wider
/// than its own cells.
///
/// A glyph that fits in `cells` ignores `spare` and stays centered in its own cells, so narrow
/// icons never shift right when adjacent to a space. A wider glyph extends into up to
/// `cells + spare` cells at full size, anchored to its first cell, and only narrows or scales down
/// when its ink still exceeds `cells + spare`.
///
/// # Examples
///
/// ```
/// use fui_render::CellSpan;
///
/// let span = CellSpan::new(1).with_spare(1);
/// assert_eq!((span.cells, span.spare), (1, 1));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellSpan {
    /// Logical cells the glyph owns (used for centering when it fits).
    pub cells: usize,
    /// Extra empty cells to the right that an oversized glyph may borrow before shrinking.
    pub spare: usize,
}

impl CellSpan {
    /// A span of `cells` cells with no spare cells to borrow.
    pub const fn new(cells: usize) -> Self {
        Self { cells, spare: 0 }
    }

    /// Allows an oversized glyph to extend into up to `spare` empty cells to its right.
    #[must_use]
    pub const fn with_spare(self, spare: usize) -> Self {
        Self { spare, ..self }
    }
}

impl From<usize> for CellSpan {
    fn from(cells: usize) -> Self {
        Self::new(cells)
    }
}

impl Frame<'_> {
    /// Draws `c` in `cells` cells of `cell` logical pixels from `x`.
    ///
    /// A narrower glyph is centered in its cells. One whose advance exceeds them is kept inside
    /// them, shifting its ink to the center when it fits and shrinking it otherwise. A letter or
    /// digit is first narrowed, by up to a third, so that it keeps its height; one that still does
    /// not fit, and any symbol, is scaled down. Shrunk letters and digits keep the baseline, while
    /// shrunk symbols keep the vertical center of their ink. Box drawing and block elements keep
    /// their full size so lines join; when one is as wide as its cell it is also stretched to the
    /// whole pixels of the cell, so that neighbors meet with no seam.
    ///
    /// A character looks the same in every cell, wherever the cell falls. At a fractional scale
    /// the cells of a row are not all the same distance apart; pass a `cell` from
    /// [`Metrics::on_pixel_grid`](crate::Metrics::on_pixel_grid) to space them evenly.
    ///
    /// Cells suit monospaced fonts: a proportional font's widest letters are narrowed to fit, and
    /// its narrow ones float in their cells.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let clip = frame.bounds();
    /// let ink = Color::hex(0x18181b);
    /// let cell = frame.metrics(Font::mono(14.0)).cell;
    /// for (column, c) in "ls -a".chars().enumerate() {
    ///     let x = 10.0 + column as f32 * cell;
    ///     frame.cell_char(Font::mono(14.0), (x, 30.0), cell, 1, c, ink, clip);
    /// }
    /// // A wide character takes two cells.
    /// frame.cell_char(Font::mono(14.0), (10.0, 60.0), cell, 2, '中', ink, clip);
    /// # });
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn cell_char(
        &mut self,
        font: Font,
        (x, baseline): (f32, f32),
        cell: f32,
        cells: usize,
        c: char,
        color: Color,
        clip: Rect,
    ) {
        self.cell_char_in(
            font,
            (x, baseline),
            cell,
            CellSpan::new(cells),
            c,
            color,
            clip,
        );
    }

    /// Draws `c` in `span`, allowing an oversized glyph to borrow up to `span.spare` empty cells
    /// to its right before narrowing or scaling down.
    ///
    /// A glyph whose advance fits in `span.cells` ignores `span.spare` and is drawn identically to
    /// [`Self::cell_char`]. Box drawing and block elements also keep their own `span.cells` width.
    ///
    /// When `span.spare > 0`, the caller's `clip` and partial-redraw damage must cover all
    /// `span.cells + span.spare` cells, and repainting a changed trailing cell should also repaint
    /// this cell.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{CellSpan, Color, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let clip = frame.bounds();
    /// let ink = Color::hex(0x18181b);
    /// let font = Font::mono(14.0);
    /// let cell = frame.metrics(font).cell;
    /// // Borrow one trailing empty cell when a symbol is wider than a single cell.
    /// frame.cell_char_in(font, (10.0, 30.0), cell, CellSpan::new(1).with_spare(1), '★', ink, clip);
    /// # });
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn cell_char_in(
        &mut self,
        font: Font,
        (x, baseline): (f32, f32),
        cell: f32,
        span: CellSpan,
        c: char,
        color: Color,
        clip: Rect,
    ) {
        let (kind, style, size) = font.parts();
        let width = cell * span.cells as f32;
        let max_width = cell * span.cells.saturating_add(span.spare) as f32;
        let resolved = self.glyphs.lookup_styled(kind, style, size, c);
        let synthesized = (self.slanted(style, resolved.slot), resolved.widen);
        let found = (resolved.slot, resolved.glyph);
        // A line or block as wide as its cell is stretched to the pixels of the cell, so that
        // neighbors meet with no seam; one wider, such as a two-cell block in one cell, keeps its
        // size and reaches into the next cell.
        if joins_neighbors(c) && (resolved.font_advance - width).abs() <= width / 10.0 {
            let fit = (width * self.scale).round().clamp(1.0, f32::from(u16::MAX)) as u16;
            let (oblique, widen) = synthesized;
            self.draw_glyph_at_size(
                (oblique, widen, 0, fit),
                (size, size),
                (x, baseline),
                c,
                found,
                color,
                clip,
            );
            return;
        }
        // Synthesized bold widens the advance, so a glyph filling its cell is judged without it.
        if resolved.font_advance <= width {
            let offset = ((width - resolved.advance) / 2.0).max(0.0);
            self.draw_glyph(
                synthesized,
                size,
                (x + offset, baseline),
                c,
                found,
                color,
                clip,
            );
        } else if joins_neighbors(c) {
            self.draw_glyph(synthesized, size, (x, baseline), c, found, color, clip);
        } else {
            self.draw_wide_cell_char(
                synthesized,
                size,
                (x, baseline),
                max_width,
                span.spare > 0,
                c,
                found,
                color,
                clip,
            );
        }
    }

    /// Draws `run` one character per cell of `cell` logical pixels from `x`.
    ///
    /// `(x, baseline)` is the left end of the first cell on the baseline. Each character,
    /// including spaces and controls, takes one cell and is drawn as [`Self::cell_char`] draws
    /// it in one cell. The font, color, clip, size and baseline are set up once for the run
    /// instead of once per character. Characters outside ASCII are drawn with [`Self::cell_char`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Font};
    /// # fui_render::doctest::frame(|frame| {
    /// let clip = frame.bounds();
    /// let ink = Color::hex(0x18181b);
    /// let font = Font::mono(14.0);
    /// let cell = frame.metrics(font).cell;
    /// frame.cell_ascii_run(font, (10.0, 30.0), cell, "let x = 1;", ink, clip);
    /// # });
    /// ```
    pub fn cell_ascii_run(
        &mut self,
        font: Font,
        (x, baseline): (f32, f32),
        cell: f32,
        run: &str,
        color: Color,
        clip: Rect,
    ) {
        if run.is_empty() {
            return;
        }
        let faded = self.faded(color);
        if faded.a <= 0.0 {
            return;
        }
        let (kind, style, size) = font.parts();
        let shared = self.glyph_run(size, baseline, faded, clip);
        // The slot-dependent values are reused while the slot stays the same, as it does for
        // almost every run.
        let mut cached: Option<(u8, bool, Raster, bool)> = None;
        for (column, c) in run.chars().enumerate() {
            let at = (x + column as f32 * cell, baseline);
            if !c.is_ascii() {
                self.cell_char(font, at, cell, 1, c, color, clip);
                continue;
            }
            if c.is_ascii_whitespace() || c.is_ascii_control() {
                continue;
            }
            let resolved = self.glyphs.lookup_styled(kind, style, size, c);
            let (slot, oblique, raster, hinted) = match cached {
                Some((slot, oblique, raster, hinted)) if slot == resolved.slot => {
                    (slot, oblique, raster, hinted)
                }
                _ => {
                    let oblique = self.slanted(style, resolved.slot);
                    let (raster, hinted) = self.glyphs.raster(
                        resolved.slot,
                        shared.size_quarters,
                        self.antialias,
                        self.opaque,
                    );
                    cached = Some((resolved.slot, oblique, raster, hinted));
                    (resolved.slot, oblique, raster, hinted)
                }
            };
            let synthesized = (oblique, resolved.widen);
            let found = (slot, resolved.glyph);
            if resolved.font_advance <= cell {
                let offset = ((cell - resolved.advance) / 2.0).max(0.0);
                let whole = self.glyphs.fonts.is_emoji_slot(slot);
                self.draw_run_glyph(
                    &shared,
                    synthesized,
                    (at.0 + offset, whole),
                    found,
                    (raster, hinted),
                );
            } else {
                self.draw_wide_cell_char(synthesized, size, at, cell, false, c, found, color, clip);
            }
        }
    }
}

/// Whether `c` is a letter or digit that stays itself when narrowed. East Asian wide characters
/// and enclosed ones, whose circles would turn into ovals, are scaled down instead.
fn narrowable(c: char) -> bool {
    c.is_alphanumeric()
        && !full_width(c)
        && !matches!(
            c,
            '\u{2460}'..='\u{24ff}' | '\u{2776}'..='\u{2793}' | '\u{1f100}'..='\u{1f1ff}'
        )
}

fn joins_neighbors(c: char) -> bool {
    matches!(
        c,
        '\u{2500}'..='\u{257f}'
            | '\u{2580}'..='\u{259f}'
            | '\u{e0a0}'..='\u{e0d7}'
            | '\u{1fb00}'..='\u{1fbff}'
    )
}

#[cfg(test)]
mod tests;
