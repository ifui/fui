//! 表情序列、字形解析、OpenType 特性替换与光学尺寸。

use super::*;

impl GlyphCache {
    /// Returns the sequence `unit` shaped by its emoji font (see [`Fonts::emoji_face`]), cached.
    ///
    /// `None`, to draw per character, if it has text presentation (see
    /// [`sequence::presents_as_emoji`]), there is no emoji font or it lacks the first character.
    /// Without a composed glyph the result has several glyphs side by side.
    pub(crate) fn shaped(&mut self, size: f32, unit: &str) -> Option<Rc<Shaped>> {
        let emoji = self.fonts.emoji_face(unit).map(|(slot, _)| slot);
        let optical = emoji.map_or(0, |slot| self.optical(slot, size));
        if let Some((_, found)) = self.sequences[0].get(unit).filter(|(at, _)| *at == optical) {
            return found.clone();
        }
        if self.sequences[0].len() >= SEQUENCE_ENTRIES {
            self.sequences.swap(0, 1);
            self.sequences[0].clear();
        }
        let shaped = match self.sequences[1].remove(unit) {
            Some((at, kept)) if at == optical => kept,
            _ => sequence::presents_as_emoji(unit)
                .then(|| self.shape(unit, optical))
                .flatten()
                .map(Rc::new),
        };
        self.sequences[0].insert(unit.into(), (optical, shaped.clone()));
        shaped
    }

    pub(super) fn shape(&mut self, unit: &str, optical: i16) -> Option<Shaped> {
        let (slot, face) = self.fonts.emoji_face(unit)?;
        if face.glyph(unit.chars().next()?) == 0 {
            return None;
        }
        let font = face.at(optical);
        let settings = Settings {
            slot,
            optical,
            script: Script::COMMON,
            rtl: false,
            ligatures: true,
            tabular: false,
            kerning: true,
            features: 0,
        };
        // In units of the font size.
        let scale = 1.0 / face.units_per_em();
        let shaper = &mut self.shaper;
        let mut shape = |text: &str| {
            let mut glyphs = Vec::new();
            shaper.shape(&font, settings, &[], text, scale, |_, shaped| {
                glyphs.extend_from_slice(shaped)
            });
            // Some fonts leave empty zero-width glyphs for selectors and joiners.
            glyphs.retain(|&(id, .., advance)| id != 0 || advance > 0.0);
            glyphs
        };
        // Keycap rules vary: some fonts reject the variation selector, others require it. Try
        // without, then with, and keep the result with fewer glyphs.
        let mut glyphs = if unit.contains(sequence::KEYCAP) && unit.contains(sequence::VS16) {
            let bare = shape(&unit.replace(sequence::VS16, ""));
            let full = if bare.len() > 1 {
                shape(unit)
            } else {
                Vec::new()
            };
            if full.is_empty() || bare.len() <= full.len() {
                bare
            } else {
                full
            }
        } else {
            shape(unit)
        };
        glyphs.shrink_to_fit();
        (!glyphs.is_empty()).then_some(Shaped { slot, glyphs })
    }

    /// Resolves a glyph using its neighbours for ambiguous-width punctuation, except in
    /// monospaced text, which keeps its own.
    #[inline]
    pub(crate) fn lookup_run(
        &mut self,
        (kind, style, size): (FontKind, FontStyle, f32),
        context: &mut PunctuationContext<'_>,
        at: usize,
        c: char,
    ) -> Resolved {
        if contextual(c)
            && !self.fonts.monospaced(kind)
            && let Some(found) = context.glyph(&mut self.fonts, (kind, style), at, c)
        {
            let found = self.feature_glyph_of(kind, size, c, found);
            return self.glyph_advance(size, c, found);
        }
        self.lookup_styled(kind, style, size, c)
    }

