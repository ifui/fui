// 连字与连续运行的单元格绘制。

#[test]
fn ligatures_need_one_font_for_the_whole_run() {
    let mut renderer = Renderer::offscreen(60.0, 30.0, 1.0, Color::hex(0)).unwrap();
    renderer.draw(|frame| {
        let all = frame.bounds();
        let white = Color::hex(0xffffff);
        let at = (2.0, 20.0);
        // A fallback character, and letters without a ligature, draw per character.
        assert!(!frame.cell_ligatures(Font::mono(14.0), at, 8.0, "=中", white, all));
        assert!(!frame.cell_ligatures(Font::mono(14.0), at, 8.0, "ab", white, all));
    });
}

/// A font with programming ligatures draws `=>` as one; only checked when one is installed.
#[test]
fn ligature_runs_stay_on_their_cells() {
    let font = FontSpec::Name("JetBrains Mono".into());
    if font.check().is_err() {
        return;
    }
    let white = Color::hex(0xffffff);
    let mut drawn = false;
    let columns = inked(std::slice::from_ref(&font), |frame| {
        let all = frame.bounds();
        let cell = frame.metrics(Font::mono(16.0)).cell;
        let at = (10.0, 30.0);
        // The second is found as the first was shaped.
        drawn = frame.cell_ligatures(Font::mono(16.0), at, cell, "=>", white, all)
            && frame.cell_ligatures(Font::mono(16.0), at, cell, "=>", white, all);
        assert!(frame.metrics(Font::mono(16.0)).cell * 2.0 + 10.0 < 120.0);
    });
    assert!(drawn);
    let right = columns.last().copied().unwrap_or(0);
    assert!(right < 40, "{right}");
}

#[test]
fn glyphs_that_fit_draw_same_pixels_as_plain_text() {
    let font_spec = [wide_mono_font()];
    let white = Color::hex(0xffffff);
    let cases = [
        (Font::mono(20.0), '0', 1, 0.0),
        (Font::mono(20.0), '[', 1, 0.0),
        (Font::mono(20.0).italic(), '[', 1, 0.0),
        (Font::mono(20.0).bold(), '[', 1, 0.0),
        (Font::mono(20.0).bold(), '_', 1, 0.0),
        (Font::mono(20.0), '中', 2, 0.0),
        (Font::mono(20.0).italic(), '中', 2, 0.0),
        (Font::mono(20.0).bold(), '中', 2, 0.0),
        (Font::mono(20.0), '0', 2, 5.0),
    ];
    for scale in [1.0, 2.0] {
        for x in [20.0, 20.25] {
            for (font, c, cells, expected_offset) in cases {
                let mut s = [0u8; 4];
                let text = c.encode_utf8(&mut s);
                let from_cell = render_wide_cell(scale, font, x, cells, c);
                let from_text = render(scale, &font_spec, |frame| {
                    let all = frame.bounds();
                    frame.text(font, (x + expected_offset, 30.0), text, white, all);
                });
                assert_eq!(
                    from_cell.pixels, from_text.pixels,
                    "pixels changed for scale={scale} x={x} {font:?} {c:?} cells={cells}"
                );
            }
        }
    }
}

#[test]
fn wide_joining_glyphs_keep_full_size_and_reach_next_cell() {
    let font_spec = [wide_mono_font()];
    let font = Font::mono(20.0);
    let white = Color::hex(0xffffff);
    for scale in [1.0, 2.0] {
        let next_cell = (30.0 * scale) as usize;
        for c in ['┌', '━', '█', '\u{e0b0}'] {
            let mut s = [0u8; 4];
            let text = c.encode_utf8(&mut s);
            let from_cell = render_wide_cell(scale, font, 20.0, 1, c);
            let from_text = render(scale, &font_spec, |frame| {
                let all = frame.bounds();
                frame.text(font, (20.0, 30.0), text, white, all);
            });
            assert_eq!(
                from_cell.pixels, from_text.pixels,
                "joining glyph changed for scale={scale} {c:?}"
            );
            let right = *columns_of(&from_cell).last().expect("ink");
            assert!(
                right >= next_cell,
                "scale={scale} {c:?}: right edge {right} did not reach {next_cell}"
            );
        }
    }
}

#[test]
fn joins_neighbors_covers_exact_ranges() {
    for c in [
        '\u{2500}',
        '\u{257f}',
        '\u{2580}',
        '\u{259f}',
        '\u{e0a0}',
        '\u{e0d7}',
        '\u{1fb00}',
        '\u{1fbff}',
    ] {
        assert!(super::joins_neighbors(c), "{c:?}");
    }
    for c in [
        '\u{24ff}',
        '\u{25a0}',
        '\u{e09f}',
        '\u{e0d8}',
        '\u{1faff}',
        '\u{1fc00}',
        '★',
        '±',
        '“',
        'a',
    ] {
        assert!(!super::joins_neighbors(c), "{c:?}");
    }
}

#[test]
fn ascii_runs_draw_the_same_pixels_as_cell_char() {
    let font_spec = [wide_mono_font()];
    let white = Color::hex(0xffffff);
    let run = "z0a [W]中m";
    let cases = [(None, 1.0), (Some(Rect::new(15.0, 8.0, 55.0, 24.0)), 0.5)];
    for scale in [1.0, 1.5, 2.0] {
        for font in [
            Font::mono(20.0),
            Font::mono(20.0).italic(),
            Font::mono(20.0).bold(),
        ] {
            for x in [10.0, 10.25] {
                for (clip, opacity) in cases {
                    let paint = |run_fast: bool, frame: &mut crate::Frame<'_>| {
                        let clip = clip.unwrap_or_else(|| frame.bounds());
                        let cell = frame.metrics(font).cell;
                        frame.with_opacity(opacity, |frame| {
                            if run_fast {
                                frame.cell_ascii_run(font, (x, 30.0), cell, run, white, clip);
                            } else {
                                for (column, c) in run.chars().enumerate() {
                                    let at = (x + column as f32 * cell, 30.0);
                                    frame.cell_char(font, at, cell, 1, c, white, clip);
                                }
                            }
                        });
                    };
                    let from_run = render(scale, &font_spec, |frame| paint(true, frame));
                    let from_chars = render(scale, &font_spec, |frame| paint(false, frame));
                    assert_eq!(
                        from_run.pixels, from_chars.pixels,
                        "scale={scale} x={x} {font:?} {clip:?} opacity={opacity}"
                    );
                }
            }
        }
    }
}
