//! 字体集合的加载与字体槽位分配。

use super::*;

impl Fonts {
    /// Loads the fonts of `set`.
    ///
    /// The first font of a list that opens is primary and the rest cover missing characters. An
    /// empty or unusable list falls back to platform defaults without an error. Without a
    /// monospaced font, monospaced text uses the interface font, and the other way round.
    ///
    /// # Errors
    ///
    /// Fails, listing the paths tried, when neither an interface nor a monospaced font is found.
    pub(crate) fn load(set: &FontSet) -> Result<Fonts, crate::Error> {
        let shift_of =
            |weight: FontWeight| weight.0.clamp(WEIGHT_MIN, WEIGHT_MAX) as i16 - REGULAR as i16;
        let shift = shift_of(set.weights.ui);
        let mono_shift = shift_of(set.weights.mono);
        let mut listed = [&set.mono, &set.ui].map(|specs| resolve_list(specs));
        let stacks = set.stacks.iter().take(FontSet::MAX_STACKS);
        let stacks: Vec<_> = stacks.map(|stack| (stack, resolve_list(&stack.fonts))).collect();
        // Every configured font: the interface's, the monospaced, then those of the stacks.
        let mut configured: Vec<FontFile> = Vec::new();
        let own = stacks.iter().flat_map(|(_, own)| own);
        for file in listed[1].iter().chain(&listed[0]).chain(own) {
            if !configured.contains(file) {
                configured.push(file.clone());
            }
        }
        let language = set.cjk_language.as_deref();
        let mut candidates = Candidates::for_platform(&listed[0], &listed[1], language);
        let mono = first_opened(&candidates.mono, mono_shift);
        let ui =
            first_opened(&candidates.ui, shift).or_else(|| first_opened(&candidates.mono, shift));
        let Some((ui, ui_file)) = ui else {
            let tried = candidates.ui.iter().chain(&candidates.mono);
            let tried = tried.map(|f| f.path.clone()).collect();
            return Err(crate::Error::NoFont { tried });
        };
        let mono_file = mono.as_ref().map(|(_, file)| file.clone());
        let mono_configured = mono_file.as_ref().is_some_and(|file| listed[0].contains(file));
        let ui_configured = listed[1].contains(&ui_file);
        // Without configured fonts, the rest of the system's chain acts as the list.
        if listed[0].is_empty() {
            listed[0] = std::mem::take(&mut candidates.mono_rest);
        }
        if listed[1].is_empty() {
            listed[1] = std::mem::take(&mut candidates.ui_rest);
        }
        // The primary first, then the list; fonts listed before it failed and are skipped again.
        let ordered = |first: Option<&FontFile>, rest: &[FontFile]| -> Vec<FontFile> {
            let mut files: Vec<FontFile> = first.into_iter().cloned().collect();
            files.extend(rest.iter().filter(|file| Some(*file) != first).cloned());
            files
        };
        let mono_files = ordered(mono_file.as_ref(), &listed[0]);
        let ui_files = ordered(Some(&ui_file), &listed[1]);

        let mut fonts = Fonts {
            slots: vec![Slot::opened(ui, ui_file.clone(), shift)],
            placed: vec![(ui_file, shift, UI)],
            families: Vec::new(),
            feature_sets: vec![Vec::new()],
            italics: Vec::new(),
            resolved: FastMap::default(),
            resolved_weighted: FastMap::default(),
            ascii: Vec::new(),
            ascii_bold: Vec::new(),
            fallbacks: candidates.fallbacks,
            fallback_sets: Vec::new(),
            emoji_choice: candidates.emoji,
            emoji: 0,
            configured_emoji: None,
            system: Vec::new(),
            unopenable: Vec::new(),
            block_misses: FastMap::default(),
        };
        if let Some((face, file)) = mono {
            fonts.place(face, file, mono_shift);
        }
        // The interface weight first: its set holds the emoji slot the others share.
        fonts.fallback_slots(shift);
        if !configured.is_empty() && fonts.slots.len() < usize::from(u8::MAX) {
            fonts.configured_emoji = Some(fonts.slots.len() as u8);
            fonts.slots.push(Slot::Colored(configured, shift));
        }

        // What a family continues with after its own fonts: those of the kind it is based on,
        // then the other kind's. Configured, those stay in their own kind and come last, for
        // characters nothing else has; a browser has no other fonts at all.
        let after = |monospaced: bool| -> (Vec<FontFile>, Vec<FontFile>) {
            let (based, other, other_configured) = match monospaced {
                true => (&mono_files, &ui_files, ui_configured),
                false => (&ui_files, &mono_files, mono_configured),
            };
            match other_configured {
                true => (based.clone(), other.clone()),
                false => (based.iter().chain(other).cloned().collect(), Vec::new()),
            }
        };
        fonts.add_family(&[], &after(true), mono_shift, true, &set.features.mono);
        fonts.add_family(&[], &after(false), shift, false, &set.features.ui);
        fonts.add_family(
            &candidates.math,
            &after(false),
            shift,
            false,
            &set.features.ui,
        );
        for (stack, own) in &stacks {
            let based = match stack.monospaced {
                true => mono_shift,
                false => shift,
            };
            let shift = stack.weight.map_or(based, shift_of);
            fonts.add_family(
                own,
                &after(stack.monospaced),
                shift,
                stack.monospaced,
                &stack.features,
            );
        }
        Ok(fonts)
    }

