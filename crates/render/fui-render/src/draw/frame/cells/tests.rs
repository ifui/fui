//! Tests of drawing in cells: glyphs stay on their cells, and ligatures need one font.

use std::sync::OnceLock;

use crate::text::test_font::font_with_glyphs;

use crate::{CellSpan, Color, Font, FontSet, FontSpec, Rect, Renderer, Snapshot};

/// Returns the rendered snapshot after `paint` on a 120 × 40 black canvas at `scale`.
fn render(scale: f32, mono: &[FontSpec], paint: impl FnMut(&mut crate::Frame<'_>)) -> Snapshot {
    let fonts = FontSet {
        mono: mono.to_vec(),
        ..FontSet::default()
    };
    let mut renderer =
        Renderer::offscreen_with(120.0, 40.0, scale, Color::hex(0), &fonts).expect("system fonts");
    renderer.draw(paint);
    let image = renderer.snapshot().unwrap();
    Snapshot {
        pixels: image.pixels.clone(),
        width: image.width,
        height: image.height,
    }
}

/// Returns the physical x columns with ink in `image`.
fn columns_of(image: &Snapshot) -> Vec<usize> {
    let w = image.width as usize;
    (0..w)
        .filter(|&x| (0..image.height as usize).any(|y| image.pixels[y * w + x] & 0xff > 0))
        .collect()
}

/// Returns the physical y rows with ink in `image`.
fn rows_of(image: &Snapshot) -> Vec<usize> {
    let w = image.width as usize;
    (0..image.height as usize)
        .filter(|&y| (0..w).any(|x| image.pixels[y * w + x] & 0xff > 0))
        .collect()
}

/// Returns the columns with ink after `paint`, on a 120 × 40 black canvas.
fn inked(mono: &[FontSpec], paint: impl FnMut(&mut crate::Frame<'_>)) -> Vec<usize> {
    columns_of(&render(1.0, mono, paint))
}

/// Monospaced test font where ASCII takes one cell (500 units) and ambiguous symbols take two.
fn wide_mono_font() -> FontSpec {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    let bytes = BYTES.get_or_init(|| {
        font_with_glyphs(
            "TestWideMono",
            &[
                ('0', 500, [100, 0, 400, 700]),
                ('[', 500, [150, 0, 350, 700]),
                ('_', 500, [0, -100, 500, 0]),
                ('a', 500, [50, 0, 450, 500]),
                // A letter a little wider than a cell, as proportional fonts have.
                ('m', 600, [20, 0, 580, 500]),
                // The same shape enclosed, which is scaled down: a narrowed circle is an oval.
                ('①', 600, [20, 0, 580, 500]),
                ('─', 500, [0, 300, 500, 400]),
                // A dash as long as two cells, which a one-cell dash is scaled down from.
                ('—', 1000, [0, 300, 1000, 400]),
                ('中', 1000, [100, 0, 900, 750]),
                // Two-cell advance with narrow ink that spills past cell 0 unless shifted.
                ('±', 1000, [300, 100, 700, 600]),
                ('“', 1000, [600, 400, 900, 700]),
                // Two-cell advance with ink wider than one cell, resting on the baseline (y = 0).
                ('W', 1000, [0, 0, 1000, 700]),
                ('★', 1000, [100, 0, 900, 700]),
                // Two-cell joining glyphs whose ink reaches the right edge of the advance.
                ('┌', 1000, [450, 0, 1000, 400]),
                ('━', 1000, [0, 300, 1000, 400]),
                ('█', 1000, [0, 0, 1000, 700]),
                ('\u{e0b0}', 1000, [0, 0, 1000, 700]),
                // Wide symbol with negative left bearing (ink width 800 <= 2 cells, spills left).
                ('◆', 800, [-100, 0, 700, 700]),
                // Overwide symbol exceeding two cells (1400 > 1000).
                ('❖', 1400, [0, 0, 1400, 700]),
            ],
        )
    });
    FontSpec::Bytes(bytes.as_slice())
}

/// Renders `c` in `wide_mono_font()` with `cell_char` at `(x, 30.0)`.
fn render_wide_cell(scale: f32, font: Font, x: f32, cells: usize, c: char) -> Snapshot {
    render(scale, &[wide_mono_font()], |frame| {
        let all = frame.bounds();
        let cell = frame.metrics(font).cell;
        frame.cell_char(font, (x, 30.0), cell, cells, c, Color::hex(0xffffff), all);
    })
}

/// Asserts that `image` has ink strictly inside `x0..x1` and centered there.
fn assert_centered(image: &Snapshot, x0: usize, x1: usize, label: &str) {
    let cols = columns_of(image);
    let (&left, &right) = (cols.first().expect("ink"), cols.last().expect("ink"));
    assert!(
        left >= x0 && right < x1,
        "{label}: {left}..={right} outside {x0}..{x1}"
    );
    let middle = (left + right) as f32 / 2.0;
    let center = (x0 + x1 - 1) as f32 / 2.0;
    assert!(
        (middle - center).abs() <= 1.0,
        "{label}: middle {middle} vs center {center}"
    );
}

include!("tests/ligatures_and_runs.rs");
include!("tests/fit_and_scale.rs");
