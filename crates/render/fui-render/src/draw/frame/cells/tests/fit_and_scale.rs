// 字形适配、缩放与重复绘制。

#[test]
fn wide_glyph_whose_ink_fits_is_shifted_into_its_cell() {
    let styles = [
        Font::mono(20.0),
        Font::mono(20.0).italic(),
        Font::mono(20.0).bold(),
    ];
    for scale in [1.0, 2.0] {
        let (x0, x1) = ((20.0 * scale) as usize, (30.0 * scale) as usize);
        for font in styles {
            for (c, unscaled_h) in [('“', 6.0), ('±', 10.0)] {
                let image = render_wide_cell(scale, font, 20.0, 1, c);
                assert_centered(&image, x0, x1, &format!("scale={scale} {font:?} {c:?}"));
                let rows = rows_of(&image);
                let height = rows.last().unwrap() - rows.first().unwrap() + 1;
                assert!(
                    height as f32 >= unscaled_h * scale - 1.0,
                    "scale={scale} {font:?} {c:?}: shrunk ({height})"
                );
            }
        }
    }
}

#[test]
fn wide_letter_wider_than_cell_is_scaled_on_the_baseline() {
    let styles = [
        Font::mono(20.0),
        Font::mono(20.0).italic(),
        Font::mono(20.0).bold(),
    ];
    for scale in [1.0, 2.0] {
        let (x0, x1) = ((20.0 * scale) as usize, (30.0 * scale) as usize);
        for font in styles {
            let reference = render_wide_cell(scale, font, 20.0, 1, 'a');
            let scaled = render_wide_cell(scale, font, 20.0, 1, 'W');
            assert_centered(&scaled, x0, x1, &format!("scale={scale} {font:?}"));
            // Both glyphs sit on y = 0 in font units, so their lowest inked rows match on baseline.
            let ref_bottom = *rows_of(&reference).last().expect("reference ink");
            let scaled_bottom = *rows_of(&scaled).last().expect("scaled ink");
            assert!(
                ref_bottom.abs_diff(scaled_bottom) <= 1,
                "scale={scale} {font:?}: baseline bottom {scaled_bottom} vs {ref_bottom}"
            );
        }
    }
}

#[test]
fn a_letter_a_little_wider_than_its_cell_is_narrowed_but_an_enclosed_one_is_scaled() {
    let styles = [
        Font::mono(20.0),
        Font::mono(20.0).italic(),
        Font::mono(20.0).bold(),
    ];
    for scale in [1.0, 2.0] {
        let (x0, x1) = ((20.0 * scale) as usize, (30.0 * scale) as usize);
        for font in styles {
            let reference = render_wide_cell(scale, font, 20.0, 1, 'a');
            let narrowed = render_wide_cell(scale, font, 20.0, 1, 'm');
            assert_centered(&narrowed, x0, x1, &format!("scale={scale} {font:?}"));
            // Both letters are 500 units tall on the baseline: shrinking `m` would shorten it.
            assert_eq!(
                rows_of(&narrowed),
                rows_of(&reference),
                "scale={scale} {font:?}"
            );
            let enclosed = render_wide_cell(scale, font, 20.0, 1, '①');
            assert!(
                rows_of(&enclosed).len() < rows_of(&reference).len(),
                "scale={scale} {font:?}: scaled, not narrowed"
            );
        }
    }
}

#[test]
fn wide_symbol_wider_than_cell_is_scaled_around_its_center() {
    let font_spec = [wide_mono_font()];
    let white = Color::hex(0xffffff);
    let styles = [
        Font::mono(20.0),
        Font::mono(20.0).italic(),
        Font::mono(20.0).bold(),
    ];
    let vertical_middle = |image: &Snapshot| {
        let rows = rows_of(image);
        (rows.first().expect("ink") + rows.last().expect("ink")) as f32 / 2.0
    };
    for scale in [1.0, 2.0] {
        let (x0, x1) = ((20.0 * scale) as usize, (30.0 * scale) as usize);
        for font in styles {
            let unscaled = render(scale, &font_spec, |frame| {
                let all = frame.bounds();
                frame.text(font, (20.0, 30.0), "★", white, all);
            });
            let scaled = render_wide_cell(scale, font, 20.0, 1, '★');
            assert_centered(&scaled, x0, x1, &format!("scale={scale} {font:?}"));
            let unscaled_mid = vertical_middle(&unscaled);
            let scaled_mid = vertical_middle(&scaled);
            assert!(
                (scaled_mid - unscaled_mid).abs() <= 1.0,
                "scale={scale} {font:?}: vertical middle {scaled_mid} vs {unscaled_mid}"
            );
        }
    }
}

