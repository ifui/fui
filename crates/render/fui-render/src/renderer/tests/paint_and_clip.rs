// 基础绘制、混合、裁剪与重绘范围。

#[test]
fn zooming_and_back_restores_the_scale_exactly() {
    let mut renderer = Renderer::offscreen(20.0, 10.0, 1.5, Color::hex(0x000000)).unwrap();
    renderer.set_zoom(0.9);
    renderer.set_zoom(1.0);
    assert_eq!(renderer.scale(), 1.5);
}

#[test]
fn opacity_fades_everything_drawn_inside_it() {
    let mut renderer = Renderer::offscreen(20.0, 10.0, 1.0, Color::hex(0x000000)).unwrap();
    renderer.draw(|frame| {
        frame.with_opacity(0.5, |frame| {
            frame.rect(Rect::new(0.0, 0.0, 10.0, 10.0), Color::hex(0xffffff));
            // Nested opacities multiply.
            frame.with_opacity(0.5, |frame| {
                frame.rect(Rect::new(10.0, 0.0, 10.0, 10.0), Color::hex(0xffffff));
            });
        });
    });
    let image = renderer.snapshot().unwrap();
    let red = |x: usize| image.pixels[5 * 20 + x] & 0xff;
    assert!((126..=129).contains(&red(5)), "{}", red(5));
    assert!((62..=66).contains(&red(15)), "{}", red(15));
}

#[test]
fn gradients_follow_their_shape_blend_premultiplied_and_dither() {
    let stop = |hex: u32, alpha: f32, at: f32| ColorStop::new(Color::hex(hex).alpha(alpha), at);
    let draw = |path: bool| {
        let mut renderer = Renderer::offscreen(100.0, 60.0, 1.0, Color::hex(0x000000)).unwrap();
        renderer.draw(|frame| {
            let all = frame.bounds();
            let across = GradientShape::Linear(90.0);
            // Toward a transparent blue: the middle is half red, with no blue.
            let fade = [stop(0xff0000, 1.0, 0.0), stop(0x0000ff, 0.0, 1.0)];
            let top = Rect::new(0.0, 0.0, 100.0, 20.0);
            if path {
                let mut square = Path::new();
                square.move_to(0.0, 0.0).line_to(100.0, 0.0).line_to(100.0, 20.0);
                square.line_to(0.0, 20.0).close();
                frame.fill_path_gradient(&square, FillRule::NonZero, across, &fade, top, all);
            } else {
                frame.fill_gradient(top, 0.0, across, &fade, all);
            }
            let glow = [stop(0xffffff, 1.0, 0.0), stop(0x000000, 1.0, 1.0)];
            let middle = Rect::new(0.0, 20.0, 100.0, 20.0);
            frame.fill_gradient(middle, 0.0, GradientShape::Radial, &glow, all);
            // Up two levels and back down: in between, neighbors differ by a level.
            let faint = [
                stop(0, 1.0, 0.0),
                stop(0x020202, 1.0, 0.5),
                stop(0, 1.0, 1.0),
            ];
            let bottom = Rect::new(0.0, 40.0, 100.0, 20.0);
            frame.fill_gradient(bottom, 0.0, across, &faint, all);
        });
        renderer.snapshot().unwrap().pixels.clone()
    };
    let px = draw(false);
    let (red, blue) = (|p: u32| (p >> 16) & 0xff, |p: u32| p & 0xff);
    assert!(red(px[10 * 100]) > 250 && red(px[10 * 100 + 99]) < 5);
    assert!((120..=135).contains(&red(px[10 * 100 + 50])) && blue(px[10 * 100 + 50]) == 0);
    // Brightest at the center, darkest toward the corners (linear sRGB keeps the low-end falloff
    // lifted compared to raw sRGB interpolation).
    assert!(blue(px[30 * 100 + 50]) > 240 && blue(px[20 * 100]) < 60);
    assert_eq!(blue(px[50 * 100 + 50]), 2);
    let block: Vec<u32> = (44..48)
        .flat_map(|y| (10..14).map(move |x| y * 100 + x))
        .map(|i| blue(px[i]))
        .collect();
    assert!(block.contains(&0) && block.contains(&1));
    // A path filled with a gradient matches the rectangle.
    assert_eq!(draw(true), px);
}