    /// Returns the slot, glyph and advance of `c` at `size` logical pixels, cached.
    ///
    /// Other weights use the font's own (see [`Fonts::resolve_weighted`]); when the font cannot
    /// get heavier, strokes are widened and so is the advance.
    pub(crate) fn lookup_styled(
        &mut self,
        kind: FontKind,
        style: FontStyle,
        size: f32,
        c: char,
    ) -> Resolved {
        let found = if style.step != 0 {
            self.fonts.resolve_weighted(kind, style.step, style.italic, c)
        } else {
            let (slot, glyph) = self.fonts.resolve(kind, style.italic, c);
            (slot, glyph, 0)
        };
        let found = self.feature_glyph_of(kind, size, c, found);
        self.glyph_advance(size, c, found)
    }

    /// Resolves `found` through the OpenType features of `kind`, if they substitute a glyph for
    /// `c` alone.
    pub(super) fn feature_glyph_of(
        &mut self,
        kind: FontKind,
        size: f32,
        c: char,
        (slot, glyph, widen): (u8, u16, u8),
    ) -> (u8, u16, u8) {
        let features = self.fonts.feature_id(kind);
        if features == 0 {
            return (slot, glyph, widen);
        }
        let optical = self.optical(slot, size);
        let key = (slot, optical, features, c);
        let shaped = match self.feature_glyphs.get(&key) {
            Some(&shaped) => shaped,
            None => {
                let shaped = self.shape_single(slot, optical, features, c).unwrap_or(0);
                self.feature_glyphs.insert(key, shaped);
                shaped
            }
        };
        let glyph = if shaped == 0 { glyph } else { shaped };
        (slot, glyph, widen)
    }

    /// Returns the glyph `c` is shaped to when its kind's features replace it with a single glyph,
    /// `None` when they do not.
    pub(super) fn shape_single(
        &mut self,
        slot: u8,
        optical: i16,
        features: u16,
        c: char,
    ) -> Option<u16> {
        let fonts = &self.fonts;
        let font = fonts.face(slot)?.at(optical);
        let settings = Settings {
            slot,
            optical,
            script: crate::text::unicode::script(c),
            rtl: false,
            ligatures: false,
            tabular: false,
            kerning: false,
            features,
        };
        let extra = fonts.feature_list(features);
        let mut text = [0u8; 4];
        let text = c.encode_utf8(&mut text);
        let (mut glyph, mut count) = (0u16, 0usize);
        self.shaper.shape(&font, settings, extra, text, 1.0, |_, shaped| {
            count += shaped.len();
            if let Some(&(id, ..)) = shaped.first() {
                glyph = id;
            }
        });
        (count == 1 && glyph != 0).then_some(glyph)
    }

    pub(super) fn glyph_advance(
        &mut self,
        size: f32,
        c: char,
        (slot, glyph, widen): (u8, u16, u8),
    ) -> Resolved {
        let (quarters, size) = crate::text::quantize(size);
        let key = (slot, glyph, quarters);

        if self.advances.len() >= ADVANCE_CACHE_ENTRIES && !self.advances.contains_key(&key) {
            self.advances = FastMap::default();
        }
        let font_advance = match self.advances.get(&key) {
            Some(&known) => known,
            None => {
                let optical = self.optical(slot, size);
                let advance =
                    self.fonts.face(slot).map_or(0.0, |face| face.advance(optical, glyph, size));
                self.advances.insert(key, advance);
                advance
            }
        };
        Resolved {
            slot,
            glyph,
            advance: if c.is_whitespace() {
                font_advance
            } else {
                font_advance + size * widening(widen)
            },
            font_advance,
            widen,
        }
    }

    /// The optical-size coordinate of the face in `slot` at `size` logical pixels, cached; 0
    /// without that axis.
    pub(crate) fn optical(&mut self, slot: u8, size: f32) -> i16 {
        let Some(face) = self.fonts.face(slot).filter(|face| face.has_optical_size()) else {
            return 0;
        };
        let key = (slot, crate::text::quantize(size).0);
        if self.opticals.len() >= OPTICAL_ENTRIES && !self.opticals.contains_key(&key) {
            self.opticals.clear();
        }
        *self.opticals.entry(key).or_insert_with(|| face.optical_size(size))
    }
}
