//! 将超出自身单元格的字形收进单元格内：居中、收窄或缩小。

use super::*;

impl Frame<'_> {
    /// Fits a glyph whose advance exceeds its cells inside `x..x + width`, centering its ink when
    /// it fits, then narrowing a letter or digit, then scaling down. Shrunk letters and digits keep
    /// the baseline, while shrunk symbols keep the vertical center of their ink.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_wide_cell_char(
        &mut self,
        (oblique, widen): (bool, u8),
        size: f32,
        (x, baseline): (f32, f32),
        width: f32,
        borrowed: bool,
        c: char,
        (slot, glyph): (u8, u16),
        color: Color,
        clip: Rect,
    ) {
        if self.faded(color).a <= 0.0 || c.is_whitespace() || c.is_control() {
            return;
        }
        let s = self.scale;
        let cell_x0 = pixel_round(x * s);
        // The width of the cells in whole pixels, the same wherever they fall: measured between
        // rounded edges it is a pixel apart from one cell to the next, and a repeated character
        // would be fitted to different sizes and wobble.
        let room = (width * s).round() as i32;
        if room <= 0 {
            return;
        }
        let (orig_q, logical) = crate::text::quantize(size);
        let (quarters, size_px) = crate::text::quantize(logical * s);
        let dark = super::super::is_light_ink(color);
        let gamma = &self.gamma[usize::from(dark)];
        let mut key = GlyphKey {
            slot,
            glyph,
            size: quarters,
            subpixel: 0,
            oblique,
            widen,
            squeeze: 0,
            fit: 0,
            dark,
            // Ink is measured the same however text is antialiased.
            raster: Raster::Grayscale,
            hinted: self.hinted(slot, quarters),
        };
        let Some(measured) = self.glyphs.get(key, size_px, size, gamma) else {
            return;
        };
        let (mut left, mut width_px, mut draw_size) =
            (i32::from(measured.left), i32::from(measured.width), size);
        let orig_center = f32::from(measured.top) - f32::from(measured.height) / 2.0;
        let ink_x0 = pixel((x * s).floor()) + left;
        let ink_x1 = pixel((x * s).ceil()) + left + width_px;
        let at = if ink_x0 >= cell_x0 && ink_x1 <= cell_x0 + room {
            (x, baseline)
        } else {
            let mut draw_baseline = baseline;
            if width_px > room && narrowable(c) {
                // The width says how much to take off, but not what slant and soft edges add.
                key.squeeze = squeeze_for(room, width_px);
                loop {
                    let Some(narrowed) = self.glyphs.get(key, size_px, size, gamma) else {
                        return;
                    };
                    (left, width_px) = (i32::from(narrowed.left), i32::from(narrowed.width));
                    if width_px <= room || key.squeeze == MAX_SQUEEZE {
                        break;
                    }
                    key.squeeze += 1;
                }
            }
            if width_px > room {
                let mut scaled_center = orig_center;
                let (q, _) = crate::text::quantize(logical * room as f32 / width_px as f32);
                let mut q = q.min(orig_q.saturating_sub(1)).max(1);
                for step in 0..3 {
                    draw_size = q as f32 / 4.0;
                    let (quarters, size_px) = crate::text::quantize(draw_size * s);
                    (key.size, key.hinted) = (quarters, self.hinted(slot, quarters));
                    let Some(scaled) = self.glyphs.get(key, size_px, size, gamma) else {
                        return;
                    };
                    (left, width_px) = (i32::from(scaled.left), i32::from(scaled.width));
                    scaled_center = f32::from(scaled.top) - f32::from(scaled.height) / 2.0;
                    if width_px <= room || q == 1 || step == 2 {
                        break;
                    }
                    q -= 1;
                }
                if !c.is_alphanumeric() {
                    // Keep scaled symbols vertically centered on their original ink, while letters
                    // and digits stay on the baseline.
                    let shift = pixel_round(scaled_center - orig_center);
                    draw_baseline = (pixel_round(baseline * s) + shift) as f32 / s;
                }
            }
            let target = if borrowed && width_px <= room && key.squeeze == 0 && draw_size == size {
                // Keep a borrowed full-size glyph anchored to its first cell instead of centering
                // it across the borrowed trailing cells.
                ink_x0.clamp(cell_x0, cell_x0 + room - width_px)
            } else {
                cell_x0 + (room - width_px) / 2
            };
            // Whole physical pixel pen position snaps to subpixel 0 in `draw_glyph`, which reuses
            // the measured cache entry for grayscale text.
            ((target - left) as f32 / s, draw_baseline)
        };
        self.draw_glyph_at_size(
            (oblique, widen, key.squeeze, 0),
            (draw_size, size),
            at,
            c,
            (slot, glyph),
            color,
            clip,
        );
    }
}
