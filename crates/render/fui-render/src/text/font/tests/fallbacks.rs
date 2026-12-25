// 回退链、系统字体与字体栈。

#[cfg(target_os = "macos")]
#[test]
fn kana_does_not_fall_to_the_korean_font_in_chinese() {
    let mut fonts = defaults();
    let (slot, _) = fonts.resolve(FontKind::Ui, false, 'あ');
    let Slot::Ready(loaded) = &fonts.slots[usize::from(slot)] else {
        panic!("no face for kana");
    };
    let file = loaded.origin.as_ref().unwrap().0.path.to_string_lossy();
    assert!(!file.ends_with("AppleSDGothicNeo.ttc"), "{file}");
}

/// With the app in Japanese, Han characters come from a Japanese font, and bold ones from its
/// own heavier face.
#[cfg(any(windows, target_os = "macos"))]
#[test]
fn japanese_han_and_its_bold_come_from_a_japanese_font() {
    let set = FontSet {
        cjk_language: Some("ja-JP".into()),
        ..FontSet::default()
    };
    let found = Candidates::for_platform(&[], &[], Some("ja"));
    let installed = found.fallbacks[0].all().into_iter().find(|file| file.path.is_file());
    let Some(japanese) = installed else {
        return;
    };
    let mut fonts = Fonts::load(&set).unwrap();
    for kind in [FontKind::Ui, FontKind::Mono] {
        for c in ['直', '画', '骨'] {
            let (slot, glyph) = fonts.resolve(kind, false, c);
            let Slot::Ready(loaded) = &fonts.slots[usize::from(slot)] else {
                panic!("the face for {c} is missing");
            };
            assert_eq!(loaded.origin.as_ref().unwrap().0.path, japanese.path, "{c}");
            assert_ne!(glyph, 0, "{c}");
            // MS Gothic, the last resort on Windows, has no bold of its own.
            if !japanese.path.ends_with("msgothic.ttc") {
                let (bold, _, widened) = fonts.resolve_weighted(kind, 3, false, c);
                assert!(bold != slot && widened == 0, "{c}: a heavier face");
            }
        }
    }
}

/// A version 1 OS/2 table lacks x-height and cap height, so they are measured from outlines.
#[test]
fn fonts_without_stated_heights_measure_their_letters() {
    let fonts = defaults();
    let face = fonts.primary_face(FontKind::Mono).unwrap();
    let font = face.font();
    let stated = crate::text::glyphs::heights(font, 100.0);

    // A copy of the font with the OS/2 version set to 1.
    let skrifa::font::Source::Blob(file) = font.source() else {
        panic!("fonts are read from files");
    };
    let os2 = font.tables().os2_data().expect("the font has an OS/2 table");
    let at = os2.as_ptr() as usize - file.as_ptr() as usize;
    let mut data = file.to_vec();
    data[at..at + 2].copy_from_slice(&1u16.to_be_bytes());
    let data = shared(data);
    let name = postscript_name(font);
    let old = face::fonts(&data).map(|(_, old)| old).find(|old| postscript_name(old) == name);
    let old = face::instance(&old.expect("the copy has the font"), &face.coords);
    assert!(old.metrics().x_height.is_none_or(|h| h.to_f32() == 0.0));

    let measured = crate::text::glyphs::heights(&old, 100.0);
    // Outlines include overshoot, a few percent off the declared values.
    assert!(
        (measured.0 - stated.0).abs() < 4.0,
        "{measured:?} {stated:?}"
    );
    assert!(
        (measured.1 - stated.1).abs() < 4.0,
        "{measured:?} {stated:?}"
    );
    assert!(measured.0 > 30.0 && measured.1 > measured.0, "{measured:?}");
}

/// A name that is not found must not let a fontconfig fallback take the next one's place.
#[cfg(target_os = "linux")]
#[test]
fn a_missing_font_does_not_take_the_place_of_the_next_one() {
    use crate::text::fontconfig::test_fonts::{self, Isolated};

    let Some(isolated) = Isolated::new() else {
        return;
    };
    let specs = [
        FontSpec::Name("Fui Missing 7f3a".into()),
        FontSpec::Name(test_fonts::DEFAULT.into()),
    ];
    let files = resolve_list(&specs);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, isolated.regular(test_fonts::DEFAULT));
}

