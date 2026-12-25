// 斜体、字重与粗体选择。

#[test]
#[cfg(target_os = "macos")]
fn italics_are_found_next_to_the_regular_face() {
    // `SFNSMonoItalic.ttf` beside `SFNSMono.ttf`.
    let sf = FontFile::first("/System/Library/Fonts/SFNSMono.ttf");
    let face = Face::open(&sf).expect("SF Mono ships with macOS");
    let found = italic_candidates(&sf, &face);
    assert_eq!(
        found[0].path,
        std::path::PathBuf::from("/System/Library/Fonts/SFNSMonoItalic.ttf")
    );

    // `Menlo-Italic` in the same collection.
    let menlo = FontFile::first("/System/Library/Fonts/Menlo.ttc");
    let face = Face::open(&menlo).unwrap();
    let found = italic_candidates(&menlo, &face);
    assert_eq!(found[0].postscript.as_deref(), Some("Menlo-Italic"));
    let italic = Face::open(&found[0]).unwrap();
    assert_eq!(
        postscript_name(italic.font()).as_deref(),
        Some("Menlo-Italic")
    );
}

#[cfg(target_os = "macos")]
#[test]
fn italic_ascii_takes_the_fast_path_without_an_italic() {
    // Monaco has no italic: italic text falls on the upright face through the ASCII table.
    let monaco = FontSpec::Path("/System/Library/Fonts/Monaco.ttf".into());
    let mut fonts = fonts_with(&[monaco], &[], &[], (400, 400, 400));
    let regular = fonts.resolve(FontKind::Mono, false, 'a');
    assert_eq!(fonts.resolve(FontKind::Mono, true, 'a'), regular);
    assert_eq!(fonts.families[MONO_FAMILY].italic, None);
    assert!(fonts.resolved.is_empty());
}

#[cfg(target_os = "macos")]
#[test]
fn a_monospaced_font_draws_italics_with_its_own_italic() {
    // Menlo has an italic with the same cells.
    let menlo = FontSpec::Path("/System/Library/Fonts/Menlo.ttc".into());
    let mut fonts = fonts_with(&[menlo], &[], &[], (400, 400, 400));
    let regular = fonts.resolve(FontKind::Mono, false, 'a');
    let italic = fonts.resolve(FontKind::Mono, true, 'a');
    assert_ne!(italic.0, regular.0);
    assert!(fonts.is_italic_slot(italic.0) && !fonts.is_italic_slot(regular.0));
    // So does its bold, which is then not slanted again.
    let (bold, _, widened) = fonts.resolve_weighted(FontKind::Mono, 3, true, 'a');
    assert!(fonts.is_italic_slot(bold) && widened == 0);
    // Proportional text has no italic of its own: it is slanted.
    let ui = fonts.resolve(FontKind::Ui, false, 'a');
    assert_eq!(fonts.resolve(FontKind::Ui, true, 'a'), ui);
}

#[cfg(target_os = "macos")]
#[test]
fn a_stack_uses_its_own_fonts_then_those_it_is_based_on() {
    // An empty stack is the kind it is based on; so is one whose fonts cannot open.
    let mut fonts = defaults();
    let mono = fonts.resolve(FontKind::Mono, false, 'a');
    assert_eq!(fonts.resolve(STACK, false, 'a'), mono);
    assert_eq!(
        fonts.resolve(STACK, true, 'a').0,
        fonts.resolve(FontKind::Mono, true, 'a').0
    );
    let missing = FontSpec::Path("/nonexistent/font.ttf".into());
    let mut fonts = fonts_with(&[], &[], &[missing], (400, 400, 400));
    assert_eq!(fonts.resolve(STACK, false, 'a'), mono);
    // A stack that is not in the set draws as interface text.
    let ui = fonts.resolve(FontKind::Ui, false, 'a');
    assert_eq!(fonts.resolve(FontKind::Custom(7), false, 'a'), ui);
    assert!(!fonts.monospaced(FontKind::Custom(7)));

    // A font of its own is primary. Monaco has no italic, so its italic is the upright.
    let monaco = FontSpec::Path("/System/Library/Fonts/Monaco.ttf".into());
    let mut fonts = fonts_with(&[], &[], std::slice::from_ref(&monaco), (400, 400, 400));
    let (slot, glyph) = fonts.resolve(STACK, false, 'a');
    assert_eq!(slot, fonts.primary(STACK));
    assert_ne!(slot, fonts.primary(FontKind::Mono));
    assert_ne!(glyph, 0);
    assert_eq!(fonts.resolve(STACK, true, 'a'), (slot, glyph));
    assert!(fonts.monospaced(STACK));
    // Characters it lacks come from the fonts after it.
    let (cjk, glyph) = fonts.resolve(STACK, false, '字');
    assert_ne!(glyph, 0);
    assert_ne!(cjk, slot);
    assert_eq!(fonts.resolve(FontKind::Mono, false, '字').0, cjk);

    // A proportional stack continues with the interface fonts.
    let mut set = FontSet::default();
    let body = set.add(FontStack::proportional(vec![monaco]));
    let mut fonts = Fonts::load(&set).unwrap();
    assert_eq!(fonts.resolve(body, false, 'a').0, fonts.primary(body));
    assert_ne!(fonts.primary(body), UI);
    assert!(!fonts.monospaced(body));
    assert_eq!(
        fonts.resolve(body, false, '字'),
        fonts.resolve(FontKind::Ui, false, '字')
    );
}

