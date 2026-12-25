// 彩色 emoji、配置字体与系统文字。

#[test]
fn emoji_use_the_color_font_before_symbol_fonts() {
    let mut fonts = defaults();
    let emoji = fonts.emoji;
    assert!(fallbacks(&mut fonts, FontKind::Ui).contains(&emoji));
    fonts.ensure_loaded(emoji);
    // Nothing to compare without a color emoji font.
    let Some(face) = fonts.face(emoji) else {
        return;
    };
    let covered: Vec<(char, u16)> = ['😀', '⭐', '✅', '❌', '⚡', '☕', '✔', 'a']
        .into_iter()
        .map(|c| (c, face.glyph(c)))
        .filter(|&(_, glyph)| glyph != 0)
        .collect();
    for (c, glyph) in covered {
        for kind in [FontKind::Mono, FontKind::Ui, STACK] {
            let found = fonts.resolve(kind, false, c);
            if crate::text::emoji::presentation(c) {
                // The color font wins over earlier fonts that also have the character.
                assert_eq!(found, (emoji, glyph), "{c}");
            } else if c == 'a' {
                assert_ne!(found.0, emoji);
            }
        }
    }
}

/// Wherever it is configured, a color emoji font draws the emoji it has in every kind, ahead of
/// the platform's emoji font, and leaves the rest to the fonts that drew them before.
#[test]
fn a_configured_color_emoji_font_draws_its_emoji_in_every_kind() {
    use crate::text::test_font::emoji_font;

    let font = generated(emoji_font("FuiEmoji", &['a', '⭐', '😀'], true));
    let file = font.resolve().unwrap();
    let (own, none): (&[FontSpec], &[FontSpec]) = (&[font], &[]);
    for (ui, mono, stack) in [(own, none, none), (none, own, none), (none, none, own)] {
        let mut fonts = fonts_with(mono, ui, stack, (400, 500, 600));
        assert_eq!(configured_emoji(&mut fonts), Some(file.clone()));
        let slot = fonts.configured_emoji.unwrap();
        assert!(fonts.is_emoji_slot(slot) && fonts.is_emoji_slot(fonts.emoji));
        assert_eq!(fonts.emoji_face("😀").map(|(found, _)| found), Some(slot));
        for kind in [FontKind::Ui, FontKind::Mono, STACK] {
            for c in ['⭐', '😀'] {
                assert_eq!(fonts.resolve(kind, false, c).0, slot, "{c} in {kind:?}");
                // Color emoji have no weight.
                assert_eq!(fonts.resolve_weighted(kind, 3, false, c).0, slot, "{c}");
            }
            // An emoji it lacks, and text, come from the fonts that have them.
            for c in ['✅', 'a'] {
                assert_ne!(fonts.resolve(kind, false, c).0, slot, "{c} in {kind:?}");
            }
        }
        assert_ne!(fonts.emoji_face("✅").map(|(found, _)| found), Some(slot));
    }
}

/// The first color emoji font is taken, reading the interface fonts, the monospaced ones, then
/// the stacks; one of flags alone counts.
#[test]
fn the_first_configured_color_emoji_font_is_taken() {
    use crate::text::test_font::emoji_font;

    let text = generated(emoji_font("FuiText", &['a', '😀'], false));
    let flags = generated(emoji_font("FuiFlags", &['\u{1f1e8}', '\u{1f1e6}'], true));
    let emoji = generated(emoji_font("FuiLater", &['😀'], true));
    let file = flags.resolve().unwrap();
    let mut fonts = fonts_with(&[flags], &[text], &[emoji], (400, 400, 400));
    assert_eq!(configured_emoji(&mut fonts), Some(file));
    let slot = fonts.configured_emoji.unwrap();
    assert_eq!(fonts.resolve(FontKind::Ui, false, '\u{1f1e8}').0, slot);
    // What the flags font lacks is not looked for in a later color font.
    assert_ne!(fonts.resolve(FontKind::Ui, false, '😀').0, slot);
}

