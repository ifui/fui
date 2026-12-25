//! 字形度量与栅格化。

use super::*;

impl Frame<'_> {
    /// Whether glyphs of `slot` at `quarters` (physical pixels × 4) are drawn hinted, for measuring
    /// them as they are drawn.
    pub(super) fn hinted(&mut self, slot: u8, quarters: u32) -> bool {
        self.glyphs.raster(slot, quarters, self.antialias, self.opaque).1
    }

    /// Returns how far the ink of `c` drawn with `style` reaches above and below the baseline, in
    /// logical pixels, below positive; `None` for characters without ink, such as spaces.
    ///
    /// Formula layout sizes radicals, fraction bars and brackets by it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Font, FontKind};
    /// # fui_render::doctest::frame(|frame| {
    /// if let Some((above, below)) = frame.ink(Font::new(FontKind::Math, 20.0), '(') {
    ///     // A bracket reaches below the baseline.
    ///     assert!(above > 0.0 && below > 0.0);
    /// }
    /// assert_eq!(frame.ink(Font::ui(20.0), ' '), None);
    /// # });
    /// ```
    pub fn ink(&mut self, font: Font, c: char) -> Option<(f32, f32)> {
        let (kind, style, size) = font.parts();
        let resolved = self.glyphs.lookup_styled(kind, style, size, c);
        let s = self.scale;
        let (_, logical) = crate::text::quantize(size);
        let (quarters, size_px) = crate::text::quantize(logical * s);
        let key = GlyphKey {
            slot: resolved.slot,
            glyph: resolved.glyph,
            size: quarters,
            subpixel: 0,
            oblique: self.slanted(style, resolved.slot),
            widen: resolved.widen,
            squeeze: 0,
            fit: 0,
            dark: false,
            raster: Raster::Grayscale,
            hinted: self.hinted(resolved.slot, quarters),
        };
        let glyph = self.glyphs.get(key, size_px, size, &self.gamma[0])?;
        (glyph.height > 0).then(|| {
            let top = f32::from(glyph.top) / s;
            (top, f32::from(glyph.height) / s - top)
        })
    }

    /// Returns the metrics of `kind` at `size`, as [`FontSystem::metrics`](crate::FontSystem::metrics).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Font;
    /// # fui_render::doctest::frame(|frame| {
    /// let metrics = frame.metrics(Font::ui(14.0));
    /// // The line height is the ascent plus the descent.
    /// let line = metrics.ascent + metrics.descent;
    /// assert!(line > 14.0 * 0.8);
    /// # });
    /// ```
    pub fn metrics(&self, font: Font) -> Metrics {
        self.glyphs.metrics(font.kind, font.size)
    }

    /// Returns whether glyphs of `slot` are slanted: italic is asked for and the font is upright,
    /// so that fallback fonts lean with the rest of the line.
    pub(crate) fn slanted(&self, style: FontStyle, slot: u8) -> bool {
        style.italic && !self.glyphs.fonts.is_italic_slot(slot)
    }

    /// Returns the color, clip, size and baseline shared by glyphs of a run, with `color`
    /// already faded.
    pub(super) fn glyph_run(&self, size: f32, baseline: f32, color: Color, clip: Rect) -> GlyphRun {
        let scale = self.scale;
        let (_, logical) = crate::text::quantize(size);
        let (size_quarters, size_px) = crate::text::quantize(logical * scale);
        GlyphRun {
            color,
            clip: self.clip(clip),
            scale,
            baseline_px: pixel_round(baseline * scale),
            size,
            size_px,
            size_quarters,
        }
    }

    /// Draws a glyph of a run whose shared values are already in `run`; `whole` snaps it to
    /// whole pixels, as wide and emoji glyphs do.
    pub(super) fn draw_run_glyph(
        &mut self,
        run: &GlyphRun,
        (oblique, widen): (bool, u8),
        (x, whole): (f32, bool),
        (slot, glyph): (u8, u16),
        (raster, hinted): (Raster, bool),
    ) {
        let x_quarters = if whole {
            round_half_up(x * run.scale) * 4.0
        } else {
            round_half_up(x * run.scale * 4.0)
        };
        let snapped = (x_quarters / 4.0).floor();
        let subpixel = (x_quarters - snapped * 4.0) as u8;
        let key = GlyphKey {
            slot,
            glyph,
            size: run.size_quarters,
            subpixel,
            oblique,
            widen,
            squeeze: 0,
            fit: 0,
            dark: is_light_ink(run.color),
            raster,
            hinted,
        };
        self.paint_glyph(
            key,
            run.size_px,
            run.size,
            snapped,
            run.baseline_px,
            run.color,
            run.clip,
        );
    }

    /// Draws `c`, resolved to `slot` and `glyph`, slanted and widened as `oblique` and `widen`
    /// say; skips whitespace, controls and clear colors.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_glyph(
        &mut self,
        (oblique, widen): (bool, u8),
        size: f32,
        (x, baseline): (f32, f32),
        c: char,
        (slot, glyph): (u8, u16),
        color: Color,
        clip: Rect,
    ) {
        self.draw_glyph_at_size(
            (oblique, widen, 0, 0),
            (size, size),
            (x, baseline),
            c,
            (slot, glyph),
            color,
            clip,
        );
    }

    /// Allows fitting ink into a cell while retaining the glyph design selected during layout:
    /// narrowed by `squeeze` sixteenths, or stretched until its advance is `fit` pixels, scaled to
    /// `size` and designed for `optical_size`. A fitted glyph sits on a whole pixel, so that
    /// neighbors meet exactly.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_glyph_at_size(
        &mut self,
        (oblique, widen, squeeze, fit): (bool, u8, u8, u16),
        (size, optical_size): (f32, f32),
        (x, baseline): (f32, f32),
        c: char,
        (slot, glyph): (u8, u16),
        color: Color,
        clip: Rect,
    ) {
        let color = self.faded(color);
        if color.a <= 0.0 || c.is_whitespace() || c.is_control() {
            return;
        }
        let run = self.glyph_run(size, baseline, color, clip);

        // Quarter-pixel positions; full-width characters and emoji snap to whole pixels.
        let x_quarters = if fit > 0 || full_width(c) || self.glyphs.fonts.is_emoji_slot(slot) {
            round_half_up(x * run.scale) * 4.0
        } else {
            round_half_up(x * run.scale * 4.0)
        };
        let snapped = (x_quarters / 4.0).floor();
        let subpixel = (x_quarters - snapped * 4.0) as u8;
        let (raster, hinted) =
            self.glyphs.raster(slot, run.size_quarters, self.antialias, self.opaque);
        let key = GlyphKey {
            slot,
            glyph,
            size: run.size_quarters,
            subpixel,
            oblique,
            widen,
            squeeze,
            fit,
            dark: is_light_ink(run.color),
            raster,
            hinted,
        };
        self.paint_glyph(
            key,
            run.size_px,
            optical_size,
            snapped,
            run.baseline_px,
            run.color,
            run.clip,
        );
    }

    /// Rasterizes and blends the glyph `key` at the already snapped pixel `snapped` and
    /// `baseline_px`, with `color` faded and `clip` in physical pixels.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint_glyph(
        &mut self,
        key: GlyphKey,
        size_px: f32,
        optical_size: f32,
        snapped: f32,
        baseline_px: i32,
        color: Color,
        clip: IRect,
    ) {
        let gamma = &self.gamma[usize::from(key.dark)];
        let Some(glyph) = self.glyphs.get(key, size_px, optical_size, gamma) else {
            return;
        };

        let area = IRect::new(
            pixel(snapped) + glyph.left as i32 + self.shift.0,
            baseline_px - glyph.top as i32 + self.shift.1,
            glyph.width as i32,
            glyph.height as i32,
        );

        let format = glyph.format;
        let color = match format {
            GlyphFormat::Color => (color.a.clamp(0.0, 1.0) * 255.0) as u32,
            _ => color.argb(),
        };
        let Some(pending) = self.pending.as_deref_mut() else {
            self.canvas.glyph(format, area, &glyph.data, color, clip);
            return;
        };
        let seen = area.intersect(clip).intersect(self.canvas.region);
        if seen.is_empty() {
            return;
        }
        pending.bounds = Some(pending.bounds.map_or(seen, |b| b.union(seen)));
        pending.pixels += seen.pixels();
        pending.ops.push(GlyphOp {
            data: Arc::clone(&glyph.data),
            area,
            clip,
            color,
            format,
        });
        if pending.ops.len() >= PENDING_LIMIT {
            self.flush();
        }
    }
}
