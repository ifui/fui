//! 字形栅格化与光栅化设置。

use super::*;

impl GlyphCache {
    /// Returns how glyphs of `slot` at `quarters` (physical pixels × 4) are rasterized with
    /// `antialias` onto an `opaque` background or not, and whether they are hinted.
    pub(crate) fn raster(
        &mut self,
        slot: u8,
        quarters: u32,
        antialias: TextAntialias,
        opaque: bool,
    ) -> (Raster, bool) {
        let system = match antialias {
            TextAntialias::System => self.rendering(slot, quarters),
            _ => Rendering::DEFAULT,
        };
        // Fonts' instructions run at a whole number of pixels per em: between two, they snap stems
        // as for one of them, and weights jump from size to size. Fonts also tell where their
        // instructions help: snapping wider stems to whole pixels thickens some by half.
        let whole = quarters.is_multiple_of(4);
        let hinted = self.hinting && system.hinting && whole && self.grid_fits(slot, quarters / 4);
        (antialias.raster(system, opaque), hinted)
    }

    /// Sets the desktop's settings; returns whether they changed.
    pub(crate) fn set_desktop(&mut self, settings: DesktopTextSettings) -> bool {
        if settings == self.desktop {
            return false;
        }
        self.desktop = settings;
        self.renderings.clear();
        self.last_rendering = None;
        true
    }

    /// Sets the text contrast override (`1000..=2200`, or `None` for the default); returns
    /// whether it changed.
    pub(crate) fn set_contrast(&mut self, contrast: Option<u16>) -> bool {
        let contrast = contrast.map(|c| c.clamp(1000, 2200));
        if contrast == self.contrast {
            return false;
        }
        self.contrast = contrast;
        self.glyphs.clear();
        true
    }

    pub(crate) fn contrast(&self) -> Option<u16> {
        self.contrast
    }

    /// The system's settings for drawing `slot` at `quarters`, cached.
    pub(super) fn rendering(&mut self, slot: u8, quarters: u32) -> Rendering {
        if !cfg!(target_os = "linux") {
            return Rendering::desktop(self.desktop);
        }
        let key = (slot, quarters);
        if let Some((last, rendering)) = self.last_rendering
            && last == key
        {
            return rendering;
        }
        if self.renderings.len() >= RENDERING_ENTRIES {
            self.renderings.clear();
        }
        let (fonts, desktop) = (&self.fonts, self.desktop);
        let rendering = *self.renderings.entry(key).or_insert_with(|| {
            let face = fonts.face(slot);
            face.and_then(|face| fontconfig::rendering(face.font(), quarters as f32 / 4.0, desktop))
                .unwrap_or(Rendering::desktop(desktop))
        });
        self.last_rendering = Some((key, rendering));
        rendering
    }

    /// Whether the font in `slot` asks for grid fitting at `ppem`, cached.
    pub(super) fn grid_fits(&mut self, slot: u8, ppem: u32) -> bool {
        let key = (slot, ppem);
        if let Some((last, fits)) = self.last_grid_fit
            && last == key
        {
            return fits;
        }
        if self.grid_fits.len() >= RENDERING_ENTRIES {
            self.grid_fits.clear();
        }
        let fonts = &self.fonts;
        let fits = *self.grid_fits.entry(key).or_insert_with(|| {
            let face = fonts.face(slot);
            grid_fits_at(face.and_then(|face| face.font().tables().gasp_data()), ppem)
        });
        self.last_grid_fit = Some((key, fits));
        fits
    }

    /// Returns the cached glyph, rasterizing if needed; `None` if it has no visible pixels.
    ///
    /// `size_px` is in physical pixels and `optical_size` in logical pixels. Monochrome coverage
    /// is mapped through `gamma`, which must match `key.dark`.
    pub(crate) fn get(
        &mut self,
        key: GlyphKey,
        size_px: f32,
        optical_size: f32,
        gamma: &[u8; 256],
    ) -> Option<&Glyph> {
        let optical = self.optical(key.slot, optical_size);
        let (fonts, scalers) = (&self.fonts, &mut self.scalers);
        let face = fonts.face(key.slot)?;
        // Empty glyphs still occupy an entry.
        let cost = |g: &Glyph| g.data.len() + std::mem::size_of::<((GlyphKey, i16), Glyph)>();
        // Failures are cached as empty to avoid retrying every frame.
        let make = || {
            let mut glyph = rasterize(face, scalers, key, size_px, optical).unwrap_or(Glyph {
                width: 0,
                height: 0,
                left: 0,
                top: 0,
                format: GlyphFormat::Coverage,
                data: Arc::default(),
            });
            // Mapping here avoids a per-pixel lookup when drawing.
            if glyph.format != GlyphFormat::Color
                && let Some(data) = Arc::get_mut(&mut glyph.data)
            {
                for coverage in data {
                    *coverage = gamma[usize::from(*coverage)];
                }
            }
            glyph
        };
        let glyph = self.glyphs.get_or_insert_with((key, optical), cost, make);
        (glyph.width > 0 && glyph.height > 0).then_some(&*glyph)
    }
}

