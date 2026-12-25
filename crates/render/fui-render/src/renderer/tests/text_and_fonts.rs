// 文本对比度、emoji、字体缓存与共享字体集。

#[test]
fn text_contrast_adjusts_ink_weight_and_updates_cached_glyphs() {
    let mut renderer = Renderer::offscreen(120.0, 28.0, 1.0, Color::hex(0x000000)).unwrap();
    let mut ink = |contrast| {
        renderer.font_system().set_text_contrast(contrast);
        renderer.draw(|frame| {
            let (all, white) = (frame.bounds(), Color::hex(0xffffff));
            frame.text(Font::ui(14.0), (4.0, 20.0), "Handgloves", white, all);
        });
        renderer
            .snapshot()
            .unwrap()
            .pixels
            .iter()
            .map(|p| u64::from(p & 0xff))
            .sum::<u64>()
    };
    let light = ink(Some(1000));
    let default = ink(None);
    let stock_windows = ink(Some(1400));
    let bold = ink(Some(2000));
    assert_eq!(
        stock_windows, default,
        "stock Windows ClearType contrast (1400) must match default weight"
    );
    assert!(
        light < default && default < bold,
        "expected light ({light}) < default ({default}) < bold ({bold})"
    );
    // Light ink gets the stronger coverage curve even inside a light-background window (such as
    // white text on a dark tooltip or primary button).
    let mut on_light = Renderer::offscreen(120.0, 28.0, 1.0, Color::hex(0xffffff)).unwrap();
    let mut on_dark = Renderer::offscreen(120.0, 28.0, 1.0, Color::hex(0x000000)).unwrap();
    for renderer in [&mut on_light, &mut on_dark] {
        renderer.draw(|frame| {
            let all = frame.bounds();
            frame.rect(all, Color::hex(0x000000));
            frame.text(
                Font::ui(14.0),
                (4.0, 20.0),
                "Handgloves",
                Color::hex(0xffffff),
                all,
            );
        });
    }
    assert_eq!(
        on_light.snapshot().unwrap().pixels,
        on_dark.snapshot().unwrap().pixels
    );

    // At 1× scale, dark ink on a light background and light ink on a dark background stay closely
    // balanced in total ink and solid (>80% covered) pixels in both grayscale and subpixel (#578).
    let weight_of = |bg: u32, fg: u32, antialias: TextAntialias| {
        let mut r = Renderer::offscreen(220.0, 24.0, 1.0, Color::hex(bg)).unwrap();
        r.set_text_antialias(antialias);
        r.draw(|frame| {
            frame.text(
                Font::mono(13.0),
                (4.0, 17.0),
                "\"copyFormatting\": none,",
                Color::hex(fg),
                frame.bounds(),
            );
        });
        let snap = r.snapshot().unwrap();
        let channel = |p: u32, s: u32| ((p >> s) & 0xff) as f32;
        let mut ink = 0.0f32;
        let mut solid = 0u32;
        for &p in &snap.pixels {
            let cov = [16, 8, 0]
                .into_iter()
                .filter_map(|s| {
                    let span = (channel(fg, s) - channel(bg, s)).abs();
                    (span > 16.0).then(|| (channel(p, s) - channel(bg, s)).abs() / span)
                })
                .sum::<f32>()
                / 3.0;
            ink += cov;
            if cov > 0.8 {
                solid += 1;
            }
        }
        (ink, solid)
    };
    for aa in [
        TextAntialias::Grayscale,
        TextAntialias::Subpixel(SubpixelOrder::Rgb),
    ] {
        let (dark_ink, dark_solid) = weight_of(0xfbfbfb, 0x7a1f6b, aa);
        let (light_ink, light_solid) = weight_of(0x1e1f24, 0xd0d0d0, aa);
        let ratio = light_ink / dark_ink;
        assert!(
            (0.90..=1.15).contains(&ratio),
            "{aa:?}: dark_ink={dark_ink:.1}/{dark_solid}, light_ink={light_ink:.1}/{light_solid}"
        );
        assert!(
            dark_solid * 10 >= light_solid * 7,
            "{aa:?}: dark_solid={dark_solid} too thin vs light_solid={light_solid}"
        );
    }
}