#[test]
fn a_blended_capture_matches_on_a_canvas_that_keeps_alpha() {
    let background = 0xf4f4f5;
    let paint = |renderer: &mut Renderer| {
        renderer.draw(|frame| {
            let card = Rect::new(8.0, 8.0, 60.0, 30.0);
            frame.rounded(card, 8.0, Color::hex(0x2563eb));
            let mut saved = Capture::default();
            frame.capture_into(card, &mut saved);
            frame.blend(&saved, 8.0, 0.5, 0.9);
        });
    };
    let mut opaque = Renderer::offscreen(80.0, 50.0, 1.0, Color::hex(background)).unwrap();
    paint(&mut opaque);
    let mut clear = Renderer::offscreen(80.0, 50.0, 1.0, Color::hex(background)).unwrap();
    clear.set_transparent(true);
    paint(&mut clear);

    // What the premultiplied pixel shows over the background.
    let composited = |pm: u32, shift: u32| {
        let (alpha, color) = (pm >> 24, (pm >> shift) & 0xff);
        color + ((255 - alpha) * ((background >> shift) & 0xff) + 127) / 255
    };
    let (kept, drawn) = (clear.snapshot().unwrap(), opaque.snapshot().unwrap());
    for (i, (&pm, &drawn)) in kept.pixels.iter().zip(&drawn.pixels).enumerate() {
        for shift in [0, 8, 16] {
            // Off by up to 3 at the edges: each interpolation rounds, and the premultiplied
            // result rounds again when composited.
            assert!(
                composited(pm, shift).abs_diff((drawn >> shift) & 0xff) <= 3,
                "pixel {i}: {pm:08x} over the background, not {drawn:08x}"
            );
        }
    }
}

#[test]
fn nothing_is_drawn_outside_within() {
    let mut renderer = Renderer::offscreen(40.0, 40.0, 1.0, Color::hex(0x000000))
        .expect("the test machine has system fonts");
    let clip = Rect::new(10.0, 10.0, 20.0, 20.0);
    renderer.draw(|frame| {
        frame.within(clip, |frame| {
            // Every call passes a clip larger than the `within` area.
            let all = frame.bounds();
            frame.rect_clipped(all, 0.0, Color::hex(0xffffff), all);
            frame.rect_clipped(all, 4.0, Color::hex(0xffffff), all);
            let line = [Stroke::Line(0.0, 20.0, 40.0, 20.0)];
            frame.stroke(&line, 2.0, Color::hex(0xffffff), all);
            frame.text(
                Font::ui(30.0),
                (0.0, 35.0),
                "WWW",
                Color::hex(0xffffff),
                all,
            );
            // A nested `within` cannot grow.
            frame.within(all, |frame| frame.rect(all, Color::hex(0xffffff)));
        });
        frame.rect(Rect::new(0.0, 0.0, 2.0, 2.0), Color::hex(0xff0000));
    });

    let image = renderer.snapshot().unwrap();
    let at = |x: u32, y: u32| image.pixels[(y * image.width + x) as usize] & 0xff_ffff;
    assert_eq!(at(0, 0), 0xff0000);
    for (x, y) in [(5, 20), (35, 20), (20, 5), (20, 35), (9, 9), (30, 30)] {
        assert_eq!(at(x, y), 0, "({x}, {y}) is outside the clip");
    }
    assert_eq!(at(20, 20), 0xffffff);
}

#[test]
fn declared_base_rects_are_painted_for_one_frame_only() {
    let mut renderer = Renderer::offscreen(20.0, 10.0, 2.0, Color::hex(0x101010)).unwrap();
    let colors = |renderer: &Renderer| {
        let px = &renderer.snapshot().unwrap().pixels;
        (px[0] & 0xff_ffff, px[px.len() - 1] & 0xff_ffff)
    };
    // Declared rectangles are drawn even if `paint` draws nothing.
    renderer.base_next_frame(&[(Rect::new(0.0, 0.0, 6.0, 10.0), Color::hex(0x112233))]);
    renderer.draw(|_| {});
    assert_eq!(colors(&renderer), (0x112233, 0x101010));
    // A declaration lasts one frame.
    renderer.draw(|_| {});
    assert_eq!(colors(&renderer), (0x101010, 0x101010));
}

#[test]
fn scaled_pixels_take_the_nearest_source_pixel() {
    // Red, green, blue and white, scaled to 8 × 8.
    let rgba = [
        255, 0, 0, 255, 0, 255, 0, 255, //
        0, 0, 255, 255, 255, 255, 255, 255,
    ];
    let mut renderer = Renderer::offscreen(12.0, 12.0, 1.0, Color::hex(0x000000)).unwrap();
    renderer.draw(|frame| {
        let clip = Rect::new(0.0, 0.0, 12.0, 9.0);
        frame.pixels_scaled(Rect::new(2.0, 2.0, 8.0, 8.0), 2, 2, &rgba, clip);
    });
    let image = renderer.snapshot().unwrap();
    let at = |x: usize, y: usize| image.pixels[y * image.width as usize + x] & 0xff_ffff;
    assert_eq!((at(2, 2), at(5, 5)), (0xff0000, 0xff0000));
    assert_eq!((at(6, 2), at(9, 5)), (0x00ff00, 0x00ff00));
    assert_eq!((at(2, 6), at(5, 8)), (0x0000ff, 0x0000ff));
    assert_eq!(at(9, 8), 0xffffff);
    assert_eq!((at(1, 2), at(10, 2), at(5, 9)), (0, 0, 0));
}

