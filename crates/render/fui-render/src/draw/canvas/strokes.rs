//! 描边、多边形填充与覆盖率掩码填充。

use super::*;

impl Canvas<'_> {
    /// Strokes `shapes` with round caps and joins, moved by `shift` whole physical pixels;
    /// coordinates and `width` are logical pixels.
    ///
    /// Each pixel blends once, so translucent crossings do not darken.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn stroke(
        &mut self,
        shapes: &[Stroke],
        width: f32,
        scale: f32,
        shift: (i32, i32),
        color: u32,
        clip: IRect,
        scratch: &mut VectorScratch,
    ) {
        draw_strokes_direct(self, shapes, width, scale, shift, color, clip, scratch);
    }

    /// Draws an 8-bit coverage mask the size of `area` in `color`, without remapping coverage.
    ///
    /// # Panics
    ///
    /// Panics if `data` is shorter than the area of `area` and the visible part reaches past it.
    pub(crate) fn coverage(&mut self, area: IRect, data: &[u8], color: u32, clip: IRect) {
        match self.alpha {
            true => self.coverage_as::<true>(area, data, color, clip),
            false => self.coverage_as::<false>(area, data, color, clip),
        }
    }

    /// [`Self::coverage`] with the canvas mode fixed, so that its loops do not branch on it.
    pub(super) fn coverage_as<const ALPHA: bool>(
        &mut self,
        area: IRect,
        data: &[u8],
        color: u32,
        clip: IRect,
    ) {
        let opacity = (color >> 24) & 0xff;
        let Some(v) = self.visible(area, clip).filter(|_| opacity > 0) else {
            return;
        };
        let (w, cols) = (area.width(), v.width());
        let alpha = ALPHA;

        for y in v.y0..v.y1 {
            let src = (y - area.y0) as usize * w + (v.x0 - area.x0) as usize;
            let mask = &data[src..src + cols];
            let row = self.row(y, v);

            match (alpha, opacity == 255) {
                (false, true) => wide::mix_mask(row, mask, color),
                (true, true) => wide::mix_mask_alpha(row, mask, color),
                (false, false) => wide::mix_mask_opacity(row, mask, color, opacity),
                (true, false) => wide::mix_mask_opacity_alpha(row, mask, color, opacity),
            }
        }
    }

    /// Fills an antialiased convex polygon (physical pixels, either winding), moved by `shift`
    /// whole pixels, 4 scanlines per row.
    pub(crate) fn polygon(
        &mut self,
        points: &[(f32, f32)],
        shift: (i32, i32),
        color: u32,
        clip: IRect,
        cover: &mut Vec<f32>,
    ) {
        match self.alpha {
            true => self.polygon_as::<true>(points, shift, color, clip, cover),
            false => self.polygon_as::<false>(points, shift, color, clip, cover),
        }
    }

    /// [`Self::polygon`] with the canvas mode fixed, so that its loops do not branch on it.
    pub(super) fn polygon_as<const ALPHA: bool>(
        &mut self,
        points: &[(f32, f32)],
        shift: (i32, i32),
        color: u32,
        clip: IRect,
        cover: &mut Vec<f32>,
    ) {
        if points.len() < 3 {
            return;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in points {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        let area = IRect {
            x0: pixel(x0.floor()),
            y0: pixel(y0.floor()),
            x1: pixel(x1.ceil()),
            y1: pixel(y1.ceil()),
        };
        let Some(v) = self.visible(area.translate(shift), clip) else {
            return;
        };
        cover.clear();
        cover.resize(v.width(), 0.0);
        // Crossings are found where the points are, before the shift.
        let (dx, dy) = shift;
        let (vx0, vx1) = (v.x0 - dx, v.x1 - dx);
        let alpha = ALPHA;
        for y in v.y0..v.y1 {
            cover.fill(0.0);
            for k in 0..4 {
                let sy = (y - dy) as f32 + 0.125 + k as f32 * 0.25;
                // A convex polygon spans from the leftmost to the rightmost crossing.
                let (mut l, mut r) = (f32::MAX, f32::MIN);
                for (i, &(ax, ay)) in points.iter().enumerate() {
                    let (bx, by) = points[(i + 1) % points.len()];
                    if (ay <= sy) == (by <= sy) {
                        continue;
                    }
                    let x = ax + (sy - ay) / (by - ay) * (bx - ax);
                    (l, r) = (l.min(x), r.max(x));
                }
                if l >= r {
                    continue;
                }
                let (from, to) = ((l.floor() as i32).max(vx0), (r.ceil() as i32).min(vx1));
                for x in from..to {
                    let part = (r.min(x as f32 + 1.0) - l.max(x as f32)).clamp(0.0, 1.0);
                    cover[(x - vx0) as usize] += part * 0.25;
                }
            }
            for (p, &c) in self.row(y, v).iter_mut().zip(cover.iter()) {
                let cov = (c.min(1.0) * 255.0).round() as u32;
                if cov > 0 {
                    *p = if alpha {
                        blend_alpha(*p, color, cov)
                    } else {
                        blend(*p, color, cov)
                    };
                }
            }
        }
    }
}