/// Scalers of glyph outlines, the most recently used last. A hinted one runs the font's programs
/// when made, so a few are kept.
#[derive(Default)]
pub(super) struct Scalers(Vec<(ScalerKey, ScalerFont)>);

/// Slot, optical-size coordinate, pixels per em and whether hinted.
type ScalerKey = (u8, i16, u32, bool);

/// Maximum scalers kept: covers UI, monospace and CJK fallbacks across weights and sizes.
const SCALERS: usize = 24;

impl Scalers {
    /// The scaler of `font`, in `slot` at `optical`, at `ppem` pixels per em.
    fn get(
        &mut self,
        font: &Font,
        (slot, optical): (u8, i16),
        ppem: f32,
        hinted: bool,
    ) -> &ScalerFont {
        let key = (slot, optical, ppem.to_bits(), hinted);
        match self.0.iter().position(|(known, _)| *known == key) {
            Some(at) => {
                let entry = self.0.remove(at);
                self.0.push(entry);
            }
            None => {
                // Hinting moves only vertical positions, keeping advances and layout.
                let options = HintOptions::auto_fallback()
                    .with_target(RasterTarget::Lcd)
                    .with_preserve_linear_metrics(true);
                let scaler = match hinted {
                    true => ScalerFont::hinted(font.clone(), ppem, options),
                    false => ScalerFont::unhinted(font.clone(), Some(ppem)),
                };
                if self.0.len() >= SCALERS {
                    self.0.remove(0);
                }
                self.0.push((key, scaler));
            }
        }
        &self.0.last().expect("just added").1
    }
}

/// The outline of `glyph` in pixels, y up; `None` if it cannot be drawn.
pub(super) fn outline(scaler: &ScalerFont, glyph: u16) -> Option<GlyphPath> {
    let mut path = GlyphPath::default();
    let outline = scaler.outline(GlyphId::new(glyph.into()))?;
    outline.draw(DrawMemory::Scratch, &mut path).ok()?;
    Some(path)
}

/// Rasterizes the glyph of `key`; `None` without a usable outline or bitmap. System outlines are
/// never hinted or subpixel, and color glyphs are never subpixel, monochrome or narrowed.
pub(super) fn rasterize(
    face: &Face,
    scalers: &mut Scalers,
    key: GlyphKey,
    size_px: f32,
    optical: i16,
) -> Option<Glyph> {
    let mut glyph = rasterize_mask(face, scalers, key, size_px, optical)?;
    if key.raster == Raster::Monochrome
        && glyph.format == GlyphFormat::Coverage
        && let Some(data) = Arc::get_mut(&mut glyph.data)
    {
        threshold(data);
    }
    Some(glyph)
}

pub(super) fn rasterize_mask(
    face: &Face,
    scalers: &mut Scalers,
    key: GlyphKey,
    size_px: f32,
    optical: i16,
) -> Option<Glyph> {
    let dx = key.subpixel as f32 / 4.0;
    // Total widening in physical pixels: weight the font lacks plus synthesized bold.
    let widen = size_px * (face.embolden + widening(key.widen));
    let slant = match key.oblique {
        true => OBLIQUE_DEGREES.to_radians().tan(),
        false => 0.0,
    };
    let squeeze = match key.fit {
        0 => 1.0 - f32::from(key.squeeze) / 16.0,
        fit => match face.advance(optical, key.glyph, size_px) {
            advance if advance > 0.0 => f32::from(fit) / advance,
            _ => 1.0,
        },
    };
    if let Some(system) = &face.system {
        let mask = system.fill(key.glyph, size_px, dx, (slant, squeeze), widen)?;
        return Some(Glyph {
            width: mask.width as u16,
            height: mask.height as u16,
            left: mask.left as i16,
            top: mask.top as i16,
            format: GlyphFormat::Coverage,
            data: mask.data.into(),
        });
    }
    let font = face.at(optical);
    if let Some(glyph) = crate::text::color::glyph(&font, key.glyph, size_px, dx, slant) {
        return Some(glyph);
    }
    let scaler = scalers.get(&font, (key.slot, optical), size_px, key.hinted);
    let mut path = outline(scaler, key.glyph)?;
    // Narrowed, then slanted, so the lean stays; both before widening, so strokes keep their width.
    if slant != 0.0 || squeeze != 1.0 {
        for point in &mut path.points {
            point.x = point.x * squeeze + point.y * slant;
        }
    }
    if let Raster::Subpixel(order, filter) = key.raster {
        return rasterize_subpixel(&path, (widen, dx), order, filter);
    }
    let offset = Vector::new(dx, 0.0);
    let (mut data, mut placement) = mask(&path, Style::Fill(Fill::NonZero), None, offset);
    if widen > 0.0 {
        (data, placement) = embolden(&path, (data, placement), widen, None, offset);
    }
    Some(coverage(data, placement, GlyphFormat::Coverage))
}