#[test]
fn a_separate_stack_weight_uses_its_own_faces() {
    // The stack gets its own primary and fallbacks; CJK comes from its copy.
    let mut fonts = fonts_with(&[], &[], &[], (400, 400, 300));
    let shared = fallbacks(&mut fonts, FontKind::Mono);
    let own = fallbacks(&mut fonts, STACK);
    assert_ne!(fonts.primary(STACK), fonts.primary(FontKind::Mono));
    assert_eq!(own.len(), shared.len());
    let (cjk, _) = fonts.resolve(STACK, false, '中');
    assert!(!shared.contains(&cjk), "{cjk}");
    // Color emoji have no weight and share one slot.
    assert!(own.contains(&fonts.emoji));
    let (slot, _) = fonts.resolve(STACK, false, '😀');
    assert_eq!(slot, fonts.resolve(FontKind::Mono, false, '😀').0);

    // At the weight of the kind it is based on, the stack shares its fonts.
    let fonts = defaults();
    assert_eq!(fonts.primary(STACK), fonts.primary(FontKind::Mono));
    assert_eq!(fonts.fallback_sets.len(), 1);
}

#[test]
fn a_separate_monospaced_weight_uses_its_own_fallback_faces() {
    // Monospaced CJK comes from its own copy; interface text keeps the original.
    let mut fonts = fonts_with(&[], &[], &[], (400, 600, 600));
    let (ui_set, mono_set) = (
        fallbacks(&mut fonts, FontKind::Ui),
        fallbacks(&mut fonts, FontKind::Mono),
    );
    assert_eq!(mono_set.len(), ui_set.len());
    let (mono, _) = fonts.resolve(FontKind::Mono, false, '中');
    let (ui, _) = fonts.resolve(FontKind::Ui, false, '中');
    // From the fallbacks, or from the interface chain where fontconfig lists a CJK font.
    let ui_chain = &fonts.families[UI_FAMILY].chain;
    assert!(
        !ui_set.contains(&mono) && !ui_chain.contains(&mono),
        "{mono}"
    );
    assert!(ui_set.contains(&ui) || ui_chain.contains(&ui), "{ui}");
    // Color emoji still share one slot.
    assert!(mono_set.contains(&fonts.emoji));
    // A stack at the monospaced weight shares its fonts.
    assert_eq!(fonts.primary(STACK), fonts.primary(FontKind::Mono));
    assert_eq!(fonts.resolve(STACK, false, '中').0, mono);

    // At the interface weight nothing is copied.
    let fonts = fonts_with(&[], &[], &[], (500, 500, 500));
    assert_eq!(fonts.fallback_sets.len(), 1);
    assert_eq!(
        fonts.placed.iter().filter(|(_, shift, _)| *shift != 100).count(),
        0
    );
}

#[test]
fn italic_text_falls_back_to_the_regular_face() {
    let mut fonts = defaults();
    // The italic with one, the upright without; either draws.
    let (slot, glyph) = fonts.resolve(FontKind::Mono, true, 'a');
    assert!(fonts.is_italic_slot(slot) || slot == fonts.primary(FontKind::Mono));
    assert_ne!(glyph, 0);
    // Characters the italic lacks fall back as upright ones do; nothing to compare on systems
    // without Chinese fonts.
    let regular = fonts.resolve(FontKind::Mono, false, '中');
    if regular.1 != 0 {
        assert_eq!(fonts.resolve(FontKind::Mono, true, '中'), regular);
    }
}

