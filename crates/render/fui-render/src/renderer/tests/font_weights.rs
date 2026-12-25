// 字重、伪粗体、斜体与字宽。

#[test]
fn bold_is_heavier_and_not_narrower() {
    // Both the Latin UI font and the CJK fallback get heavier; Latin also gets wider.
    for c in ['H', '中'] {
        let ink = |bold: bool| {
            let mut renderer = Renderer::offscreen(60.0, 40.0, 1.0, Color::hex(0x000000)).unwrap();
            let mut advance = 0.0;
            renderer.draw(|frame| {
                let all = frame.bounds();
                let style = FontStyle {
                    step: if bold { 3 } else { 0 },
                    italic: false,
                    tabular: false,
                    spacing: 0,
                };
                advance = frame.advance(
                    Font {
                        weight: FontWeight((400 + i16::from(style.step) * 100) as u16),
                        italic: style.italic,
                        ..Font::ui(30.0)
                    },
                    c,
                );
                let text = c.to_string();
                frame.text(
                    Font {
                        weight: FontWeight((400 + i16::from(style.step) * 100) as u16),
                        italic: style.italic,
                        ..Font::ui(30.0)
                    },
                    (5.0, 32.0),
                    &text,
                    Color::hex(0xffffff),
                    all,
                );
            });
            let image = renderer.snapshot().unwrap();
            let sum: u32 = image.pixels.iter().map(|p| p & 0xff).sum();
            (sum, advance)
        };
        let (regular, regular_advance) = ink(false);
        let (bold, bold_advance) = ink(true);
        assert!(
            bold as f32 > regular as f32 * 1.15,
            "{c}：{regular} → {bold}"
        );
        assert!(bold_advance >= regular_advance, "{c}");
        if c.is_ascii() {
            assert!(bold_advance > regular_advance, "{c}");
        }
    }
}

/// Includes composite glyphs such as `i` and `j`. `JetBrains Mono` is checked only if installed.
#[test]
fn faux_bold_thickens_every_letter() {
    let black = Color::hex(0x000000);
    let check = |ui: &[FontSpec]| {
        for c in ('a'..='z').chain('A'..='Z').chain('0'..='9') {
            let ink = |bold: bool| {
                let mut renderer =
                    Renderer::offscreen_with(60.0, 50.0, 2.0, black, &fonts(ui, &[])).unwrap();
                renderer.draw(|frame| {
                    let all = frame.bounds();
                    let style = FontStyle {
                        step: if bold { 3 } else { 0 },
                        italic: false,
                        tabular: false,
                        spacing: 0,
                    };
                    let text = c.to_string();
                    let white = Color::hex(0xffffff);
                    frame.text(
                        Font {
                            weight: FontWeight((400 + i16::from(style.step) * 100) as u16),
                            italic: style.italic,
                            ..Font::ui(30.0)
                        },
                        (5.0, 35.0),
                        &text,
                        white,
                        all,
                    );
                });
                let image = renderer.snapshot().unwrap();
                image.pixels.iter().map(|p| p & 0xff).sum::<u32>()
            };
            let (regular, bold) = (ink(false), ink(true));
            assert!(
                bold as f32 > regular as f32 * 1.1,
                "{ui:?} {c}：{regular} → {bold}"
            );
        }
    };
    check(&[]);
    let jetbrains = FontSpec::Name("JetBrains Mono".into());
    if jetbrains.resolve().is_some() {
        check(std::slice::from_ref(&jetbrains));
    }
}

#[test]
#[cfg(target_os = "macos")]
fn fonts_without_italics_are_slanted_to_the_right() {
    let monaco = "/System/Library/Fonts/Monaco.ttf";
    let (top, bottom) = lean(monaco, false, '|');
    assert!(
        (top - bottom).abs() < 0.5,
        "upright is vertical: {top} {bottom}"
    );
    let (top, bottom) = lean(monaco, true, '|');
    assert!(top > bottom + 1.0, "italic slants right: {top} {bottom}");
    // CJK from the fallback font slants too.
    let (upright_top, upright_bottom) = lean(monaco, false, '中');
    let (top, bottom) = lean(monaco, true, '中');
    assert!(
        top - bottom > upright_top - upright_bottom + 1.0,
        "Chinese slants right too: {top} {bottom}"
    );
}

