//! 字形、亚像素掩码与 RGBA 图像，以及按行访问。

use super::*;

impl Canvas<'_> {
    /// Draws a glyph's bitmap of `format` the size of `area`: in `color`, or at the opacity
    /// `color` (0–255) for color glyphs.
    pub(crate) fn glyph(
        &mut self,
        format: GlyphFormat,
        area: IRect,
        data: &[u8],
        color: u32,
        clip: IRect,
    ) {
        match format {
            GlyphFormat::Coverage => self.coverage(area, data, color, clip),
            GlyphFormat::Subpixel => self.subpixel(area, data, color, clip),
            GlyphFormat::Color => self.rgba(area, data, color, clip),
        }
    }

    /// Draws red, green and blue coverage, three bytes per pixel of `area`, in `color`, without
    /// remapping coverage. Each channel blends by its own coverage.
    ///
    /// # Panics
    ///
    /// Panics if `data` is shorter than three bytes per pixel of `area` and the visible part
    /// reaches past it.
    pub(crate) fn subpixel(&mut self, area: IRect, data: &[u8], color: u32, clip: IRect) {
        let alpha = (color >> 24) & 0xff;
        let Some(v) = self.visible(area, clip).filter(|_| alpha > 0) else {
            return;
        };
        let (w, cols) = (area.width(), v.width());

        for y in v.y0..v.y1 {
            let src = ((y - area.y0) as usize * w + (v.x0 - area.x0) as usize) * 3;
            let coverage = data[src..src + cols * 3].as_chunks::<3>().0;
            for (p, &rgb) in self.row(y, v).iter_mut().zip(coverage) {
                let rgb = match alpha {
                    255 => rgb.map(u32::from),
                    _ => rgb.map(|m| div255(alpha * u32::from(m))),
                };
                match rgb {
                    [0, 0, 0] => {}
                    [r, g, b] if r == g && g == b => *p = mix(*p, color, r),
                    rgb => *p = mix_channels(*p, color, rgb),
                }
            }
        }
    }

    /// Draws a non-premultiplied RGBA8 bitmap the size of `area` at `opacity` (0–255).
    ///
    /// # Panics
    ///
    /// Panics if `data` is shorter than 4 bytes per pixel of `area` and the visible part reaches
    /// past it.
    pub(crate) fn rgba(&mut self, area: IRect, data: &[u8], opacity: u32, clip: IRect) {
        match self.alpha {
            true => self.rgba_as::<true>(area, data, opacity, clip),
            false => self.rgba_as::<false>(area, data, opacity, clip),
        }
    }

    /// [`Self::rgba`] with the canvas mode fixed, so that its loops do not branch on it.
    pub(super) fn rgba_as<const ALPHA: bool>(
        &mut self,
        area: IRect,
        data: &[u8],
        opacity: u32,
        clip: IRect,
    ) {
        let Some(v) = self.visible(area, clip) else {
            return;
        };
        let (w, cols) = (area.width(), v.width());
        let alpha = ALPHA;

        for y in v.y0..v.y1 {
            let src = ((y - area.y0) as usize * w + (v.x0 - area.x0) as usize) * 4;

            for (p, rgba) in
                self.row(y, v).iter_mut().zip(data[src..src + cols * 4].as_chunks::<4>().0)
            {
                let [r, g, b, a] = rgba.map(u32::from);
                let color = (a << 24) | (r << 16) | (g << 8) | b;
                *p = if alpha {
                    blend_alpha(*p, color, opacity)
                } else {
                    blend(*p, color, opacity)
                };
            }
        }
    }

    /// Scales a non-premultiplied RGBA bitmap of `size` into `area` by nearest neighbor.
    ///
    /// # Panics
    ///
    /// Panics if `data` is shorter than 4 bytes per pixel of `size`.
    pub(crate) fn rgba_scaled(
        &mut self,
        area: IRect,
        (width, height): (usize, usize),
        data: &[u8],
        opacity: u32,
        clip: IRect,
    ) {
        match self.alpha {
            true => self.rgba_scaled_as::<true>(area, (width, height), data, opacity, clip),
            false => self.rgba_scaled_as::<false>(area, (width, height), data, opacity, clip),
        }
    }

    /// [`Self::rgba_scaled`] with the canvas mode fixed, so that its loops do not branch on it.
    pub(super) fn rgba_scaled_as<const ALPHA: bool>(
        &mut self,
        area: IRect,
        (width, height): (usize, usize),
        data: &[u8],
        opacity: u32,
        clip: IRect,
    ) {
        let Some(v) = self.visible(area, clip) else {
            return;
        };
        if width == 0 || height == 0 {
            return;
        }
        let (w, h) = (area.width(), area.height());
        // 32-bit fraction fixed point. The step must round up, or pixels on a source boundary
        // take the previous pixel, unlike the vertical integer division.
        let step = ((width as u64) << 32).div_ceil(w as u64);
        let first = (v.x0 - area.x0) as u64 * step;
        let alpha = ALPHA;
        for y in v.y0..v.y1 {
            let row = ((y - area.y0) as usize * height / h).min(height - 1);
            let line = &data[row * width * 4..(row + 1) * width * 4];
            let mut at = first;
            for p in self.row(y, v) {
                let x = ((at >> 32) as usize).min(width - 1) * 4;
                let [r, g, b, a] = [line[x], line[x + 1], line[x + 2], line[x + 3]].map(u32::from);
                let color = (a << 24) | (r << 16) | (g << 8) | b;
                *p = if alpha {
                    blend_alpha(*p, color, opacity)
                } else {
                    blend(*p, color, opacity)
                };
                at += step;
            }
        }
    }

    pub(crate) fn visible(&self, area: IRect, clip: IRect) -> Option<IRect> {
        let canvas = IRect::new(0, 0, self.width as i32, self.height as i32);
        let v = area.intersect(clip).intersect(canvas).intersect(self.region);
        (!v.is_empty()).then_some(v)
    }

    pub(super) fn row(&mut self, y: i32, v: IRect) -> &mut [u32] {
        self.span(y, v.x0, v.x1)
    }

    pub(super) fn span(&mut self, y: i32, x0: i32, x1: i32) -> &mut [u32] {
        let start = (y as usize - self.top) * self.stride;
        &mut self.px[start + x0 as usize..start + x1 as usize]
    }
}
