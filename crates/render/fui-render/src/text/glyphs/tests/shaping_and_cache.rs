// 整形与缓存：emoji 序列、字宽、连字与字体切换。

#[test]
fn emoji_sequences_are_composed_by_the_emoji_font() {
    let fonts = Fonts::load(&FontSet::default()).expect("the system has a monospace font");
    let mut cache = GlyphCache::new(fonts);
    // Nothing to compare without a color emoji font.
    if cache.fonts.emoji_face("😀").is_none() || cache.shaped(14.0, "😀\u{fe0f}").is_none() {
        return;
    }
    let size = 20.0;
    let single = cache.lookup_styled(FontKind::Ui, FontStyle::default(), size, '😀').advance;
    assert!(single > 0.0);
    for unit in [
        "❤\u{fe0f}",
        "👍\u{1f3fd}",
        "👨\u{200d}👩\u{200d}👧",
        "🇨🇳",
        "1\u{fe0f}\u{20e3}",
    ] {
        let Some(shaped) = cache.shaped(14.0, unit) else {
            continue;
        };
        // Only these two compose in every emoji font; others may yield several glyphs.
        if matches!(unit, "❤\u{fe0f}" | "👍\u{1f3fd}") {
            assert_eq!(shaped.glyphs.len(), 1, "{unit:?}");
        }
        assert!(shaped.advance() > 0.0, "{unit:?}");
        let width = cache.measure(FontKind::Ui, FontStyle::default(), size, unit);
        assert!((width - shaped.advance() * size).abs() < 0.01);
        // Surrounding text adds linearly: measure and draw segment alike.
        let around = cache.measure(
            FontKind::Ui,
            FontStyle::default(),
            size,
            &format!("a{unit}b"),
        );
        let ends = cache.measure(FontKind::Ui, FontStyle::default(), size, "ab");
        assert!((around - ends - width).abs() < 0.01, "{unit:?}");
    }
    // Two layers, the second moving back, take one layer's width.
    let layered = Shaped {
        slot: 0,
        glyphs: vec![(1, 0.0, 0.0, 1.0), (2, -1.0, 0.0, 1.0)],
    };
    assert!((layered.advance() - 1.0).abs() < 1e-6);
    // Text presentation is not composed; its width is that of the visible characters.
    assert!(cache.shaped(14.0, "a\u{fe0f}").is_none());
    let plain = cache.measure(FontKind::Ui, FontStyle::default(), size, "a");
    let marked = cache.measure(FontKind::Ui, FontStyle::default(), size, "a\u{fe0f}");
    assert!((plain - marked).abs() < 0.01);
}

#[test]
fn the_sequence_cache_keeps_entries_in_use_across_generations() {
    let fonts = Fonts::load(&FontSet::default()).expect("the system has a monospace font");
    let mut cache = GlyphCache::new(fonts);
    let kept = "a\u{fe0f}";
    cache.shaped(14.0, kept);
    // `kept`, used while two generations fill, stays in the new one.
    for code in 0..2 * SEQUENCE_ENTRIES as u32 {
        let c = char::from_u32(0x4e00 + code).unwrap();
        cache.shaped(14.0, &format!("{c}\u{fe0f}"));
        cache.shaped(14.0, kept);
        assert!(cache.sequences[0].contains_key(kept));
    }
    assert!(cache.sequences[0].len() <= SEQUENCE_ENTRIES);
    assert!(cache.sequences[1].len() <= SEQUENCE_ENTRIES);
}

/// Per-character advances of shaped text come from the drawn line: they add up to the measured
/// width, and each running sum is where the next glyph is drawn.
#[test]
fn advances_of_shaped_text_follow_the_line() {
    let mut cache = GlyphCache::new(Fonts::load(&FontSet::default()).unwrap());
    let (kind, style, size) = (FontKind::Ui, FontStyle::default(), 24.0);
    let text = "AVATAR To";
    let chars: Vec<char> = text.chars().collect();
    let mut advances = Vec::new();
    cache.advances(kind, style, size, &chars, &mut advances);
    assert_eq!(advances.len(), chars.len());
    let sum: f32 = advances.iter().sum();
    let width = cache.measure(kind, style, size, text);
    assert!((sum - width).abs() < 1e-3, "{sum} {width}");

    let line = cache.line(kind, style, size, text, None);
    assert_eq!(line.glyphs.len(), chars.len(), "one glyph per letter");
    let mut pen = 0.0;
    for (glyph, advance) in line.glyphs.iter().zip(&advances) {
        assert!(
            (glyph.x - pen).abs() < 1e-3,
            "{} at {} not {pen}",
            glyph.base,
            glyph.x
        );
        pen += advance;
    }
    // System interface fonts kern these pairs, which per-character advances would miss.
    let plain: f32 = chars.iter().map(|&c| cache.lookup_styled(kind, style, size, c).advance).sum();
    if cfg!(target_vendor = "apple") {
        assert!(sum < plain - 1.0, "{sum} {plain}");
    }
}

