// 光学尺寸、切片与 OpenType 特性。

fn optical_cache() -> GlyphCache {
    static FONT: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let fonts = FontSet {
        ui: vec![crate::FontSpec::Bytes(
            FONT.get_or_init(crate::text::test_font::optical_font),
        )],
        ..FontSet::default()
    };
    GlyphCache::new(Fonts::load(&fonts).unwrap())
}

#[test]
fn optical_size_changes_advances_and_cached_word_shapes() {
    let mut cache = optical_cache();
    let kind = FontKind::Ui;
    let style = crate::text::FontStyle {
        step: 0,
        italic: false,
        tabular: false,
        spacing: 0,
    };
    for (size, width) in [
        (20.0, 10.0),
        (40.0, 28.0),
        (20.0, 10.0),
        (30.0, 16.5),
        (80.0, 56.0),
    ] {
        let measured = cache.measure(kind, style, size, "A");
        assert!(
            (measured - width).abs() < 0.01,
            "{size}px: {measured} != {width}"
        );
        let metrics = cache.metrics(kind, size);
        assert!(
            (metrics.cell - width).abs() < 0.01,
            "{size}px: {:?}",
            metrics.cell
        );
        let line = cache.line(kind, style, size, "AA", None);
        assert!(
            (line.width - 2.0 * width).abs() < 0.01,
            "{size}px: {:?}",
            line.width
        );
    }
}

#[test]
fn glyph_masks_at_the_same_pixel_size_keep_their_optical_sizes() {
    let mut cache = optical_cache();
    let slot = cache.fonts.primary(FontKind::Ui);
    let glyph = cache.fonts.face(slot).unwrap().glyph('A');
    let key = GlyphKey {
        slot,
        glyph,
        size: 160,
        subpixel: 0,
        oblique: false,
        widen: 0,
        squeeze: 0,
        fit: 0,
        dark: false,
        raster: Raster::Grayscale,
        hinted: false,
    };

    // The same 40 physical pixels at 2x, 1x, and 2x again.
    let gamma = std::array::from_fn(|i| i as u8);
    for (size, width) in [(20.0, 18), (40.0, 26), (20.0, 18)] {
        let mask = cache.get(key, 40.0, size, &gamma).unwrap();
        assert_eq!(mask.width, width, "logical size {size}");
    }
}

/// Asserts that `text` cut at each character adds up to the whole: each running sum of its
/// advances is where drawing up to there ends, and the rest drawn from there ends with it.
fn assert_cuts_add_up(fonts: &FontSet, text: &str) -> Vec<f32> {
    use crate::{Color, Font, Renderer};

    let font = Font::ui(20.0);
    let ink = Color::hex(0xffffff);
    let mut renderer = Renderer::offscreen_with(250.0, 40.0, 1.0, Color::hex(0), fonts).unwrap();
    let mut advances = Vec::new();
    renderer.draw(|frame| {
        let all = frame.bounds();
        let width = frame.measure(font, text);
        advances = frame.advances_in(font, text, 0..text.len());
        let mut sum = 0.0;
        for (i, (at, _)) in text.char_indices().enumerate() {
            let end = frame.text_in(font, (0.0, 30.0), text, 0..at, ink, all);
            assert!(
                (end - sum).abs() < 0.01,
                "{text:?} up to {at}: {end} vs {sum}"
            );
            let rest = frame.text_in(font, (end, 30.0), text, at..text.len(), ink, all);
            assert!(
                (rest - width).abs() < 0.01,
                "{text:?} from {at}: {rest} vs {width}"
            );
            sum += advances[i];
        }
    });
    advances
}

#[test]
fn ranges_cut_anywhere_add_up_to_the_whole_text() {
    use std::sync::OnceLock;

    use crate::FontSpec;
    use crate::text::test_font::font_with_kerning;

    static KERNED: OnceLock<Vec<u8>> = OnceLock::new();
    let kerned = KERNED.get_or_init(|| font_with_kerning("TestKerned", "AV", &[('A', 'V', -100)]));
    let font = |bytes: &'static [u8]| FontSet {
        ui: vec![FontSpec::Bytes(bytes)],
        ..FontSet::default()
    };
    // Kerned across a cut.
    assert_cuts_add_up(&font(kerned), "AVA");
    // Inter draws `->` as one arrow, which belongs to the range holding `-`.
    let inter = include_bytes!("../../../../../../../assets/fonts/Inter-Regular.ttf");
    assert_eq!(assert_cuts_add_up(&font(inter), "a->b")[2], 0.0);
    // Both opening quotes are blank on the left: the second loses its blank, which comes off the
    // first, as per-character layout of the same marks gives.
    let squeezed = assert_cuts_add_up(&contextual_fonts(), "他说““OK");
    assert_eq!(squeezed[..4], [20.0, 20.0, 10.0, 20.0]);
}

#[test]
fn the_gasp_table_tells_where_to_grid_fit() {
    let gasp = |version: u16, ranges: &[(u16, u16)]| -> Vec<u8> {
        let head = [version, ranges.len() as u16];
        let words = head.into_iter().chain(ranges.iter().flat_map(|&(max, flags)| [max, flags]));
        words.flat_map(u16::to_be_bytes).collect()
    };
    // As Microsoft YaHei: antialiased text grid-fitted up to 21 pixels per em, not above.
    let yahei = gasp(1, &[(8, 0x0e), (21, 0x07), (0xffff, 0x0b)]);
    let fits = |ppem| grid_fits_at(Some(&yahei), ppem);
    assert!(fits(12) && fits(21) && !fits(22) && !fits(40));
    // Version 0 tells only for the older font smoothing, which antialiased text then follows.
    assert!(!grid_fits_at(Some(&gasp(0, &[(0xffff, 0x02)])), 16));
    // Without a table, or with a short one, fonts are grid-fitted as before.
    assert!(grid_fits_at(None, 16) && grid_fits_at(Some(&[0, 1]), 16));
}

#[test]
fn open_type_features_substitute_cell_glyphs() {
    use crate::FontFeature;
    use crate::FontFeatures;
    use crate::FontSpec;
    use crate::text::test_font::font_with_substitution;

    let bytes: &'static [u8] = Box::leak(
        font_with_substitution(
            "TestFeatures",
            &[('a', 500, [0, 0, 500, 700]), ('b', 700, [0, 0, 700, 700])],
            b"ss01",
            'a',
            'b',
        )
        .into_boxed_slice(),
    );
    let features = FontFeatures {
        mono: vec![FontFeature::on(*b"ss01")],
        ..FontFeatures::default()
    };
    let set = FontSet {
        ui: vec![FontSpec::Bytes(bytes)],
        mono: vec![FontSpec::Bytes(bytes)],
        features,
        ..FontSet::default()
    };
    let mut cache = GlyphCache::new(Fonts::load(&set).expect("the test fonts load"));
    let style = FontStyle::default();
    let ui = cache.lookup_styled(FontKind::Ui, style, 20.0, 'a');
    let mono = cache.lookup_styled(FontKind::Mono, style, 20.0, 'a');
    assert_eq!((ui.slot, ui.glyph, ui.advance), (mono.slot, 1, 10.0));
    assert_eq!((mono.glyph, mono.advance), (2, 14.0));
    // Characters the feature does not replace keep their own glyph.
    let other = cache.lookup_styled(FontKind::Mono, style, 20.0, 'b');
    assert_eq!((other.glyph, other.advance), (2, 14.0));
}
