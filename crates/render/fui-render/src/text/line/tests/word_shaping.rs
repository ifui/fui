// 字距、制表符与词整形。

#[test]
fn tracking_moves_the_drawn_glyphs_and_caret_edges_together() {
    let mut renderer = word_renderer(1.0);
    let fonts = renderer.font_system().clone();
    let font = Font::ui(20.0);
    let tracked = font.letter_spacing(3.0);
    let regular = fonts.measure(font, "AV");
    assert_eq!(fonts.measure(tracked, "AV"), regular + 3.0);
    let tight = font.letter_spacing(-2.0);
    assert_eq!(fonts.measure(tight, "AV"), regular - 2.0);
    let first = fonts.measure(font, "A");
    assert_eq!(fonts.measure(tracked, "A"), first);
    for text in ["中文", "A\u{301}V", "A👩‍💻"] {
        let width = fonts.measure(font, text);
        assert_eq!(fonts.measure(tracked, text), width + 3.0, "{text}");
    }
    assert_eq!(fonts.measure(tracked, "بب"), fonts.measure(font, "بب"));

    let edge = fonts.measure(font, "V") + 3.0;
    assert_eq!(fonts.caret_x(tracked, "VV", Direction::Ltr, 1), edge);
    let black = Color::hex(0);
    renderer.draw(|frame| {
        frame.text(tracked, (5.0, 27.0), "VV", black, frame.bounds());
    });
    let tracked_pixels = renderer.snapshot().unwrap().pixels.clone();
    renderer.draw(|frame| {
        frame.text(font, (5.0, 27.0), "V", black, frame.bounds());
        frame.text(font, (5.0 + edge, 27.0), "V", black, frame.bounds());
    });
    assert!(renderer.snapshot().unwrap().pixels == tracked_pixels);
}

/// Only text with letters is shaped: it has to be as wide as text that is not.
#[test]
fn a_character_is_as_wide_shaped_as_alone_in_a_font_with_tracking() {
    use std::sync::OnceLock;

    use crate::text::test_font::tracked_font;
    use crate::{FontSet, FontSpec};

    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    let font = FontSpec::Bytes(BYTES.get_or_init(|| tracked_font("TestTracking", " a中")));
    let fonts = FontSet {
        ui: vec![font],
        ..FontSet::default()
    };
    let r = Renderer::offscreen_with(100.0, 40.0, 1.0, Color::hex(0xffffff), &fonts).unwrap();
    let measure = |s| r.font_system().measure(Font::ui(20.0), s);
    assert_eq!(
        (measure("中"), measure("中a"), measure("a")),
        (10.0, 20.0, 10.0)
    );
}

/// A letter elsewhere in the line must not move a number, by kerning, or a symbol, by drawing it
/// in the font of the one before.
#[test]
fn numbers_and_symbols_are_as_wide_in_a_line_with_letters_as_alone() {
    use std::sync::OnceLock;

    use crate::text::test_font::{font_with_glyphs, font_with_kerning};
    use crate::{FontSet, FontSpec};

    static FIRST: OnceLock<Vec<u8>> = OnceLock::new();
    static FALLBACK: OnceLock<Vec<u8>> = OnceLock::new();
    let first = FIRST.get_or_init(|| font_with_kerning("TestFirst", " a17é─", &[('1', '7', -100)]));
    let wide = [0, 0, 900, 700];
    let fallback = FALLBACK.get_or_init(|| {
        let glyphs = [' ', '┌', '─', 'б', '1', '7'].map(|c| (c, 1000, wide));
        font_with_glyphs("TestFallback", &glyphs)
    });
    let fonts = FontSet {
        ui: vec![FontSpec::Bytes(first), FontSpec::Bytes(fallback)],
        ..FontSet::default()
    };
    let r = Renderer::offscreen_with(100.0, 40.0, 1.0, Color::hex(0xffffff), &fonts).unwrap();
    let measure = |s: &str| r.font_system().measure(Font::ui(20.0), s);
    for sample in ["17", "┌─"] {
        for letters in [" a", " é"] {
            let joined = measure(&format!("{sample}{letters}")) - measure(letters);
            assert_eq!(joined, measure(sample), "{sample}{letters}");
        }
    }
    // After a letter only the fallback has, a number stays in the first font.
    assert_eq!(measure("б 17") - measure("б "), measure("17"));
}