#[test]
fn emoji_are_rasterized_once_whatever_the_pen_position() {
    let mut renderer = Renderer::offscreen(200.0, 60.0, 1.0, Color::hex(0xffffff)).unwrap();
    // Skip without a color emoji font; fontconfig may substitute one lacking emoji.
    let has_emoji = (renderer.fonts.0.borrow_mut().fonts.emoji_face("😀"))
        .is_some_and(|(_, face)| face.glyph('😀') != 0);
    if !has_emoji {
        return;
    }
    let draw = |renderer: &mut Renderer, text: &str| {
        let before = renderer.fonts.0.borrow().cached();
        renderer.draw(|frame| {
            let all = frame.bounds();
            for step in 0..4 {
                let x = 10.0 + 40.0 * step as f32 + 0.25 * step as f32;
                frame.text(Font::ui(20.0), (x, 30.0), text, Color::hex(0x000000), all);
            }
        });
        renderer.fonts.0.borrow().cached() - before
    };
    // Letters cache per quarter pixel; emoji snap to whole pixels.
    assert_eq!(draw(&mut renderer, "a"), 4);
    assert_eq!(draw(&mut renderer, "😀"), 1);
    assert_eq!(draw(&mut renderer, "👍\u{1f3fd}"), 1);
}

/// No interface or fallback font of Windows has Hangul: it comes from the font named for its
/// blocks, in text of either kind and weight and in outlines.
#[cfg(windows)]
#[test]
fn hangul_shows_on_windows_in_text_and_outlines() {
    // Skip where the font is not installed.
    if !text::font_path::windows_fonts().join("malgun.ttf").is_file() {
        return;
    }
    let renderer = Renderer::offscreen(10.0, 10.0, 1.0, Color::hex(0)).unwrap();
    let fonts = &mut renderer.fonts.0.borrow_mut().fonts;
    // Syllables, compatibility jamo and conjoining jamo.
    for c in ['가', '힣', '\u{3131}', '\u{1100}'] {
        for kind in [crate::FontKind::Ui, crate::FontKind::Mono] {
            let regular = fonts.resolve(kind, false, c).1;
            // Bold is 3 hundreds above regular.
            let bold = fonts.resolve_weighted(kind, 3, false, c).1;
            assert!(regular != 0 && bold != 0, "{kind:?} {c}");
        }
    }
    let sans = [FontSpec::Generic(crate::GenericFamily::SansSerif)];
    let outlines = crate::OutlineFonts::new();
    assert!(outlines.glyph(crate::OutlineFont::new(&sans), '가').is_some());
}

/// Results for a size do not depend on which nearby size came first.
#[test]
fn nearby_sizes_measure_the_same_whatever_came_first() {
    let text = "Measure this sentence";
    let fresh = Renderer::offscreen(200.0, 40.0, 1.0, Color::hex(0)).unwrap();
    let alone = fresh.font_system().measure(Font::ui(14.2), text);
    let warmed = Renderer::offscreen(200.0, 40.0, 1.0, Color::hex(0)).unwrap();
    let _ = warmed.font_system().measure(Font::ui(14.0), text);
    assert_eq!(warmed.font_system().measure(Font::ui(14.2), text), alone);

    let draw = |renderer: &mut Renderer| {
        renderer.draw(|frame| {
            let all = frame.bounds();
            frame.text(Font::ui(14.2), (2.0, 20.0), text, Color::hex(0xffffff), all);
        });
        renderer.snapshot().unwrap().pixels.clone()
    };
    let mut first = Renderer::offscreen(200.0, 40.0, 1.0, Color::hex(0)).unwrap();
    let mut second = Renderer::offscreen(200.0, 40.0, 1.0, Color::hex(0)).unwrap();
    second.draw(|frame| {
        let all = frame.bounds();
        frame.text(Font::ui(14.0), (2.0, 20.0), text, Color::hex(0xffffff), all);
    });
    assert_eq!(draw(&mut first), draw(&mut second));
}