/// The CJK fallback slot skips fonts without Han characters that fontconfig ranks first.
#[cfg(target_os = "linux")]
#[test]
fn the_cjk_slot_skips_fonts_without_chinese() {
    let query = "sans-serif:lang=zh-cn";
    let covers = |file: &FontFile| Face::open(file).is_some_and(|face| face.glyph('中') != 0);
    let sorted = fontconfig::sorted(query);
    let Some(chinese) = sorted.iter().find(|file| covers(file)) else {
        return;
    };
    let latin = sorted.iter().find(|file| Face::open(file).is_some() && !covers(file));
    let Some(latin) = latin else {
        return;
    };

    // A font without Han comes first; the later one is chosen.
    let choices = Choices {
        query: None,
        files: vec![latin.clone(), chinese.clone()],
        probe: Some('中'),
    };
    let (face, _) = choices.open(0).unwrap();
    assert_ne!(face.glyph('中'), 0);

    // The same for query results, whatever fontconfig ranks first.
    let choices = Choices {
        query: Some(query.to_owned()),
        files: Vec::new(),
        probe: Some('中'),
    };
    assert_ne!(choices.open(0).unwrap().0.glyph('中'), 0);

    // If none has it, the first that opens is used.
    let choices = Choices {
        query: None,
        files: vec![latin.clone()],
        probe: Some('中'),
    };
    assert!(choices.open(0).is_some());
}

/// The default Linux fonts draw Chinese when a Chinese font is installed.
#[cfg(target_os = "linux")]
#[test]
fn chinese_text_finds_a_font_on_linux() {
    let files = fontconfig::files().unwrap_or_default();
    let has_chinese = files.iter().any(|path| {
        Face::open(&FontFile::first(path.clone())).is_some_and(|face| face.glyph('中') != 0)
    });
    if !has_chinese {
        return;
    }
    let mut fonts = defaults();
    for kind in [FontKind::Ui, FontKind::Mono] {
        let (_, glyph) = fonts.resolve(kind, false, '中');
        assert_ne!(glyph, 0, "{kind:?}");
    }
}

/// Later listed fonts precede the interface and platform fallbacks, unopenable ones are skipped,
/// and a stack shares the monospaced list while interface text does not use it.
#[cfg(target_os = "macos")]
#[test]
fn font_lists_fall_back_in_order() {
    let path = |p: &str| FontSpec::Path(p.into());
    let mono = [
        path("/System/Library/Fonts/Monaco.ttf"),
        path("/nonexistent/font.ttf"),
        path("/System/Library/Fonts/Hiragino Sans GB.ttc"),
    ];
    let mut fonts = fonts_with(&mono, &[], &[], (400, 400, 400));
    let primary = fonts.primary(FontKind::Mono);
    assert_eq!(fonts.resolve(FontKind::Mono, false, 'a').0, primary);
    let (slot, glyph) = fonts.resolve(FontKind::Mono, false, '中');
    assert_ne!(glyph, 0);
    // The listed font, which comes before the platform fallbacks in the chain.
    let chain = &fonts.families[MONO_FAMILY].chain;
    assert_eq!(chain[..2], [primary, slot], "{chain:?}");
    assert!(!fallbacks(&mut fonts, FontKind::Mono).contains(&slot));
    assert_eq!(fonts.resolve(FontKind::Mono, true, '中').0, slot);
    assert_eq!(fonts.resolve(STACK, false, '中').0, slot);
    assert_ne!(fonts.resolve(FontKind::Ui, false, '中').0, slot);

    // The first font that opens becomes primary.
    let mut fonts = fonts_with(&mono[1..], &[], &[], (400, 400, 400));
    let primary = fonts.primary(FontKind::Mono);
    assert_eq!(fonts.resolve(FontKind::Mono, false, '中').0, primary);
}