/// A font that cannot get heavier is widened: more ink, and the advance grows by the widening.
#[cfg(target_os = "macos")]
#[test]
fn faux_bold_is_heavier_and_wider() {
    let monaco = fonts(
        &[FontSpec::Path("/System/Library/Fonts/Monaco.ttf".into())],
        &[],
    );
    let bold = FontStyle {
        step: 3,
        italic: false,
        tabular: false,
        spacing: 0,
    };
    let (regular, regular_advance) = ink_of(&monaco, FontKind::Ui, FontStyle::default(), 'H');
    let (heavy, heavy_advance) = ink_of(&monaco, FontKind::Ui, bold, 'H');
    assert!(heavy as f32 > regular as f32 * 1.15, "{regular} → {heavy}");
    let widened = heavy_advance - regular_advance;
    assert!(
        (widened - 30.0 * text::BOLD_RATIO).abs() < 1e-3,
        "{widened}"
    );
}

/// Every weight step is its own weight: ink grows from thin to black on a font with a weight
/// axis, and on one without, where widened strokes stand in.
#[cfg(target_os = "macos")]
#[test]
fn ink_grows_with_each_weight() {
    for path in [
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/Monaco.ttf",
    ] {
        let set = fonts(&[FontSpec::Path(path.into())], &[]);
        let ink = |step: i8| {
            let style = FontStyle {
                step,
                italic: false,
                tabular: false,
                spacing: 0,
            };
            ink_of(&set, FontKind::Ui, style, 'H').0
        };
        let (regular, medium, bold, black) = (ink(0), ink(1), ink(3), ink(5));
        assert!(regular < medium && medium < bold && bold < black, "{path}");
        // Strokes are never thinned: a font without lighter weights stays as it is.
        assert!(ink(-3) <= regular, "{path}");
    }
}

/// Fonts given as bytes take another weight from the others given so, and widen for the rest.
#[test]
fn built_in_fonts_reach_other_weights() {
    const INTER: &[u8] = include_bytes!("../../../../../../assets/fonts/Inter-Regular.ttf");
    const SEMIBOLD: &[u8] = include_bytes!("../../../../../../assets/fonts/Inter-SemiBold.ttf");
    let set = fonts(&[FontSpec::Bytes(INTER), FontSpec::Bytes(SEMIBOLD)], &[]);
    let renderer = Renderer::offscreen_with(40.0, 40.0, 1.0, Color::hex(0), &set).unwrap();
    let width =
        |weight: FontWeight| renderer.font_system().measure(Font::ui(30.0).weight(weight), "H");
    let regular = width(FontWeight::NORMAL);
    // Semibold is the other font: its own advance, nothing added.
    let semibold = width(FontWeight::SEMIBOLD);
    assert!(semibold > regular, "{regular} {semibold}");
    // No font lies at medium: the regular one, a hundred units wider.
    let medium = width(FontWeight::MEDIUM) - regular;
    assert!(
        (medium - 30.0 * text::BOLD_RATIO / 3.0).abs() < 1e-3,
        "{medium}"
    );
    // Nothing is lighter than regular.
    assert_eq!(width(FontWeight::LIGHT), regular);
    // Weights are rounded to a hundred.
    assert_eq!(width(FontWeight(640)), semibold);
}

