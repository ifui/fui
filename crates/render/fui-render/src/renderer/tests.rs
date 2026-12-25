//! Tests of `Renderer`.

use std::path::PathBuf;

use super::*;

use crate::text::{self, FontStyle};

use crate::{Capture, ColorStop, FillRule, FontSpec, FontWeight, FontWeights, GradientShape};

use crate::{DesktopAntialias, DesktopTextSettings};

#[cfg(target_os = "macos")]
use crate::{FontKind, FontStack};

use crate::{LineCap, Path, Stroke};

use crate::{StrokeStyle, SubpixelOrder};

/// Returns the default fonts with `ui` and `mono` set.
fn fonts(ui: &[FontSpec], mono: &[FontSpec]) -> FontSet {
    FontSet {
        ui: ui.to_vec(),
        mono: mono.to_vec(),
        ..FontSet::default()
    }
}

/// Draws `c` in `font` and returns the mean ink x of its upper and lower halves.
#[cfg(target_os = "macos")]
fn lean(font: &str, italic: bool, c: char) -> (f32, f32) {
    let spec = FontSpec::Path(font.into());
    let black = Color::hex(0x000000);
    let mono = std::slice::from_ref(&spec);
    let mut renderer = Renderer::offscreen_with(40.0, 40.0, 1.0, black, &fonts(&[], mono)).unwrap();
    renderer.draw(|frame| {
        let all = frame.bounds();
        let style = FontStyle {
            step: 0,
            italic,
            tabular: false,
            spacing: 0,
        };
        let text = c.to_string();
        frame.text(
            Font {
                weight: FontWeight((400 + i16::from(style.step) * 100) as u16),
                italic: style.italic,
                ..Font::mono(30.0)
            },
            (5.0, 32.0),
            &text,
            Color::hex(0xffffff),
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
}

/// A hinted monospaced font of this platform, if present.
fn hinted_font() -> Option<FontSpec> {
    let path = if cfg!(target_os = "macos") {
        PathBuf::from("/System/Library/Fonts/Supplemental/Andale Mono.ttf")
    } else if cfg!(windows) {
        text::font_path::windows_fonts().join("consola.ttf")
    } else {
        PathBuf::from("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf")
    };
    path.is_file().then_some(FontSpec::Path(path))
}

/// Draws `c` with `fonts` at 30 logical pixels and returns its total ink and advance.
#[cfg(target_os = "macos")]
fn ink_of(fonts: &FontSet, kind: FontKind, style: FontStyle, c: char) -> (u32, f32) {
    let black = Color::hex(0x000000);
    let mut renderer = Renderer::offscreen_with(60.0, 40.0, 1.0, black, fonts).unwrap();
    let mut advance = 0.0;
    renderer.draw(|frame| {
        let all = frame.bounds();
        let text = c.to_string();
        let white = Color::hex(0xffffff);
        advance = frame.text(
            Font {
                weight: FontWeight((400 + i16::from(style.step) * 100) as u16),
                italic: style.italic,
                ..Font::new(kind, 30.0)
            },
            (5.0, 32.0),
            &text,
            white,
            all,
        ) - 5.0;
    });
    let image = renderer.snapshot().unwrap();
    (image.pixels.iter().map(|p| p & 0xff).sum(), advance)
}

include!("tests/paint_and_clip.rs");
include!("tests/font_weights.rs");
include!("tests/text_and_fonts.rs");
include!("tests/glyph_rendering.rs");
include!("tests/redraw.rs");