/// Configured monospaced and interface fonts are each other's fallbacks only as a last resort.
#[cfg(target_os = "macos")]
#[test]
fn a_configured_font_stays_in_its_own_area() {
    let hiragino = FontSpec::Path("/System/Library/Fonts/Hiragino Sans GB.ttc".into());
    let mut builtin = defaults();
    let ui = builtin.resolve(FontKind::Ui, false, '中');
    assert!(
        fallbacks(&mut builtin, FontKind::Ui).contains(&ui.0),
        "{ui:?}"
    );
    let file = |fonts: &Fonts, slot: u8| {
        let placed = fonts.placed.iter().find(|(_, _, at)| *at == slot);
        placed.map(|(file, _, _)| file.path.clone())
    };

    let mut fonts = fonts_with(std::slice::from_ref(&hiragino), &[], &[], (400, 400, 400));
    let primary = fonts.primary(FontKind::Mono);
    assert_eq!(fonts.resolve(FontKind::Mono, false, '中').0, primary);
    assert_eq!(fonts.resolve(STACK, false, '中').0, primary);
    for kind in [FontKind::Ui, FontKind::Math] {
        let (slot, _) = fonts.resolve(kind, false, '中');
        assert_eq!(file(&fonts, slot), None, "{kind:?}");
        assert!(fallbacks(&mut fonts, kind).contains(&slot), "{kind:?}");
    }

    let mut fonts = fonts_with(&[], std::slice::from_ref(&hiragino), &[], (400, 400, 400));
    assert_eq!(fonts.resolve(FontKind::Ui, false, '中').0, UI);
    for kind in [FontKind::Mono, STACK] {
        let (slot, _) = fonts.resolve(kind, false, '中');
        assert!(fallbacks(&mut fonts, kind).contains(&slot), "{kind:?}");
    }

    // Nor at a separate stack weight: it comes only after everything else.
    let fonts = fonts_with(&[], &[hiragino], &[], (400, 400, 300));
    let ui_file = file(&fonts, UI);
    let chain = &fonts.families[FIRST_STACK].chain;
    let (last, rest) = chain.split_last().expect("a chain has its primary");
    assert_eq!(file(&fonts, *last), ui_file);
    assert!(rest.iter().all(|&slot| file(&fonts, slot) != ui_file));
}

#[test]
fn a_family_uses_the_ui_font_when_none_of_its_own_opens() {
    // As monospaced and math text do on a system without such fonts.
    let mut fonts = defaults();
    let missing = FontFile::first("/nonexistent/font.ttf");
    fonts.add_family(&[missing], &(Vec::new(), Vec::new()), 0, true, &[]);
    let kind = FontKind::Custom((fonts.families.len() - 1 - FIRST_STACK) as u8);
    assert_eq!(fonts.resolve(kind, false, 'a').0, UI);
    // Italic takes the interface font's own italic where it has one.
    let (italic, _) = fonts.resolve(kind, true, 'a');
    assert!(
        italic == UI || fonts.italics.contains(&(italic, UI)),
        "{italic}"
    );
    assert_eq!(fonts.primary(kind), UI);
    let ui = fonts.face(UI).unwrap();
    assert!(std::ptr::eq(fonts.primary_face(kind).unwrap(), ui));
    assert_eq!(
        fonts.resolve(kind, false, 'a'),
        fonts.resolve(FontKind::Ui, false, 'a')
    );
}

#[test]
fn sibling_files_share_the_name_up_to_the_first_hyphen() {
    use std::path::Path;

    let prefix = |name: &str| weight::name_prefix(Path::new(name));
    assert_eq!(
        prefix("JetBrainsMono-Regular.ttf").as_deref(),
        Some("jetbrainsmono-")
    );
    // A longer family name in the same directory is not a sibling.
    assert!(!"notosansmono-bold.ttf".starts_with(&prefix("NotoSans-Regular.ttf").unwrap()));
    // Without `-`, three characters: weights of a family often share only the start.
    assert_eq!(prefix("segoeui.ttf").as_deref(), Some("seg"));
    assert!("seguisb.ttf".starts_with(&prefix("segoeui.ttf").unwrap()));
    assert!("msyhbd.ttc".starts_with(&prefix("msyh.ttc").unwrap()));
    assert!("dejavusansmono-bold.ttf".starts_with(&prefix("DejaVuSansMono.ttf").unwrap()));
    assert_eq!(prefix("ab"), None);
}