/// The weights of interface text, monospaced text and a stack are independent, fallback CJK
/// included; at equal weights the stack draws as monospaced text.
#[cfg(target_os = "macos")]
#[test]
fn each_kind_of_text_keeps_its_own_weight() {
    const TERMINAL: FontKind = FontKind::Custom(0);
    let sf = FontSpec::Path("/System/Library/Fonts/SFNSMono.ttf".into());
    let ink = |(ui, mono, terminal): (u16, u16, u16), kind: FontKind, c: char| {
        let mut set = fonts(&[], std::slice::from_ref(&sf));
        set.weights = FontWeights {
            ui: FontWeight(ui),
            mono: FontWeight(mono),
        };
        assert_eq!(
            set.add(FontStack::monospaced(Vec::new()).weight(FontWeight(terminal))),
            TERMINAL
        );
        ink_of(&set, kind, FontStyle::default(), c).0
    };
    let bolder = |bold: u32, regular: u32| bold as f32 > regular as f32 * 1.15;
    for c in ['H', '中'] {
        let regular = |kind| ink((400, 400, 400), kind, c);
        let (mono, ui, terminal) = (
            regular(FontKind::Mono),
            regular(FontKind::Ui),
            regular(TERMINAL),
        );
        assert_eq!(terminal, mono, "{c}");
        // Only the terminal is heavier.
        assert!(bolder(ink((400, 400, 700), TERMINAL, c), terminal), "{c}");
        assert_eq!(ink((400, 400, 700), FontKind::Mono, c), mono, "{c}");
        // Only monospaced text is heavier.
        assert!(bolder(ink((400, 700, 400), FontKind::Mono, c), mono), "{c}");
        assert_eq!(ink((400, 700, 400), FontKind::Ui, c), ui, "{c}");
        assert_eq!(ink((400, 700, 400), TERMINAL, c), terminal, "{c}");
        // Only interface text is heavier.
        assert!(bolder(ink((700, 400, 400), FontKind::Ui, c), ui), "{c}");
        assert_eq!(ink((700, 400, 400), FontKind::Mono, c), mono, "{c}");
        assert_eq!(ink((700, 400, 400), TERMINAL, c), terminal, "{c}");
    }
}

/// Replacing fonts takes effect at once and for every renderer sharing them.
#[test]
fn set_fonts_changes_shared_renderers_too() {
    let black = Color::hex(0);
    let mut first = Renderer::offscreen(80.0, 40.0, 1.0, black).unwrap();
    let mut second = Renderer::offscreen(80.0, 40.0, 1.0, black).unwrap();
    second.set_font_system(first.font_system().clone());
    let regular = second.font_system().measure(Font::ui(20.0), "Hello");
    let set = FontSet {
        weights: FontWeights::uniform(FontWeight::BLACK),
        ..FontSet::default()
    };
    first.set_fonts(&set).unwrap();
    let heavy = second.font_system().measure(Font::ui(20.0), "Hello");
    // Heavier glyphs are never narrower; widened ones are wider.
    assert!(heavy >= regular, "{regular} {heavy}");
    let ink = |renderer: &mut Renderer| {
        renderer.draw(|frame| {
            let all = frame.bounds();
            frame.text(
                Font::ui(20.0),
                (4.0, 28.0),
                "Hello",
                Color::hex(0xffffff),
                all,
            );
        });
        renderer.snapshot().unwrap().pixels.iter().map(|p| p & 0xff).sum::<u32>()
    };
    let heavier = ink(&mut second);
    first.set_fonts(&FontSet::default()).unwrap();
    assert!(
        heavier > ink(&mut second),
        "the default weight has less ink"
    );
}
