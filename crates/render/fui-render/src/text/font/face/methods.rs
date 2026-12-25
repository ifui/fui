//! 字体实例 `Face` 的打开、光学尺寸与字宽度量方法。

use super::*;

impl Face {
    /// The font at [`Self::coords`].
    pub(crate) fn font(&self) -> &Font {
        &self.font
    }

    /// The glyph of `c`; 0 when the font lacks it.
    pub(crate) fn glyph(&self, c: char) -> u16 {
        glyph(&self.font, c)
    }

    /// The size of the em square in font units.
    pub(crate) fn units_per_em(&self) -> f32 {
        f32::from(self.font.units_per_em())
    }

    /// The advance of `glyph` at `size` pixels, with the optical size `optical`.
    pub(crate) fn advance(&self, optical: i16, glyph: u16, size: f32) -> f32 {
        self.at(optical).glyph_metrics().h_advance(glyph.into()) * size / self.units_per_em()
    }

    /// Whether the face has an optical-size axis for [`Self::optical_size`] to set.
    pub(crate) fn has_optical_size(&self) -> bool {
        self.optical_axis.is_some()
    }

    /// Returns the normalized optical-size coordinate for a logical font size.
    pub(crate) fn optical_size(&self, size: f32) -> i16 {
        let Some(index) = self.optical_axis else {
            return 0;
        };
        let (_, size) = crate::text::quantize(size);
        let at = coords(self.font.instance_builder().variations([("opsz", size)]));
        at.get(index).copied().unwrap_or(0)
    }

    /// The font at the optical-size coordinate `optical`, with the selected weight and other
    /// axes.
    pub(crate) fn at(&self, optical: i16) -> Font {
        let Some(index) = self.optical_axis.filter(|&at| self.coords[at] != optical) else {
            return self.font.clone();
        };
        let mut made = self.opticals.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, font)) = made.iter().find(|(at, _)| *at == optical) {
            return font.clone();
        }
        let mut coords = self.coords.clone();
        coords[index] = optical;
        let font = instance(&self.font, &coords);
        if made.len() >= OPTICAL_FONTS {
            made.remove(0);
        }
        made.push((optical, font.clone()));
        font
    }

    /// Opens the font that `file` names (by PostScript name or index in a collection), with the
    /// weight of [`Self::coords`].
    ///
    /// Returns `None` if it cannot be opened, mapped or parsed, or has no drawable glyphs.
    pub(crate) fn open(file: &FontFile) -> Option<Face> {
        Self::open_at(file, 0)
    }

    /// Like [`Self::open`], `shift` weight units heavier (lighter when negative).
    ///
    /// Strokes are only widened, so lightening stops where the font does.
    pub(crate) fn open_at(file: &FontFile, shift: i16) -> Option<Face> {
        let data = load(&file.path)?;
        let selected = select(&data, file.postscript.as_deref(), file.index)?;
        let font = selected.font;
        let wanted = f32::from(shift);
        // Without a weight axis: a sibling of the family nearer the weight.
        if wanted != 0.0
            && !selected.system
            && weight_range(&font).is_none()
            && let Some((sibling, reached)) = weight::sibling(file, &font, wanted)
            && let Some(mut face) = Self::open_at(&sibling, 0)
        {
            face.embolden = embolden(wanted, reached);
            face.gained = reached;
            return Some(face);
        }
        let name = file.postscript.clone().or_else(|| postscript_name(&font));
        // System outlines cannot follow the axis: a named instance of the family nearer the weight.
        if wanted != 0.0
            && selected.system
            && let Some(name) = &name
        {
            let own = selected.instance.as_ref().map_or(REGULAR, |i| i.weight(&font));
            if let Some(found) = weight::system_instance(&data, name, own, wanted) {
                let system = SystemOutlines::new(&file.path, &found.postscript, &found.font)?;
                return Some(Face {
                    font: instance(&found.font, &found.coords),
                    coords: found.coords,
                    optical_axis: None,
                    opticals: Mutex::default(),
                    system: Some(system),
                    embolden: embolden(wanted, found.gained),
                    gained: found.gained,
                });
            }
        }
        // System outlines come from the requested (or default) system instance, whose advances
        // must match: the weight is neither pinned nor shifted.
        let axis = weight_range(&font).filter(|_| !selected.system);
        let (mut coords, reached) = match (selected.instance, axis) {
            (Some(instance), Some(axis)) if wanted != 0.0 => {
                let (coords, weight) = instance.shifted(&font, wanted, axis);
                (coords, weight - instance.weight(&font))
            }
            (Some(instance), _) => (instance.coords, 0.0),
            (None, Some((min, max))) => {
                let weight = (REGULAR + wanted).clamp(min, max);
                let at = coords(font.instance_builder().variations([("wght", weight)]));
                // The nearest value is the base if the axis excludes 400.
                (at, weight - REGULAR.clamp(min, max))
            }
            (None, _) => (Vec::new(), 0.0),
        };
        let system = match selected.system {
            true => Some(SystemOutlines::new(&file.path, &name?, &font)?),
            false => None,
        };
        let optical_axis = if system.is_none() {
            let axes = font.axes();
            axes.get_by_tag(OPSZ).map(|axis| {
                coords.resize(axes.len() as usize, 0);
                axis.index() as usize
            })
        } else {
            None
        };
        Some(Face {
            font: instance(&font, &coords),
            coords,
            optical_axis,
            opticals: Mutex::default(),
            system,
            embolden: embolden(wanted, reached),
            gained: reached,
        })
    }
}
