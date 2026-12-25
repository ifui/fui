//! 字符解析、系统回退与槽位延迟加载。

use super::setup::first_color_emoji;
use super::*;

impl Fonts {
    /// Returns the (slot, glyph ID) that shows `c`, mapping fonts as needed.
    ///
    /// `italic` asks for the font's own italic, which monospaced kinds have when its advances
    /// match; characters it lacks, and all others, come upright and are slanted by the caller.
    ///
    /// Order: the family's chain (see [`Family::chain`]), then system fonts. Every font is at
    /// the family's weight, so a missing character never shows at another weight. Characters
    /// with default emoji presentation try the color fonts first, the configured one before the
    /// platform's. Returns (primary slot, 0), the `.notdef` glyph, if none has it.
    pub(crate) fn resolve(&mut self, kind: FontKind, italic: bool, c: char) -> (u8, u16) {
        let family = self.family(kind);
        let italic = italic && self.load_italic(family);
        let variant = Self::variant(family, italic);

        if (c as u32) < 128
            && let Some(hit) = self.ascii[variant][c as usize]
        {
            return hit;
        }

        if let Some(&hit) = self.resolved.get(&(variant as u8, c)) {
            return hit;
        }

        let entry = &self.families[family];
        let mut result = (entry.primary, 0);
        let own = entry.italic.filter(|_| italic);
        // Earlier fonts often carry a monochrome glyph for the same emoji.
        let emoji = [self.configured_emoji, Some(self.emoji)];
        let emoji = emoji.into_iter().flatten().filter(|_| crate::text::emoji::presentation(c));
        let chain = entry.chain.iter().copied();
        let order: Vec<u8> = emoji.chain(own).chain(chain).collect();
        if self.resolved.len() >= RESOLVED_ENTRIES {
            self.resolved = FastMap::default();
        }

        for slot in order {
            self.ensure_loaded(slot);

            if let Some(face) = self.face(slot) {
                let glyph = face.glyph(c);

                if glyph != 0 {
                    result = (slot, glyph);
                    break;
                }
            }
        }

        if result.1 == 0
            && let Some(found) = self.system_fallback(family, c)
        {
            result = found;
        }

        self.resolved.insert((variant as u8, c), result);
        result
    }

    /// Asks the system for a font showing `c` (see [`font_for_char`]), at the weight of
    /// `family`. Each font takes one slot.
    pub(super) fn system_fallback(&mut self, family: usize, c: char) -> Option<(u8, u16)> {
        if c.is_control() {
            return None;
        }
        let block = c as u32 >> 8;
        if self.block_misses.get(&block).copied().unwrap_or(0) >= BLOCK_MISSES {
            return None;
        }
        let found = self.system_font_for(self.families[family].shift, c);
        if found.is_none() {
            *self.block_misses.entry(block).or_insert(0) += 1;
        }
        found
    }

    pub(super) fn system_font_for(&mut self, shift: i16, c: char) -> Option<(u8, u16)> {
        // A face already open may show it: the system is asked only when none does.
        if let Some(open) =
            self.system.iter().filter(|(_, at, _)| *at == shift).find_map(|(_, _, slot)| {
                let glyph = self.face(*slot)?.glyph(c);
                (glyph != 0).then_some((*slot, glyph))
            })
        {
            return Some(open);
        }
        #[cfg(test)]
        SYSTEM_LOOKUPS.with(|asked| asked.set(asked.get() + 1));
        let file = font_for_char(c)?;
        if self.unopenable.contains(&file) {
            return None;
        }
        let glyph_in = |face: &Face| Some(face.glyph(c)).filter(|&glyph| glyph != 0);
        let known = self.system.iter().find(|(known, at, _)| *known == file && *at == shift);
        if let Some(&(_, _, slot)) = known {
            return self.face(slot).and_then(glyph_in).map(|glyph| (slot, glyph));
        }
        if self.system.len() >= SYSTEM_FALLBACKS || self.slots.len() >= usize::from(u8::MAX) {
            return None;
        }
        let Some(face) = Face::open_at(&file, shift) else {
            if self.unopenable.len() >= UNOPENABLE_FILES {
                self.unopenable.clear();
            }
            self.unopenable.push(file);
            return None;
        };
        let glyph = glyph_in(&face)?;
        self.slots.push(Slot::opened(face, file.clone(), shift));
        let slot = self.slots.len() as u8 - 1;
        self.system.push((file, shift, slot));
        Some((slot, glyph))
    }

    /// Maps a `Pending` slot, making it `Ready` or `Missing`.
    pub(super) fn ensure_loaded(&mut self, slot: u8) {
        let Some(entry) = self.slots.get_mut(slot as usize) else {
            return;
        };

        let (opened, shift) = match entry {
            Slot::Pending(choices, shift) => (choices.open(*shift), *shift),
            Slot::Colored(files, shift) => (first_color_emoji(files, *shift), *shift),
            Slot::Ready(_) | Slot::Missing => return,
        };
        *entry = match opened {
            Some((face, file)) => Slot::opened(face, file, shift),
            None => Slot::Missing,
        };
    }
}
