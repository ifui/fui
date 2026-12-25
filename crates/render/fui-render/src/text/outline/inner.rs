//! 轮廓字体的内部缓存、查找与栅格化缓存实现。

use super::*;

impl Inner {
    /// Returns the first result `take` gives for a face of `font`: its fonts in order, generic
    /// families as their platform fonts, the fallbacks, then the system's font for `c`.
    pub(super) fn first<R>(
        &mut self,
        font: OutlineFont<'_>,
        c: Option<char>,
        mut take: impl FnMut(&mut Inner, usize) -> Option<R>,
    ) -> Option<R> {
        // Rounded: weights come from untrusted files, and each opens a face.
        let weight = (font.weight.0.clamp(100, 900) + 50) / 100 * 100;
        let mut try_one = |inner: &mut Inner, wanted: Wanted<'_>| {
            let index = inner.face(wanted, font.fonts, weight, font.italic)?;
            take(inner, index)
        };
        for spec in font.fonts {
            let found = match spec {
                FontSpec::Name(name) => try_one(self, Wanted::Name(name.trim())),
                FontSpec::Path(path) => try_one(self, Wanted::Path(path)),
                FontSpec::Bytes(bytes) => try_one(self, Wanted::Bytes(bytes)),
                FontSpec::Generic(family) => {
                    family.names().iter().find_map(|name| try_one(self, Wanted::Name(name)))
                }
            };
            if found.is_some() {
                return found;
            }
        }
        let fallbacks = self.fallbacks.get_or_insert_with(fallback_files).len();
        let found = (0..fallbacks).find_map(|index| try_one(self, Wanted::Fallback(index)));
        if found.is_some() {
            return found;
        }
        let file = self.system_font(c?)?;
        try_one(self, Wanted::File(&file))
    }

    /// Returns the font the system picks for `c` (see [`font_for_char`]), asking once per
    /// character.
    pub(super) fn system_font(&mut self, c: char) -> Option<FontFile> {
        if c.is_control() {
            return None;
        }
        if let Some(known) = self.system.get(&c) {
            return known.clone();
        }
        if self.system.len() >= MAX_SYSTEM_CHARS {
            self.system.clear();
        }
        let file = font_for_char(c);
        self.system.insert(c, file.clone());
        file
    }

    /// Returns the index into `faces` of `wanted` at `weight`, opening it on first use.
    ///
    /// `listed` are the fonts of the request.
    pub(super) fn face(
        &mut self,
        wanted: Wanted<'_>,
        listed: &[FontSpec],
        weight: u16,
        italic: bool,
    ) -> Option<usize> {
        let known = (self.lookup.iter())
            .find(|(source, w, i, _)| (*w, *i) == (weight, italic) && source.is(wanted));
        if let Some(&(_, _, _, found)) = known {
            return found;
        }
        if self.lookup.len() >= MAX_LOOKUPS {
            // Outline keys hold indices into `faces`, so they go too.
            self.lookup.clear();
            self.faces.clear();
            self.glyphs.clear();
            self.bytes = 0;
        }
        // Fonts given as bytes find their other weights among those given so.
        for spec in listed {
            if let FontSpec::Bytes(bytes) = spec {
                built_in(bytes);
            }
        }
        let found = self.open(wanted, weight, italic).map(|face| {
            self.faces.push(face);
            self.faces.len() - 1
        });
        self.lookup.push((wanted.remembered(), weight, italic, found));
        found
    }

    /// Opens the face of `wanted` nearest `weight`, italic if asked; `None` if not found.
    pub(super) fn open(
        &self,
        wanted: Wanted<'_>,
        weight: u16,
        italic: bool,
    ) -> Option<OutlineFace> {
        let file = match wanted {
            // The system picks the family's bold and italic faces.
            Wanted::Name(name) => {
                if let Some(found) = resolve_face(name, weight >= 600, italic) {
                    let base = if found.bold { 700 } else { 400 };
                    let face = Face::open_at(&found.file, weight as i16 - base)?;
                    return Some(OutlineFace {
                        face,
                        fake_italic: italic && !found.italic,
                    });
                }
                resolve_name(name)?
            }
            Wanted::Path(path) => path.is_file().then(|| FontFile::first(path))?,
            Wanted::Bytes(bytes) => built_in(bytes),
            Wanted::Fallback(index) => self.fallbacks.as_ref()?.get(index)?.clone(),
            Wanted::File(file) => file.clone(),
        };
        let shift = weight as i16 - 400;
        let face = Face::open_at(&file, shift)?;
        if !italic || actual_style(&file).is_some_and(|(_, italic)| italic) {
            return Some(OutlineFace {
                face,
                fake_italic: false,
            });
        }
        let own = (italic_candidates(&file, &face).iter())
            .find_map(|candidate| Face::open_at(candidate, shift));
        Some(match own {
            Some(face) => OutlineFace {
                face,
                fake_italic: false,
            },
            None => OutlineFace {
                face,
                fake_italic: true,
            },
        })
    }

    /// Returns the outline of glyph `id` of face `index` in em, y down, cached; `None` if it
    /// cannot be read.
    pub(super) fn outline(&mut self, index: usize, id: u16) -> Option<OutlineGlyph> {
        let key = (index, id);
        if let Some(cached) = self.glyphs.get(&key) {
            return cached.clone();
        }
        let OutlineFace { face, fake_italic } = &self.faces[index];
        let font = face.font();
        let upem = face.units_per_em();
        let advance = font.glyph_metrics().h_advance(id.into()) / upem;
        // From font units, y up, to em, y down, slanted for a synthesized italic.
        let skew = if *fake_italic { 0.25 } else { 0.0 };
        let map = |p: Point| Point::new((p.x + p.y * skew) / upem, -p.y / upem);
        let transform = |c: Command| match c {
            Command::MoveTo(p) => Command::MoveTo(map(p)),
            Command::LineTo(p) => Command::LineTo(map(p)),
            Command::QuadTo(a, p) => Command::QuadTo(map(a), map(p)),
            Command::CurveTo(a, b, p) => Command::CurveTo(map(a), map(b), map(p)),
            Command::Close => Command::Close,
        };
        // Outlines in font units, y up.
        let mut path = GlyphPath::default();
        let drawn = match &face.system {
            Some(system) => {
                system.outline(id, upem, &mut path);
                Some(())
            }
            None => {
                let scaler = ScalerFont::force_unhinted(font.clone(), None);
                let outline = scaler.outline(id.into());
                outline
                    .and_then(|outline| outline.draw(DrawMemory::Scratch, &mut path).ok())
                    .map(|_| ())
            }
        };
        let outline: Option<Arc<[Command]>> =
            drawn.map(|()| path.data().commands().map(transform).collect());
        let glyph = outline.map(|outline| OutlineGlyph { outline, advance });
        let size = std::mem::size_of::<Option<OutlineGlyph>>()
            + glyph.as_ref().map_or(0, |g| g.outline.len() * std::mem::size_of::<Command>());
        if self.bytes + size > GLYPH_CACHE_BYTES {
            self.glyphs = HashMap::new();
            self.bytes = 0;
        }
        self.bytes += size;
        self.glyphs.insert(key, glyph.clone());
        glyph
    }
}