/// A text font is no emoji font, whether it has a glyph for an emoji or color glyphs for text.
#[test]
fn configured_text_fonts_are_not_emoji_fonts() {
    use crate::text::test_font::emoji_font;

    assert_eq!(defaults().configured_emoji, None);
    let missing = [FontSpec::Path("/nonexistent/font.ttf".into())];
    let fonts = fonts_with(&missing, &missing, &missing, (400, 400, 400));
    assert_eq!(fonts.configured_emoji, None);
    let plain = generated(emoji_font("FuiPlain", &['a', '😀'], false));
    let colored = generated(emoji_font("FuiColored", &['a', '⭐'], true));
    let mut fonts = fonts_with(&[plain], &[colored], &[], (400, 400, 400));
    assert_eq!(configured_emoji(&mut fonts), None);
    let slot = fonts.configured_emoji.unwrap();
    for c in ['⭐', '😀'] {
        assert_ne!(fonts.resolve(FontKind::Ui, false, c).0, slot, "{c}");
    }
    let platform = fonts.emoji;
    assert!(fonts.emoji_face("😀").is_none_or(|(found, _)| found == platform));
}

/// Without configured monospaced fonts, characters the primary lacks (Nerd Font icons) follow
/// the chain fontconfig has for `monospace`, in a monospaced stack at another weight too.
#[cfg(target_os = "linux")]
#[test]
fn the_default_monospace_font_falls_back_in_the_configured_order() {
    use crate::text::fontconfig::test_fonts::{self, CHAIN_SYMBOL, Isolated};
    let Some(isolated) = Isolated::new() else {
        return;
    };
    let file_of = |fonts: &Fonts, slot: u8| match &fonts.slots[usize::from(slot)] {
        Slot::Ready(loaded) => loaded.origin.as_ref().map(|(file, _)| file.path.clone()),
        _ => None,
    };
    let next = Some(isolated.regular(test_fonts::CHAIN_NEXT));
    for stack_weight in [400, 700] {
        let mut fonts = fonts_with(&[], &[], &[], (400, 400, stack_weight));
        for kind in [FontKind::Mono, STACK] {
            let (slot, glyph) = fonts.resolve(kind, false, CHAIN_SYMBOL);
            assert_ne!(glyph, 0, "{kind:?}");
            assert_eq!(file_of(&fonts, slot), next, "{kind:?} {stack_weight}");
        }
    }
}

/// Configured fonts that are all missing fall back to the defaults without an error.
#[test]
fn missing_configured_fonts_are_no_error() {
    let missing = FontSpec::Path("/nonexistent/font.ttf".into());
    let mut set = FontSet {
        ui: vec![missing.clone()],
        mono: vec![missing.clone()],
        ..FontSet::default()
    };
    let terminal = set.add(FontStack::monospaced(vec![missing.clone()]));
    let body = set.add(FontStack::proportional(vec![missing]));
    let mut fonts = Fonts::load(&set).expect("the defaults load");
    for kind in [FontKind::Ui, FontKind::Mono, terminal, body] {
        assert_ne!(fonts.resolve(kind, false, 'a').1, 0, "{kind:?}");
    }
}

/// A character only the other kind's configured font has still shows: that font comes after
/// the platform's, which a browser lacks altogether.
#[test]
fn a_configured_font_is_the_other_kinds_last_resort() {
    const INTER: &[u8] = include_bytes!("../../../../../../../assets/fonts/Inter-Regular.ttf");
    const MONO: &[u8] = include_bytes!("../../../../../../../assets/fonts/GeistMono-Regular.ttf");
    let set = FontSet {
        ui: vec![FontSpec::Bytes(INTER)],
        mono: vec![FontSpec::Bytes(MONO)],
        ..FontSet::default()
    };
    let fonts = Fonts::load(&set).expect("the fonts are built in");
    let chain = &fonts.families[MONO_FAMILY].chain;
    assert_eq!(chain.first(), Some(&fonts.primary(FontKind::Mono)));
    assert_eq!(chain.last(), Some(&fonts.primary(FontKind::Ui)));
}