#[test]
fn a_tab_reaches_the_next_stop_four_digits_apart() {
    let renderer = word_renderer(1.0);
    let fonts = renderer.font_system();
    let face = Font::ui(20.0);
    let (digit, a) = (fonts.measure(face, "0"), fonts.measure(face, "a"));
    let stop = 4.0 * digit;
    assert_eq!(fonts.measure(face, "\t"), stop);
    assert_eq!(fonts.measure(face, "a\t"), stop);
    assert_eq!(fonts.measure(face, "aaaaa\t"), 2.0 * stop);
    assert_eq!(fonts.measure(face, "\t\ta"), 2.0 * stop + a);
    assert_eq!(fonts.caret_x(face, "a\ta", Direction::Ltr, 2), stop);
}

/// Keeps kerning inside a word and gives an ASCII space its own advance.
#[test]
fn word_shaping_stops_kerning_at_spaces() {
    let renderer = word_renderer(1.0);
    let fonts = renderer.font_system();
    let font = Font::ui(20.0);
    let measure = |s| fonts.measure(font, s);
    assert_eq!(measure("AV"), 18.0);
    assert_eq!(measure("A V"), 30.0);
    assert_eq!(measure("AV AV"), 46.0);
    assert_eq!(fonts.caret_x(font, "AV AV", Direction::Ltr, 3), 28.0);
    assert_eq!(fonts.index_at(font, "AV AV", Direction::Ltr, 28.0), 3);
    let mut spans = Vec::new();
    fonts.selection_spans(font, "AV AV", Direction::Ltr, 3..5, |a, b| {
        spans.push((a, b))
    });
    assert_eq!(spans, [(28.0, 46.0)]);
}

/// Measurement, individual advances and drawing use the same word positions at either scale.
#[test]
fn word_shaping_agrees_with_drawing_and_advances() {
    for scale in [1.0, 2.0] {
        let mut renderer = word_renderer(scale);
        let font = Font::ui(20.0);
        for text in ["AV a V AV ".repeat(256), "AV 中文。 a 文“好” ".repeat(256)] {
            let chars: Vec<_> = text.chars().collect();
            renderer.draw(|frame| {
                let width = frame.measure(font, &text);
                let sum = frame.advances(font, &chars).iter().sum::<f32>();
                let pen = frame.text(font, (10.0, 30.0), &text, Color::hex(0), frame.bounds());
                assert!((width - sum).abs() < 0.01, "{scale}: {width} vs {sum}");
                assert!(
                    (width + 10.0 - pen).abs() < 0.01,
                    "{scale}: {width} vs {pen}"
                );
            });
        }
    }
}

/// Reordered words at a second size reuse the same cache entries.
#[test]
fn word_shaping_reuses_entries_across_lines_and_sizes() {
    let renderer = word_renderer(1.0);
    let mut cache = renderer.fonts.0.borrow_mut();
    let style = FontStyle::default();
    let first = cache.line(FontKind::Ui, style, 20.0, "AV a V", None);
    let words = cache.lines.words.0.len();
    assert_eq!(words, 4);
    let second = cache.line(FontKind::Ui, style, 40.0, "V AV a", None);
    assert_eq!(cache.lines.words.0.len(), words);
    assert_eq!(second.width, first.width * 2.0);
}

