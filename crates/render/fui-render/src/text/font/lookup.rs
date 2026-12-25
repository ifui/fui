//! 字体族、字形查询及字符快速路径。

use super::*;

impl Fonts {
    /// Returns the family of `kind`: the interface one for a stack that is not in the set.
    pub(super) fn family(&self, kind: FontKind) -> usize {
        match kind {
            FontKind::Mono => MONO_FAMILY,
            FontKind::Ui => UI_FAMILY,
            FontKind::Math => MATH_FAMILY,
            FontKind::Custom(index) => {
                let family = FIRST_STACK + usize::from(index);
                if family < self.families.len() {
                    family
                } else {
                    UI_FAMILY
                }
            }
        }
    }

    /// Returns the index of the caches of `family`, upright or italic.
    pub(super) fn variant(family: usize, italic: bool) -> usize {
        family * 2 + usize::from(italic)
    }

    /// Returns whether text of `kind` is laid out in cells.
    pub(crate) fn monospaced(&self, kind: FontKind) -> bool {
        self.families[self.family(kind)].monospaced
    }

    /// Returns the OpenType feature list id of `kind`, for shaping settings and cache keys.
    pub(crate) fn feature_id(&self, kind: FontKind) -> u16 {
        self.families[self.family(kind)].features
    }

    /// Returns the OpenType features with `id`.
    pub(crate) fn feature_list(&self, id: u16) -> &[FontFeature] {
        self.feature_sets.get(usize::from(id)).map_or(&[], Vec::as_slice)
    }

    /// Fills the ASCII fast path of a variant from its font, if mapped: the italic, else the
    /// primary.
    pub(super) fn fill_ascii(&mut self, family: usize, italic: bool) {
        let entry = &self.families[family];
        let slot = match italic {
            true => entry.italic.unwrap_or(entry.primary),
            false => entry.primary,
        };
        let Some(face) = self.face(slot) else {
            return;
        };
        let table = std::array::from_fn(|c| {
            let glyph = face.glyph(char::from(c as u8));
            (glyph != 0).then_some((slot, glyph))
        });
        self.ascii[Self::variant(family, italic)] = table;
    }

    /// Returns the primary slot of `kind`.
    pub(crate) fn primary(&self, kind: FontKind) -> u8 {
        self.families[self.family(kind)].primary
    }

    /// Returns the primary font of `kind`; the interface font when it has none.
    pub(crate) fn primary_face(&self, kind: FontKind) -> Option<&Face> {
        self.face(self.primary(kind)).or_else(|| self.face(UI))
    }

    /// Returns the face in `slot`, or `None` if absent or not yet mapped.
    pub(crate) fn face(&self, slot: u8) -> Option<&Face> {
        match self.slots.get(slot as usize) {
            Some(Slot::Ready(loaded)) => Some(&loaded.face),
            _ => None,
        }
    }

    /// Returns whether `slot` holds italic glyphs: a font's own italic or a weight derived from
    /// one. Italic text in other slots is slanted.
    pub(crate) fn is_italic_slot(&self, slot: u8) -> bool {
        self.italics.iter().any(|&(italic, _)| italic == slot)
            || matches!(
                self.slots.get(slot as usize),
                Some(Slot::Ready(Loaded { slanted: true, .. }))
            )
    }

    pub(crate) fn is_emoji_slot(&self, slot: u8) -> bool {
        slot == self.emoji || Some(slot) == self.configured_emoji
    }

    /// Returns the slot and face of the color emoji font that draws the sequence `unit`, mapping
    /// fonts as needed: the configured one when it has every character of `unit` that is drawn,
    /// else the platform's, which may lack them too; `None` if there is none.
    pub(crate) fn emoji_face(&mut self, unit: &str) -> Option<(u8, &Face)> {
        let configured = self.configured_emoji.filter(|&slot| {
            self.ensure_loaded(slot);
            let mut drawn = unit.chars().filter(|&c| !crate::text::emoji::ignorable(c));
            self.face(slot).is_some_and(|face| drawn.all(|c| face.glyph(c) != 0))
        });
        let slot = configured.unwrap_or(self.emoji);
        self.ensure_loaded(slot);
        Some((slot, self.face(slot)?))
    }
}