/// Scripts outside the fixed fallback fonts come from whichever installed font the system
/// names for them, at both kinds; a character nothing has stays the missing glyph.
#[cfg(target_os = "macos")]
#[test]
fn the_system_names_a_font_for_scripts_the_fallbacks_lack() {
    let samples = [
        ("Thai", 'ก'),
        ("Thai mark", '\u{0e35}'),
        ("Lao", 'ສ'),
        ("Mongolian", 'ᠮ'),
        ("Syriac", 'ܐ'),
        ("Thaana", 'ދ'),
        ("Armenian", 'ա'),
        ("Devanagari", 'क'),
        ("Bengali", 'ক'),
        ("Gurmukhi", 'ਕ'),
        ("Gujarati", 'ક'),
        ("Oriya", 'କ'),
        ("Tamil", 'க'),
        ("Telugu", 'క'),
        ("Kannada", 'ಕ'),
        ("Malayalam", 'ക'),
        ("Sinhala", 'ක'),
        ("Khmer", 'ក'),
        ("Myanmar", 'က'),
        ("Tibetan", 'ཀ'),
        ("Ethiopic", 'አ'),
        ("Cherokee", 'Ꭰ'),
    ];
    let mut fonts = defaults();
    for kind in [FontKind::Ui, FontKind::Mono] {
        let blank: Vec<&str> = samples
            .iter()
            .filter(|&&(_, c)| fonts.resolve(kind, false, c).1 == 0)
            .map(|&(name, _)| name)
            .collect();
        assert!(blank.is_empty(), "{kind:?}: {blank:?}");
    }
    // Bold keeps the font found, widened or at its own weight.
    let (slot, glyph, _) = fonts.resolve_weighted(FontKind::Ui, 3, false, 'ก');
    assert!(glyph != 0 && fonts.face(slot).is_some());
}

/// Thai takes the system's font, whose own tables place its marks, `morx` alone included.
#[cfg(target_os = "macos")]
#[test]
fn thai_marks_are_placed_by_the_font() {
    use crate::Renderer;
    let renderer = Renderer::offscreen(10.0, 10.0, 1.0, crate::Color::hex(0xffffff)).unwrap();
    let mut cache = renderer.fonts.0.borrow_mut();
    // A tone mark over a vowel over a consonant.
    let text = "ที่";
    let line = cache.line(
        FontKind::Ui,
        crate::text::FontStyle::default(),
        40.0,
        text,
        None,
    );
    let plain: Vec<(u8, u16)> =
        text.chars().map(|c| cache.fonts.resolve(FontKind::Ui, false, c)).collect();
    let shaped: Vec<(u8, u16)> = line.glyphs.iter().map(|g| (g.slot, g.id)).collect();
    assert!(
        shaped.iter().all(|&(slot, _)| slot == plain[0].0),
        "{shaped:?}"
    );
    // Composed or substituted: not the glyphs each character maps to.
    assert_ne!(shaped, plain);
    assert_eq!(line.clusters.len(), 1);
}

#[test]
fn a_font_already_open_serves_a_character_before_the_system_is_asked() {
    let mut fonts = defaults();
    // The interface font stands in for a fallback the system opened for an earlier character.
    let (file, shift, slot) = fonts.placed[0].clone();
    fonts.system.push((file, shift, slot));
    let glyph = fonts.face(slot).expect("opened").glyph('A');
    assert_ne!(glyph, 0);
    let asked = SYSTEM_LOOKUPS.with(std::cell::Cell::get);
    assert_eq!(fonts.system_font_for(shift, 'A'), Some((slot, glyph)));
    assert_eq!(
        SYSTEM_LOOKUPS.with(std::cell::Cell::get),
        asked,
        "no lookup for a face already open"
    );
}
