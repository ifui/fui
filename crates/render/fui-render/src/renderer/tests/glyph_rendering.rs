// 字形缓存、提示、字体专属字形与单元格文本。

#[test]
fn cached_strokes_look_the_same_as_direct_ones() {
    use std::f32::consts::PI;
    // Icons whole pixels apart share a mask and match direct stroking.
    let icon = |x: f32| {
        [
            Stroke::Circle(x + 6.0, 7.3, 4.5),
            Stroke::Arc(x + 6.0, 7.3, 2.0, 0.0, 1.75 * PI),
            Stroke::Line(x + 1.0, 13.3, x + 11.0, 13.3),
        ]
    };
    let color = Color::hex(0xffcc00).alpha(0.8);
    let background = Color::hex(0x202020);
    let mut renderer = Renderer::offscreen(40.0, 20.0, 2.0, background).unwrap();
    for _ in 0..2 {
        renderer.draw(|frame| {
            let all = frame.bounds();
            frame.stroke(&icon(2.25), 1.25, color, all);
            frame.stroke(&icon(22.25), 1.25, color, all);
        });
    }
    let image = renderer.snapshot().unwrap();

    let (w, h) = (image.width as usize, image.height as usize);
    let mut px = vec![0; w * h];
    let mut canvas = Canvas::new(&mut px, w, h, w);
    canvas.fill(background.argb());
    let all = IRect::new(0, 0, w as i32, h as i32);
    let mut scratch = crate::vector::VectorScratch::default();
    for x in [2.25, 22.25] {
        canvas.stroke(&icon(x), 1.25, 2.0, (0, 0), color.argb(), all, &mut scratch);
    }
    assert!(image.pixels == px);
}

#[test]
fn paths_too_long_to_dash_stroke_solid() {
    let mut renderer = Renderer::offscreen(20.0, 20.0, 1.0, Color::hex(0x000000)).unwrap();
    renderer.draw(|frame| {
        let clip = frame.bounds();
        let dashes = [4.0, 4.0];
        for (y, end) in [(5.0, 20.0), (15.0, 1e6)] {
            let mut path = Path::new();
            path.move_to(0.0, y).line_to(end, y);
            let style = StrokeStyle::new(2.0).dash(&dashes, 0.0);
            frame.stroke_path(&path, style, Color::hex(0xffffff), clip);
        }
    });
    let image = renderer.snapshot().unwrap();
    // The first gap, x 4–8.
    assert_eq!(image.pixels[5 * 20 + 6], 0xff00_0000);
    assert_eq!(image.pixels[15 * 20 + 6], 0xffff_ffff);
}

#[test]
fn paths_of_no_length_draw_their_caps() {
    let mut renderer = Renderer::offscreen(30.0, 20.0, 1.0, Color::hex(0x000000)).unwrap();
    renderer.draw(|frame| {
        let clip = frame.bounds();
        let dashes = [4.0, 4.0];
        let round = StrokeStyle::new(4.0).cap(LineCap::Round);
        let styles = [round, StrokeStyle::new(4.0), round.dash(&dashes, 0.0)];
        for (x, style) in [5.0, 15.0, 25.0].into_iter().zip(styles) {
            let mut path = Path::new();
            path.move_to(x, 5.0).line_to(x, 5.0);
            // A subpath beside the point, which stays as it is.
            path.move_to(x - 2.0, 15.0).line_to(x + 2.0, 15.0);
            frame.stroke_path(&path, style, Color::hex(0xffffff), clip);
        }
    });
    let image = renderer.snapshot().unwrap();
    let at = |x: usize, y: usize| image.pixels[y * 30 + x];
    // Round caps make a dot, solid or dashed; butt caps nothing.
    assert_eq!(
        [at(5, 5), at(15, 5), at(25, 5)],
        [0xffff_ffff, 0xff00_0000, 0xffff_ffff]
    );
    assert_eq!(at(5, 15), 0xffff_ffff);
}