/// Text laid out per character adds up to its measured width too, squeezed punctuation and
/// emoji sequences included.
#[test]
fn advances_of_unshaped_text_add_up_to_the_measured_width() {
    let mut cache = GlyphCache::new(Fonts::load(&FontSet::default()).unwrap());
    let (kind, style, size) = (FontKind::Ui, FontStyle::default(), 20.0);
    for text in ["你好，「世界」。", "1👍🏽2", "12:30"] {
        let chars: Vec<char> = text.chars().collect();
        let mut advances = Vec::new();
        cache.advances(kind, style, size, &chars, &mut advances);
        assert_eq!(advances.len(), chars.len(), "{text}");
        let sum: f32 = advances.iter().sum();
        let width = cache.measure(kind, style, size, text);
        assert!((sum - width).abs() < 1e-3, "{text}: {sum} {width}");
    }
}

/// With a font in the repository: one with programming ligatures is not on every machine.
#[test]
fn a_ligature_asked_for_again_is_the_one_shaped() {
    let inter = include_bytes!("../../../../../../../assets/fonts/Inter-Regular.ttf");
    let set = FontSet {
        ui: vec![crate::FontSpec::Bytes(inter)],
        ..FontSet::default()
    };
    let mut cache = GlyphCache::new(Fonts::load(&set).unwrap());
    let arrow = cache.ligatures(FontKind::Ui, false, 14.0, "->").expect("Inter draws an arrow");
    let again = cache.ligatures(FontKind::Ui, false, 14.0, "->").unwrap();
    assert!(std::rc::Rc::ptr_eq(&arrow, &again));
    // Nothing to substitute is remembered too, and other runs are not taken for it.
    assert!(cache.ligatures(FontKind::Ui, false, 14.0, "ab").is_none());
    assert!(cache.ligatures(FontKind::Ui, false, 14.0, "ab").is_none());
    assert!(cache.ligatures(FontKind::Ui, false, 14.0, "->").is_some());
}

/// A sequence is shaped by the configured color emoji font when that has every character of it
/// that is drawn, else by the platform's.
#[test]
fn emoji_sequences_take_the_configured_font_that_has_them() {
    use crate::text::test_font::flag_font;

    // Regional indicators A, C and N and the white flag, each 500 units wide; C and N in a row
    // are one glyph 900 units wide.
    let chars = ['\u{1f1e6}', '\u{1f1e8}', '\u{1f1f3}', '🏳'];
    let flags = flag_font("FuiFlags", &chars, ['\u{1f1e8}', '\u{1f1f3}']);
    let set = FontSet {
        mono: vec![crate::FontSpec::Bytes(flags.leak())],
        ..FontSet::default()
    };
    let mut cache = GlyphCache::new(Fonts::load(&set).expect("the system has an interface font"));
    let (configured, _) = cache.fonts.emoji_face("🇨🇳").expect("the font is built in");
    let platform = cache.fonts.emoji_face("😀").map(|(slot, _)| slot);
    assert_ne!(platform, Some(configured));
    // The font's rule joins the two letters of its flag, and no others.
    let flag = cache.shaped(14.0, "🇨🇳").expect("the font has both letters");
    assert_eq!((flag.slot, flag.glyphs.len()), (configured, 1));
    assert!((flag.advance() - 0.9).abs() < 0.01, "{:?}", flag.glyphs);
    let letters = cache.shaped(14.0, "🇨🇦").expect("the font has both letters");
    assert_eq!((letters.slot, letters.glyphs.len()), (configured, 2));
    assert!(
        (letters.advance() - 1.0).abs() < 0.01,
        "{:?}",
        letters.glyphs
    );
    // The selector is not drawn, so the font need not have it.
    let white = cache.shaped(14.0, "🏳\u{fe0f}").expect("the font has the flag");
    assert_eq!((white.slot, white.glyphs.len()), (configured, 1));
    // A sequence it has only part of, or none of, is left to the platform's font, which may
    // compose it; without one it is drawn per character.
    for unit in ["🏳\u{fe0f}\u{200d}🌈", "😀\u{fe0f}"] {
        let other = cache.shaped(14.0, unit).map(|shaped| shaped.slot);
        assert!(other.is_none() || other == platform, "{unit}: {other:?}");
    }
}

#[test]
fn a_space_after_an_emoji_takes_the_text_font() {
    let fonts = Fonts::load(&FontSet::default()).expect("the system has a monospace font");
    let mut cache = GlyphCache::new(fonts);
    // Nothing to compare without a color emoji font.
    if cache.fonts.emoji_face("😀").is_none() {
        return;
    }
    let style = FontStyle::default();
    let space = cache.lookup_styled(FontKind::Ui, style, 14.0, ' ').advance;
    let mut advances = Vec::new();
    // The letter makes the text shaped.
    cache.advances(FontKind::Ui, style, 14.0, &['🔍', ' ', 'a'], &mut advances);
    assert!(
        (advances[1] - space).abs() < 0.01,
        "{advances:?} vs {space}"
    );
}

#[test]
fn changing_fonts_lays_out_the_same_text_again() {
    let mut cache = optical_cache();
    let face = (FontKind::Ui, FontStyle::default(), 40.0);
    assert_eq!(cache.measure_in(face, "AA", 0..1), 28.0);
    cache.set_fonts(Fonts::load(&contextual_fonts()).unwrap());
    assert_eq!(cache.measure_in(face, "AA", 0..1), 20.0);
}