/// A repeated character looks the same in every cell, and with a cell of whole pixels a run of a
/// line is as even as a drawn one: no column differs from the next and none is missing. A cell is
/// a whole number of pixels wide only by chance, so neighbors would differ by a pixel in the room
/// they have.
#[test]
fn a_repeated_character_is_drawn_alike_in_every_cell() {
    let font = Font::mono(20.0);
    // A dash wider than its cell, in cells of a fractional width, and a line as wide as its cell,
    // in cells of whole pixels.
    for (c, on_grid) in [('—', false), ('─', true)] {
        for scale in [1.15, 1.35, 1.65, 3.5] {
            let image = render(scale, &[wide_mono_font()], |frame| {
                let all = frame.bounds();
                let metrics = frame.metrics(font);
                let cell = if on_grid {
                    metrics.on_pixel_grid(scale).cell
                } else {
                    metrics.cell
                };
                for column in 0..6 {
                    let at = (4.0 + column as f32 * cell, 30.0);
                    frame.cell_char(font, at, cell, 1, c, Color::hex(0xffffff), all);
                }
            });
            let (w, h) = (image.width as usize, image.height as usize);
            let column =
                |x: usize| -> Vec<u32> { (0..h).map(|y| image.pixels[y * w + x] & 0xff).collect() };
            let cols = columns_of(&image);
            let inside = &cols[2..cols.len() - 2];
            assert_eq!(
                inside.last().unwrap() - inside[0] + 1,
                inside.len(),
                "gap in {c:?}"
            );
            for &x in inside {
                let (this, first) = (column(x), column(inside[0]));
                // Cells a fraction apart put the ink at different phases, so only where it is
                // compares; on whole pixels every column is the same.
                let alike = if on_grid {
                    this == first
                } else {
                    this.iter().map(|&v| v > 0).eq(first.iter().map(|&v| v > 0))
                };
                assert!(alike, "scale={scale} {c:?}: column {x}");
            }
        }
    }
}

#[test]
fn spare_cells_expand_wide_glyphs_without_shifting_narrow_ones() {
    let font = Font::mono(20.0);
    let draw = |span: CellSpan, c: char| {
        render(1.0, &[wide_mono_font()], |frame| {
            let all = frame.bounds();
            let cell = frame.metrics(font).cell;
            frame.cell_char_in(font, (10.0, 30.0), cell, span, c, Color::hex(0xffffff), all);
        })
    };
    let one = CellSpan::new(1);
    let borrow = CellSpan::new(1).with_spare(1);

    // 1. Narrow glyphs ignore spare cells completely (zero horizontal shift).
    assert_eq!(draw(borrow, 'a').pixels, draw(one, 'a').pixels);

    // 2. Wide glyphs fitting in cells + spare stay full size and anchored to the first cell.
    let star_one = columns_of(&draw(one, '★'));
    let star_borrow = columns_of(&draw(borrow, '★'));
    assert!(star_borrow.len() > star_one.len());
    assert!(*star_borrow.first().unwrap() >= 10 && *star_borrow.last().unwrap() < 30);

    // A 1.2-cell glyph stays near the first cell rather than centering across two cells.
    let circle_borrow = columns_of(&draw(borrow, '①'));
    assert!(*circle_borrow.first().unwrap() <= 12 && *circle_borrow.last().unwrap() < 24);

    // Negative left bearing clamps to cell 0's left edge without centering across two cells.
    let diamond = columns_of(&draw(borrow, '◆'));
    assert_eq!(*diamond.first().unwrap(), 10);
    assert!(*diamond.last().unwrap() < 30);

    // 3. Overwide glyphs (> cells + spare) still scale down inside cells + spare without leaking.
    let overwide = columns_of(&draw(borrow, '❖'));
    assert!(*overwide.first().unwrap() >= 10 && *overwide.last().unwrap() < 30);
    assert!(overwide.len() > columns_of(&draw(one, '❖')).len());
}