/// Arabic, Thai and marked Latin preserve their whole-piece shape and bypass the word cache.
#[test]
fn word_shaping_preserves_context_sensitive_pieces() {
    let renderer = word_renderer(1.0);
    let mut cache = renderer.fonts.0.borrow_mut();
    let kind = FontKind::Ui;
    let style = FontStyle::default();
    for (text, script, dir) in [
        ("بب بب", Script::ARABIC, Direction::Rtl),
        ("ก่าก ก่าก", Script::THAI, Direction::Ltr),
        ("A\u{301} V", Script::LATIN, Direction::Ltr),
    ] {
        let actual = cache.line(kind, style, 20.0, text, Some(dir));
        let mut expected = Placement {
            digit: 0.0,
            text,
            context: PunctuationContext::new(text),
            start: 0,
            size: 20.0,
            pen: 0.0,
            prev: None,
            decisions: Vec::new(),
            line: ShapedLine::default(),
        };
        let pieces = cache.pieces((kind, style), &mut expected, 0..text.len());
        let [
            Piece {
                slot,
                script: found_script,
                ..
            },
        ] = pieces.as_slice()
        else {
            panic!("expected one font piece for {text:?}");
        };
        assert_eq!(*found_script, script);
        let rtl = dir.is_rtl();
        let mut reference = Shaper::default();
        let face = cache.fonts.face(*slot).unwrap();
        let settings = Settings {
            slot: *slot,
            optical: face.optical_size(20.0),
            script,
            rtl,
            ligatures: true,
            tabular: false,
            kerning: true,
            features: 0,
        };
        let whole = shape_clusters(&mut reference, face, settings, &[], 20.0, text);
        cache.place_clusters(&mut expected, &whole, (0, *slot, rtl), (1.0, 0.0));
        assert_eq!(actual.width, expected.pen, "{text:?}");
        assert_eq!(actual.glyphs, expected.line.glyphs, "{text:?}");
        assert_eq!(actual.clusters, expected.line.clusters, "{text:?}");
    }
    assert_eq!(cache.lines.words.0.len(), 0);
}

#[test]
fn hit_testing_a_shaped_line_keeps_graphemes_whole_and_splits_ligatures() {
    // One cluster 10 wide, as a font shapes a mark, an emoji sequence or a ligature.
    let line = |text: &str, rtl: bool| ShapedLine {
        clusters: vec![LineCluster {
            range: 0..text.len() as u32,
            x: 0.0,
            w: 10.0,
            rtl,
            pen: 0.0,
            glyph: 0,
        }],
        width: 10.0,
        dir: if rtl { Direction::Rtl } else { Direction::Ltr },
        rtl,
        ..ShapedLine::default()
    };
    // A ligature of graphemes splits between them, either way, where its caret is drawn.
    for (text, rtl) in [("fi\u{301}", false), ("\u{644}\u{627}", true)] {
        let ligature = line(text, rtl);
        let middle = text.grapheme_indices(true).nth(1).unwrap().0;
        let (start, end) = if rtl { (9.0, 1.0) } else { (1.0, 9.0) };
        let hits = [start, 5.0, end].map(|x| ligature.index_at(text, x));
        assert_eq!(hits, [0, middle, text.len()], "{text:?}");
        assert!(
            (ligature.caret_x(text, middle) - 5.0).abs() < 0.01,
            "{text:?}"
        );
    }
    // Text shaped by a real font is hit on grapheme boundaries only, never inside a letter with a
    // combining accent or a family emoji.
    let renderer = renderer();
    let fonts = renderer.font_system();
    for text in [
        "cafe\u{301}",
        "a \u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467} b",
    ] {
        let bounds: Vec<usize> =
            (text.grapheme_indices(true).map(|(i, _)| i)).chain([text.len()]).collect();
        let width = fonts.measure(FACE, text);
        for step in 0..=(width * 2.0) as usize {
            let hit = fonts.index_at(FACE, text, Direction::Ltr, step as f32 / 2.0);
            assert!(bounds.contains(&hit), "{text:?} at {hit}");
        }
    }
}
