//! Tests of `glyphs`, with a glyph count helper for cache reuse tests.

use super::*;

use crate::FontSet;

impl GlyphCache {
    pub(crate) fn cached(&self) -> usize {
        self.glyphs.len()
    }
}

fn contextual_fonts() -> FontSet {
    use std::sync::OnceLock;

    use crate::FontSpec;
    use crate::text::test_font::font_with_glyphs;

    const MARKS: &str = "‘’“”–—―‥…·‧※†‡•‰′″‵‾‐‖¡¿§¶․";
    static LATIN: OnceLock<Vec<u8>> = OnceLock::new();
    static CJK: OnceLock<Vec<u8>> = OnceLock::new();
    let latin = LATIN.get_or_init(|| {
        let glyphs: Vec<_> = (' '..='~')
            .chain(MARKS.chars())
            .chain("±≤★×".chars())
            .map(|c| (c, 500, [0, 0, 500, 700]))
            .collect();
        font_with_glyphs("TestContextLatin", &glyphs)
    });
    let cjk = CJK.get_or_init(|| {
        let glyphs: Vec<_> = "处不好仅你使用编写他说就走了中文的马丁路德01 ±≤★×。Ａ・ー￩"
            .chars()
            .chain(MARKS.chars())
            .map(|c| {
                let ink = match c {
                    '。' => [100, 0, 400, 300],
                    '“' => [600, 400, 900, 700],
                    '”' => [100, 400, 400, 700],
                    _ => [0, 0, 1000, 700],
                };
                (c, 1000, ink)
            })
            .collect();
        font_with_glyphs("TestContextCJK", &glyphs)
    });
    FontSet {
        ui: vec![FontSpec::Bytes(latin), FontSpec::Bytes(cjk)],
        mono: vec![FontSpec::Bytes(latin)],
        ..FontSet::default()
    }
}

fn check_run(text: &str, expected: &[f32]) {
    use crate::{Color, Font, Renderer};

    let font = Font::ui(20.0);
    let chars: Vec<_> = text.chars().collect();
    for scale in [1.0, 2.0] {
        let mut renderer =
            Renderer::offscreen_with(250.0, 40.0, scale, Color::hex(0), &contextual_fonts())
                .unwrap();
        renderer.draw(|frame| {
            let all = frame.bounds();
            let width = frame.measure(font, text);
            let advances = frame.advances(font, &chars);
            let pen = frame.text(font, (10.0, 30.0), text, Color::hex(0xffffff), all);
            let sum: f32 = advances.iter().sum();
            assert!(
                (width - sum).abs() < 0.01,
                "{text:?} at {scale}: {width} vs {sum}"
            );
            assert!(
                (width + 10.0 - pen).abs() < 0.01,
                "{text:?} at {scale}: pen {pen}"
            );
            assert_eq!(advances.len(), expected.len(), "{text:?} at {scale}");
            assert!(
                advances.iter().zip(expected).all(|(actual, want)| (actual - want).abs() < 0.01),
                "{text:?} at {scale}: {advances:?}, expected {expected:?}"
            );
            assert!((frame.advance(font, '—') - 10.0).abs() < 0.01);
        });
    }
}

fn check_contextual_marks(text: &str, expected: &[f32]) {
    use crate::text::line::is_complex;
    use crate::{Color, Font, Renderer};

    let font = Font::ui(20.0);
    let digits: String =
        text.chars().map(|c| if c.is_ascii_alphabetic() { '1' } else { c }).collect();
    let shaped = format!("a\n{text}");
    assert!(!is_complex(&digits), "{digits:?}");
    assert!(is_complex(&shaped), "{shaped:?}");
    for scale in [1.0, 2.0] {
        let mut renderer =
            Renderer::offscreen_with(400.0, 40.0, scale, Color::hex(0), &contextual_fonts())
                .unwrap();
        for run in [text, &digits, &shaped] {
            renderer.draw(|frame| {
                let all = frame.bounds();
                let width = frame.measure(font, run);
                let chars: Vec<_> = run.chars().collect();
                let advances = frame.advances(font, &chars);
                let pen = frame.text(font, (10.0, 30.0), run, Color::hex(0xffffff), all);
                assert!(
                    (width - advances.iter().sum::<f32>()).abs() < 0.01,
                    "{run:?}"
                );
                assert!((width + 10.0 - pen).abs() < 0.01, "{run:?}");
                let marks: Vec<_> = chars
                    .into_iter()
                    .zip(advances)
                    .filter_map(|(c, width)| contextual(c).then_some(width))
                    .collect();
                assert_eq!(marks.len(), expected.len(), "{run:?} at {scale}");
                assert!(
                    marks.iter().zip(expected).all(|(actual, want)| (actual - want).abs() < 0.01),
                    "{run:?} at {scale}: {marks:?}, expected {expected:?}"
                );
            });
            renderer.invalidate();
        }
    }
}

include!("tests/shaping_and_cache.rs");
include!("tests/contextual.rs");
include!("tests/optical_and_ranges.rs");