#[cfg(target_os = "macos")]
#[test]
fn system_outline_glyphs_sit_on_the_baseline() {
    // `中` spans about 0.82 em above to 0.11 em below the baseline, `一` 0.33 to 0.40 em above.
    let file = FontSpec::Name("苹方-简".into()).resolve().unwrap();
    let face = text::font::Face::open(&file).unwrap();
    let Some(system) = &face.system else {
        return; // Older macOS PingFang is read here.
    };
    let zhong = system.fill(face.glyph('中'), 100.0, 0.0, (0.0, 1.0), 0.0).unwrap();
    assert!((80..=84).contains(&zhong.top), "{}", zhong.top);
    assert!((92..=96).contains(&zhong.height), "{}", zhong.height);
    let yi = system.fill(face.glyph('一'), 100.0, 0.0, (0.0, 1.0), 0.0).unwrap();
    assert!((40..=41).contains(&yi.top), "{}", yi.top);
    assert!(system.fill(face.glyph(' '), 100.0, 0.0, (0.0, 1.0), 0.0).is_none());
    // Stroke interiors are solid.
    assert!(zhong.data.iter().any(|&a| a > 250));
}

#[cfg(target_os = "macos")]
#[test]
fn pingfang_draws_as_the_ui_font() {
    // PingFang draws even though its glyphs are only in `hvgl`.
    let ui = FontSpec::Name("苹方-简".into());
    assert_eq!(ui.check(), Ok(()));
    let mut renderer = Renderer::offscreen_with(80.0, 40.0, 1.0, Color::hex(0), &fonts(&[ui], &[]))
        .expect("the test machine has system fonts");
    renderer.draw(|frame| {
        let all = frame.bounds();
        frame.text(
            Font::ui(24.0),
            (4.0, 30.0),
            "中文",
            Color::hex(0xffffff),
            all,
        );
    });
    let image = renderer.snapshot().unwrap();
    let lit = image.pixels.iter().filter(|&&p| p & 0xff_ffff != 0).count();
    assert!(lit > 100, "only {lit} pixels are colored");
}

/// CJK is rasterized once across subpixel positions, Latin once per position.
#[test]
fn cjk_glyphs_are_rasterized_once_across_subpixel_positions() {
    let mut renderer = Renderer::offscreen(80.0, 30.0, 2.0, Color::hex(0)).unwrap();
    let mut cached_after = |text: &str| {
        renderer.draw(|frame| {
            let all = frame.bounds();
            for k in 0..4 {
                let x = 2.0 + k as f32 * 10.0 + k as f32 * 0.125;
                frame.text(Font::ui(16.0), (x, 20.0), text, Color::hex(0xffffff), all);
            }
        });
        renderer.fonts.0.borrow().cached()
    };
    let before = cached_after("");
    assert_eq!(cached_after("中") - before, 1);
    assert!(cached_after("W") - before > 2);
}

#[test]
fn base_rects_look_the_same_declared_or_not() {
    let new = || Renderer::offscreen(20.0, 10.0, 2.0, Color::hex(0x101010)).unwrap();
    // Draws `base` plus a rectangle on top, declaring `declared` if given.
    let draw = |declared: Option<&[(Rect, Color)]>, base: &[(Rect, Color)]| {
        let mut renderer = new();
        if let Some(rects) = declared {
            renderer.base_next_frame(rects);
        }
        renderer.draw(|frame| {
            frame.base(base);
            frame.rect(Rect::new(4.0, 4.0, 8.0, 2.0), Color::hex(0xffffff));
        });
        renderer.snapshot().unwrap().pixels.clone()
    };
    let base = [
        (Rect::new(0.0, 0.0, 6.5, 10.0), Color::hex(0x112233)),
        (Rect::new(5.0, 2.0, 15.0, 6.0), Color::hex(0x445566)),
    ];
    let plain = draw(None, &base);
    assert_eq!(plain[0] & 0xff_ffff, 0x112233);
    assert_eq!(plain[2 * 40 + 39] & 0xff_ffff, 0x101010);
    assert_eq!(plain[5 * 40 + 39] & 0xff_ffff, 0x445566);
    assert_eq!(draw(Some(&base), &base), plain);
    // A mismatch leaves no trace of the declared rectangles.
    let other = [(Rect::new(0.0, 0.0, 20.0, 10.0), Color::hex(0xff0000))];
    assert_eq!(draw(Some(&other), &base), plain);
    // Translucent colors are not declared.
    let sheer = [base[0], (base[1].0, base[1].1.alpha(0.5))];
    assert_eq!(draw(Some(&sheer), &sheer), draw(None, &sheer));
}

