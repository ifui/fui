//! Tests of bidi and shaped lines.

use super::*;

use crate::{Color, Font, Renderer};

fn renderer() -> Renderer {
    Renderer::offscreen(200.0, 40.0, 1.0, Color::hex(0xffffff)).unwrap()
}

const FACE: Font = Font::ui(16.0);

/// A renderer with deterministic Latin, CJK, Arabic and Thai glyphs and kerning.
fn word_renderer(scale: f32) -> Renderer {
    use std::sync::OnceLock;

    use crate::text::test_font::font_with_kerning;
    use crate::{FontSet, FontSpec};

    /// The test face shared by all renderers.
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    let font = FontSpec::Bytes(BYTES.get_or_init(|| {
        font_with_kerning(
            "TestWordShaping",
            " AVa中文。好“”بก่า\u{301}",
            &[
                ('A', 'V', -100),
                ('A', ' ', -100),
                ('ب', ' ', -100),
                ('ก', ' ', -100),
            ],
        )
    }));
    let fonts = FontSet {
        ui: vec![font.clone()],
        mono: vec![font],
        ..FontSet::default()
    };
    Renderer::offscreen_with(400.0, 40.0, scale, Color::hex(0xffffff), &fonts).unwrap()
}

include!("tests/bidi_and_cache.rs");
include!("tests/word_shaping.rs");