/// Bold takes a derived slot when the font has a weight axis, a heavier sibling or a heavier
/// system instance; otherwise it keeps the slot and widens strokes.
#[cfg(target_os = "macos")]
#[test]
fn bold_uses_the_weight_the_font_provides() {
    let mut fonts = defaults();
    // Interface Latin comes from SF (axis), Chinese from PingFang (instances up to Semibold 600).
    for (c, gained) in [('A', 300.0), ('中', 200.0)] {
        let (regular, _) = fonts.resolve(FontKind::Ui, false, c);
        let (slot, glyph, style) = fonts.resolve_weighted(FontKind::Ui, 3, false, c);
        assert_eq!(style, 0, "{c}");
        assert_ne!(slot, regular, "{c}");
        assert_ne!(glyph, 0, "{c}");
        assert!(fonts.is_derived_slot(slot), "{c}");
        assert_eq!(fonts.face(slot).unwrap().gained, gained, "{c}");
    }
    let (regular, _) = fonts.resolve(STACK, false, 'A');
    let (slot, _, style) = fonts.resolve_weighted(STACK, 3, false, 'A');
    assert_eq!(style, 0);
    assert_ne!(slot, regular);
    // A derived bold is its own end: it derives nothing more.
    let count = fonts.slots.len();
    assert_eq!(fonts.weighted(slot, 3), None);
    assert_eq!(fonts.slots.len(), count);

    // Monaco has no siblings: bold keeps the slot, even below regular weight.
    let monaco = FontSpec::Path("/System/Library/Fonts/Monaco.ttf".into());
    for weight in [400, 300] {
        let mut fonts = fonts_with(
            std::slice::from_ref(&monaco),
            &[],
            &[],
            (400, weight, weight),
        );
        let (slot, glyph) = fonts.resolve(FontKind::Mono, false, 'A');
        assert_eq!(
            fonts.resolve_weighted(FontKind::Mono, 3, false, 'A'),
            (slot, glyph, 3),
            "{weight}"
        );
    }
}

/// Color emoji keep their slot and are never widened.
#[test]
fn bold_emoji_keep_their_glyph() {
    let mut fonts = defaults();
    let emoji = fonts.resolve(FontKind::Ui, false, '😀');
    if emoji.1 != 0 {
        assert_eq!(
            fonts.resolve_weighted(FontKind::Ui, 3, false, '😀'),
            (emoji.0, emoji.1, 0)
        );
    }
}

/// `PingFang` has no axis to follow: the weight setting takes a named instance.
#[cfg(target_os = "macos")]
#[test]
fn system_outlined_fonts_follow_the_weight_with_named_instances() {
    let mut fonts = fonts_with(&[], &[], &[], (600, 600, 600));
    let (slot, _) = fonts.resolve(FontKind::Ui, false, '中');
    let face = fonts.face(slot).unwrap();
    if face.system.is_none() {
        return;
    }
    assert_eq!((face.gained, face.embolden), (200.0, 0.0));
}

/// On Linux a font without a weight axis takes the bold file beside it; skipped without
/// `DejaVuSansMono.ttf`.
#[cfg(target_os = "linux")]
#[test]
fn bold_uses_the_bold_file_next_to_the_regular_one() {
    let dir = std::path::Path::new("/usr/share/fonts/truetype/dejavu");
    let regular = dir.join("DejaVuSansMono.ttf");
    if !regular.is_file() || !dir.join("DejaVuSansMono-Bold.ttf").is_file() {
        return;
    }
    let mut fonts = fonts_with(&[FontSpec::Path(regular)], &[], &[], (400, 400, 400));
    let (regular, _) = fonts.resolve(FontKind::Mono, false, 'A');
    let (slot, _, style) = fonts.resolve_weighted(FontKind::Mono, 3, false, 'A');
    assert_eq!(style, 0);
    assert_ne!(slot, regular);
    let face = fonts.face(slot).unwrap();
    assert_eq!((face.gained, face.embolden), (300.0, 0.0));
}