/// Hinting leaves fewer partial pixels at whole and fractional sizes while keeping advances.
#[test]
fn hinting_sharpens_horizontal_stems_and_keeps_advances() {
    let Some(font) = hinted_font() else {
        return;
    };
    // Returns the end x, the ink's total distance from empty or full (lower is sharper) and the
    // pixels.
    let draw = |hinting: bool, size: f32| {
        let black = Color::hex(0x000000);
        let mut renderer = Renderer::offscreen_with(
            160.0,
            32.0,
            1.0,
            black,
            &fonts(&[], std::slice::from_ref(&font)),
        )
        .unwrap()
        .with_hinting(hinting);
        let mut end = 0.0;
        renderer.draw(|frame| {
            let (all, white) = (frame.bounds(), Color::hex(0xffffff));
            end = frame.text(Font::mono(size), (4.0, 22.0), "EFHLTZ=_-+", white, all);
        });
        let image = renderer.snapshot().unwrap();
        let ink = |p: &u32| (p & 0xff).min(255 - (p & 0xff));
        (
            end,
            image.pixels.iter().map(ink).sum::<u32>(),
            image.pixels.clone(),
        )
    };
    // Whole pixel sizes run font instructions to sharpen stems while keeping advances; fractional
    // physical sizes stay unhinted so autohinter rounding does not soften stems or distort CJK.
    let (plain_end, plain, _) = draw(false, 13.0);
    let (hinted_end, hinted, _) = draw(true, 13.0);
    assert_eq!(hinted_end, plain_end);
    assert!(
        (hinted as f32) < plain as f32 * 0.9,
        "unhinted {plain}, hinted {hinted}"
    );

    let (frac_plain_end, _, frac_plain_px) = draw(false, 17.5);
    let (frac_hinted_end, _, frac_hinted_px) = draw(true, 17.5);
    assert_eq!(frac_hinted_end, frac_plain_end);
    assert_eq!(frac_hinted_px, frac_plain_px);
}

/// Clusters follow the script: a letter with its marks, a conjunct and a kinzi with its
/// consonant are one each, cover the text without gaps, and lie left to right.
#[cfg(target_os = "macos")]
#[test]
fn clusters_keep_what_a_script_joins() {
    let renderer = Renderer::offscreen(10.0, 10.0, 1.0, Color::hex(0xffffff)).unwrap();
    let font = Font::mono(20.0);
    let clusters = |text: &str| {
        let mut found = Vec::new();
        renderer.font_system().clusters(font, text, Direction::of(text), |cluster| {
            found.push(cluster)
        });
        found
    };
    for whole in ["ที่", "क्ष", "င်္က", "ខ្ម"] {
        let found = clusters(whole);
        assert_eq!(found.len(), 1, "{whole}: {found:?}");
        assert_eq!(found[0].range, 0..whole.len(), "{whole}");
        assert!(found[0].width > 0.0, "{whole}");
    }
    let line = "ab ที่นี่ हिन्दी";
    let found = clusters(line);
    let mut end = 0;
    for pair in found.windows(2) {
        assert!(pair[1].x >= pair[0].x, "{pair:?}");
    }
    for cluster in &found {
        assert_eq!(cluster.range.start, end, "{found:?}");
        assert!(line.is_char_boundary(cluster.range.end));
        end = cluster.range.end;
    }
    assert_eq!(end, line.len());
    // The same from the fonts alone, before any renderer exists.
    let fonts = renderer.font_system().clone();
    let mut count = 0;
    fonts.clusters(font, line, Direction::Ltr, |_| count += 1);
    assert_eq!(count, found.len());
}

/// A shaped cluster is drawn inside its cells, centered when narrower.
#[test]
fn cell_text_stays_in_its_cells() {
    let mut renderer = Renderer::offscreen(120.0, 40.0, 1.0, Color::hex(0xffffff)).unwrap();
    let font = Font::mono(20.0);
    let cell = renderer.font_system().metrics(font).cell;
    renderer.draw(|frame| {
        let clip = frame.bounds();
        frame.cell_text(font, (40.0, 28.0), cell, 3, "i", Color::hex(0x000000), clip);
    });
    let snapshot = renderer.snapshot().unwrap();
    let inked: Vec<usize> = (0..snapshot.width as usize)
        .filter(|&x| {
            (0..snapshot.height as usize)
                .any(|y| snapshot.pixels[y * snapshot.width as usize + x] & 0xff < 0x80)
        })
        .collect();
    let (left, right) = (*inked.first().expect("ink"), *inked.last().expect("ink"));
    let middle = 40.0 + 1.5 * cell;
    assert!(
        left as f32 >= 40.0 + cell && (right as f32) < 40.0 + 2.0 * cell,
        "{left} {right}"
    );
    assert!(
        ((left + right) as f32 / 2.0 - middle).abs() < 2.0,
        "{left} {right} {middle}"
    );
}