/// Monospaced italics without an italic face slant the upright glyphs, fallback CJK included.
#[cfg(target_os = "macos")]
#[test]
fn monospaced_italics_slant_without_an_italic_face() {
    let monaco = fonts(
        &[],
        &[FontSpec::Path("/System/Library/Fonts/Monaco.ttf".into())],
    );
    let lean = |italic: bool, c: char| {
        let black = Color::hex(0x000000);
        let mut renderer = Renderer::offscreen_with(40.0, 40.0, 1.0, black, &monaco).unwrap();
        renderer.draw(|frame| {
            let (all, white) = (frame.bounds(), Color::hex(0xffffff));
            let style = FontStyle {
                step: 0,
                italic,
                tabular: false,
                spacing: 0,
            };
            let at = (5.0, 32.0);
            frame.cell_char(
                Font {
                    weight: FontWeight((400 + i16::from(style.step) * 100) as u16),
                    italic: style.italic,
                    ..Font::mono(30.0)
                },
                at,
                30.0,
                1,
                c,
                white,
                all,
            );
        });
        let image = renderer.snapshot().unwrap();
        let w = image.width as usize;
        let mean_x = |rows: std::ops::Range<usize>| {
            let (mut sum, mut n) = (0.0, 0.0);
            for y in rows {
                for x in 0..w {
                    let ink = (image.pixels[y * w + x] & 0xff) as f32;
                    sum += ink * x as f32;
                    n += ink;
                }
            }
            sum / n
        };
        (mean_x(6..18), mean_x(18..30))
    };
    let (top, bottom) = lean(false, '|');
    assert!(
        (top - bottom).abs() < 0.5,
        "upright is vertical: {top} {bottom}"
    );
    let (top, bottom) = lean(true, '|');
    assert!(top > bottom + 1.0, "italic slants right: {top} {bottom}");
    let (upright_top, upright_bottom) = lean(false, '中');
    let (top, bottom) = lean(true, '中');
    assert!(
        top - bottom > upright_top - upright_bottom + 1.0,
        "Chinese slants right too: {top} {bottom}"
    );
}

/// The weight applies to fonts with an axis, without one and with system outlines, keeping
/// advances; an axis or named instances also make text lighter.
#[cfg(target_os = "macos")]
#[test]
fn font_weight_changes_the_ink_of_every_kind_of_font() {
    let sf = FontSpec::Path("/System/Library/Fonts/SFNSMono.ttf".into());
    let monaco = FontSpec::Path("/System/Library/Fonts/Monaco.ttf".into());
    let ink = |spec: &FontSpec, weight: u16, c: char| {
        let mut set = fonts(&[], std::slice::from_ref(spec));
        set.weights = FontWeights::uniform(FontWeight(weight));
        let mut renderer = Renderer::offscreen(60.0, 40.0, 1.0, Color::hex(0)).unwrap();
        renderer.set_fonts(&set).unwrap();
        let mut advance = 0.0;
        renderer.draw(|frame| {
            let all = frame.bounds();
            let text = c.to_string();
            let white = Color::hex(0xffffff);
            advance = frame.text(Font::mono(30.0), (5.0, 32.0), &text, white, all);
        });
        let image = renderer.snapshot().unwrap();
        let sum: u32 = image.pixels.iter().map(|p| p & 0xff).sum();
        (sum, advance)
    };
    // Chinese falls on PingFang, outlined by the system, which takes named instances.
    for (spec, c, thinner) in [(&sf, 'H', true), (&monaco, 'H', false), (&sf, '中', true)] {
        let (regular, width) = ink(spec, 400, c);
        let (bold, bold_width) = ink(spec, 700, c);
        let (light, light_width) = ink(spec, 300, c);
        assert!(
            bold as f32 > regular as f32 * 1.15,
            "{c}：{regular} → {bold}"
        );
        assert_eq!((bold_width, light_width), (width, width), "{c}");
        if thinner {
            assert!(
                (light as f32) < regular as f32 * 0.95,
                "{c}：{regular} → {light}"
            );
        } else {
            assert_eq!(light, regular, "{c}");
        }
    }
}