/// Renders `path` with `style` into 8-bit coverage, transformed and moved by `offset`.
pub(crate) fn mask(
    path: &GlyphPath,
    style: Style<'_>,
    transform: Option<Transform>,
    offset: Vector,
) -> (Vec<u8>, Placement) {
    Mask::new(path.data())
        .format(Format::Alpha)
        .origin(Origin::BottomLeft)
        .style(style)
        .transform(transform)
        .offset(offset)
        .render_offset(offset)
        // Sizing first places the top edge from the bounds.
        .inspect(|_, _, _| {})
        .render()
}

/// Widens the fill of `path` by merging it with a stroke `widen` wide.
///
/// Outline offsetting is avoided: it misjudges direction in composite glyphs and thins them.
pub(super) fn embolden(
    path: &GlyphPath,
    (fill, at): (Vec<u8>, Placement),
    widen: f32,
    transform: Option<Transform>,
    offset: Vector,
) -> (Vec<u8>, Placement) {
    let mut stroke = Stroke::new(widen);
    stroke.join(Join::Miter);
    let (mut stroked, placement) = mask(path, Style::Stroke(stroke), transform, offset);
    merge_coverage(&mut stroked, placement, &fill, at);
    (stroked, placement)
}

pub(super) fn coverage(data: Vec<u8>, p: Placement, format: GlyphFormat) -> Glyph {
    Glyph {
        width: p.width as u16,
        height: p.height as u16,
        left: p.left as i16,
        top: p.top as i16,
        format,
        data: data.into(),
    }
}

/// Rasterizes at three times the resolution across the stripes of `order`, widened by `widen`
/// and moved right by `dx` physical pixels, then filters the result into the coverage of each
/// stripe.
///
/// zeno strokes before transforming, so widening stays even when the mask is stretched.
pub(super) fn rasterize_subpixel(
    path: &GlyphPath,
    (widen, dx): (f32, f32),
    order: SubpixelOrder,
    filter: LcdFilter,
) -> Option<Glyph> {
    let (sx, sy) = if order.vertical() {
        (1.0, 3.0)
    } else {
        (3.0, 1.0)
    };
    let transform = Some(Transform::scale(sx, sy));
    let offset = Vector::new(dx * sx, 0.0);
    let mut fill = mask(path, Style::Fill(Fill::NonZero), transform, offset);
    if widen > 0.0 {
        fill = embolden(path, fill, widen, transform, offset);
    }
    let (data, p) = subpixel_mask(&fill.0, fill.1, order, filter)?;
    Some(coverage(data, p, GlyphFormat::Subpixel))
}

/// Merges coverage `src` into `dst` by maximum, clipping to `dst`.
pub(super) fn merge_coverage(dst: &mut [u8], at: Placement, src: &[u8], from: Placement) {
    let width = at.width as usize;
    for (row, line) in src.chunks_exact((from.width as usize).max(1)).enumerate() {
        let y = i64::from(at.top) - i64::from(from.top) + row as i64;
        if y < 0 || y >= i64::from(at.height) {
            continue;
        }
        for (column, &coverage) in line.iter().enumerate() {
            let x = i64::from(from.left) - i64::from(at.left) + column as i64;
            if x < 0 || x >= i64::from(at.width) {
                continue;
            }
            let pixel = &mut dst[y as usize * width + x as usize];
            *pixel = (*pixel).max(coverage);
        }
    }
}