    /// Adds the family of `own` fonts continued by `after`, at weight `shift`: the fonts ahead
    /// of the platform fallbacks, and those behind them.
    pub(super) fn add_family(
        &mut self,
        own: &[FontFile],
        (after, last): &(Vec<FontFile>, Vec<FontFile>),
        shift: i16,
        monospaced: bool,
        features: &[FontFeature],
    ) {
        let features = match features.is_empty() {
            true => 0,
            false => {
                let known = self.feature_sets.iter().position(|list| list == features);
                match known {
                    Some(index) => index as u16,
                    None => {
                        self.feature_sets.push(features.to_vec());
                        (self.feature_sets.len() - 1) as u16
                    }
                }
            }
        };
        let files = own.iter().chain(after);
        // Mapped now (only a mapping): metrics need the primary and cannot load fonts.
        let primary = files.clone().find_map(|file| {
            let slot = self.slot_for(file, shift)?;
            self.ensure_loaded(slot);
            self.face(slot).map(|_| slot)
        });
        let primary = primary.unwrap_or(UI);
        let mut chain = vec![primary];
        for file in files {
            if let Some(slot) = self.slot_for(file, shift)
                && !chain.contains(&slot)
                && !matches!(self.slots[slot as usize], Slot::Missing)
            {
                chain.push(slot);
            }
        }
        chain.extend(self.fallback_slots(shift));
        for file in last {
            if let Some(slot) = self.slot_for(file, shift)
                && !chain.contains(&slot)
            {
                chain.push(slot);
            }
        }
        let italic = monospaced.then(|| self.italic_of(primary)).flatten();
        self.families.push(Family {
            primary,
            chain,
            shift,
            monospaced,
            features,
            italic,
            italic_checked: false,
        });
        // Two variants per family: upright and italic.
        self.ascii.extend([[None; 128]; 2]);
        self.ascii_bold.extend([[None; 128]; 2]);
        self.fill_ascii(self.families.len() - 1, false);
    }

    /// Puts an opened font in a new slot.
    pub(super) fn place(&mut self, face: Face, file: FontFile, shift: i16) -> u8 {
        let slot = self.slots.len() as u8;
        self.slots.push(Slot::opened(face, file.clone(), shift));
        self.placed.push((file, shift, slot));
        slot
    }

    /// Returns the slot of `file` at weight `shift`, new and unmapped unless a chain named it
    /// before; `None` when slot numbers have run out.
    pub(super) fn slot_for(&mut self, file: &FontFile, shift: i16) -> Option<u8> {
        let known = self.placed.iter().find(|(known, at, _)| known == file && *at == shift);
        if let Some(&(_, _, slot)) = known {
            return Some(slot);
        }
        if self.slots.len() >= usize::from(u8::MAX) {
            return None;
        }
        let slot = self.slots.len() as u8;
        self.slots.push(Slot::Pending(Choices::files(vec![file.clone()]), shift));
        self.placed.push((file.clone(), shift, slot));
        Some(slot)
    }

    /// Returns the platform fallback slots at weight `shift`, where most CJK comes from, adding
    /// them on first use. Color emoji has no weight and keeps one slot.
    pub(super) fn fallback_slots(&mut self, shift: i16) -> Vec<u8> {
        if let Some((_, slots)) = self.fallback_sets.iter().find(|(at, _)| *at == shift) {
            return slots.clone();
        }
        let first = self.fallback_sets.is_empty();
        let mut slots = Vec::with_capacity(self.fallbacks.len());
        for (i, choices) in self.fallbacks.clone().into_iter().enumerate() {
            if i == self.emoji_choice && !first {
                slots.push(self.emoji);
            } else if self.slots.len() < usize::from(u8::MAX) {
                slots.push(self.slots.len() as u8);
                self.slots.push(Slot::Pending(choices, shift));
            }
        }
        if first {
            self.emoji = slots.get(self.emoji_choice).copied().unwrap_or(UI);
        }
        self.fallback_sets.push((shift, slots.clone()));
        slots
    }
}

/// Resolves the first [`LISTED_FONTS`] configured fonts, skipping failures and duplicates.
pub(super) fn resolve_list(specs: &[FontSpec]) -> Vec<FontFile> {
    let mut files: Vec<FontFile> = Vec::new();
    for file in specs.iter().take(LISTED_FONTS).filter_map(FontSpec::resolve) {
        if !files.contains(&file) {
            files.push(file);
        }
    }
    files
}

fn first_opened(files: &[FontFile], shift: i16) -> Option<(Face, FontFile)> {
    files
        .iter()
        .find_map(|file| Face::open_at(file, shift).map(|face| (face, file.clone())))
}

/// Opens, at weight `shift`, the first of `files` that is a color emoji font.
pub(super) fn first_color_emoji(files: &[FontFile], shift: i16) -> Option<(Face, FontFile)> {
    let mut colored = files.iter().filter(|file| is_color_emoji(file));
    colored.find_map(|file| Face::open_at(file, shift).map(|face| (face, file.clone())))
}