/// Boundaries stay exact when scaling tens of thousands of pixels wide.
#[test]
fn scaled_pixels_stay_aligned_far_from_the_left_edge() {
    // The green to blue boundary falls at pixel 60000.
    let rgba = [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255];
    let mut renderer = Renderer::offscreen(8.0, 1.0, 1.0, Color::hex(0x000000)).unwrap();
    renderer.draw(|frame| {
        let rect = Rect::new(-59_996.0, 0.0, 90_000.0, 1.0);
        frame.pixels_scaled(rect, 3, 1, &rgba, Rect::new(0.0, 0.0, 8.0, 1.0));
    });
    let image = renderer.snapshot().unwrap();
    let row: Vec<u32> = image.pixels[..8].iter().map(|p| p & 0xff_ffff).collect();
    assert_eq!(row[..4], [0x00ff00; 4]);
    assert_eq!(row[4..], [0x0000ff; 4]);
}

#[test]
fn moves_missed_by_a_buffer_add_up_to_one() {
    let all = IRect::new(0, 0, 200, 400);
    let list = IRect::new(0, 40, 200, 360);
    let strip = |y, h| {
        let mut region = Region::EMPTY;
        region.add(IRect::new(0, y, 200, h));
        region
    };
    let history = [
        Some(Change {
            damage: strip(385, 15),
            moved: Some((list, (0, -15))),
        }),
        Some(Change {
            damage: strip(380, 20),
            moved: Some((list, (0, -20))),
        }),
        None,
        None,
    ];
    let plan = |damage, moved, age| plan(damage, moved, Some(age), false, all, &history).unwrap();

    // Three frames old: one move by 45 rows, and the 45 rows they brought into view.
    let (region, moved) = plan(strip(390, 10), Some((list, (0, -10))), 3);
    assert_eq!(moved, Some((list, (0, -45))));
    let bottom = IRect::new(0, 355, 200, 45);
    assert!(region.iter().all(|r| r.intersect(bottom) == *r));
    assert_eq!(region.area(), bottom.pixels() as i64);

    // A frame that moves nothing still moves an older buffer.
    let mut thumb = Region::EMPTY;
    thumb.add(IRect::new(190, 80, 8, 40));
    let (region, moved) = plan(thumb, None, 2);
    assert_eq!(moved, Some((list, (0, -15))));
    assert_eq!(region.area(), 200 * 15 + 8 * 40);

    // Moving back cancels out: nothing moves, and only the strip in view is redrawn.
    let (region, moved) = plan(strip(40, 15), Some((list, (0, 15))), 2);
    assert_eq!(moved, None);
    assert_eq!(
        region.iter().copied().collect::<Vec<_>>(),
        [IRect::new(0, 40, 200, 15)]
    );

    // Another rectangle moving redraws both instead.
    let inner = IRect::new(10, 100, 180, 120);
    let (region, moved) = plan(strip(390, 10), Some((inner, (0, -10))), 2);
    assert_eq!(moved, None);
    assert!(region.area() >= list.pixels() as i64);
}

#[test]
fn extreme_input_draws_nothing_wrong_and_never_panics() {
    let mut renderer = Renderer::offscreen(40.0, 20.0, 1.5, Color::hex(0)).unwrap();
    renderer.draw(|frame| {
        let all = frame.bounds();
        let white = Color::hex(0xffffff);
        frame.rounded(Rect::new(-2e9, 0.0, 4e9, 10.0), 4.0, white);
        frame.shadow(Rect::new(-3e9, -3e9, 6e9, 6e9), 4.0, 8.0, 0.0, white, None);
        frame.rect(Rect::new(f32::NAN, 0.0, 10.0, 10.0), white);
        frame.stroke(&[Stroke::Line(0.0, 10.0, 40.0, 10.0)], -4.0, white, all);
        frame.stroke(&[Stroke::Line(0.0, 10.0, 40.0, 10.0)], f32::NAN, white, all);
        let face = Font::ui(14.0);
        let mut spans = 0;
        frame.selection_spans(face, "abc", Direction::Ltr, 5..7, |_, _| spans += 1);
        assert_eq!(spans, 0, "selection entirely past the text: no spans");
        frame.selection_spans(face, "中文", Direction::Ltr, 1..9, |_, _| spans += 1);
        assert_eq!(spans, 1, "selection snaps back to a char boundary");
    });
    let image = renderer.snapshot().unwrap();
    assert_eq!(
        image.pixels[(image.width * 2 + 30) as usize] & 0xffffff,
        0xffffff
    );
}
