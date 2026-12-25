// 亚像素文本、圆角裁剪与 worker 线程字体预加载。

#[test]
fn subpixel_text_colors_edges_in_the_stripe_order_except_on_transparent_images() {
    let text = |frame: &mut Frame<'_>, color: u32| {
        let clip = frame.bounds();
        frame.text(
            Font::ui(16.0),
            (4.0, 22.0),
            "Hello",
            Color::hex(color),
            clip,
        );
    };
    let draw_with = |antialias, desktop| {
        let mut renderer = Renderer::offscreen(60.0, 30.0, 1.0, Color::hex(0xffffff)).unwrap();
        renderer.set_text_antialias(antialias);
        renderer.font_system().set_desktop_settings(desktop);
        renderer.draw(|frame| text(frame, 0x000000));
        renderer.snapshot().unwrap().pixels.clone()
    };
    let draw = |antialias| draw_with(antialias, DesktopTextSettings::default());
    let neutral = |&p: &u32| (p >> 16) & 0xff == p & 0xff && (p >> 8) & 0xff == p & 0xff;
    assert!(draw(TextAntialias::Grayscale).iter().all(neutral));
    // Following the system, text takes the desktop's subpixel antialiasing.
    let desktop = DesktopTextSettings {
        antialias: Some(DesktopAntialias::Subpixel(SubpixelOrder::Rgb)),
        hinting: None,
    };
    assert!(!draw_with(TextAntialias::System, desktop).iter().all(neutral));
    let rgb = draw(TextAntialias::Subpixel(SubpixelOrder::Rgb));
    assert!(!rgb.iter().all(neutral));
    // The same coverage, with red and blue stripes swapped.
    let swapped: Vec<u32> = rgb
        .iter()
        .map(|&p| p & 0xff00_ff00 | (p >> 16) & 0xff | (p & 0xff) << 16)
        .collect();
    assert_eq!(draw(TextAntialias::Subpixel(SubpixelOrder::Bgr)), swapped);

    // Without a backdrop, coverage per channel would tint the edges.
    let mut renderer = Renderer::offscreen(60.0, 30.0, 1.0, Color::hex(0xffffff)).unwrap();
    renderer.set_text_antialias(TextAntialias::Subpixel(SubpixelOrder::Rgb));
    let image = renderer.draw_transparent(60.0, 30.0, |frame| text(frame, 0xffffff));
    assert!(image.pixels.iter().any(|&p| p >> 24 > 0));
    assert!(image.pixels.iter().all(neutral));
}

#[test]
fn within_rounded_nests_clips_text_images_paths_and_matches_partial_redraws() {
    let all = (0, 0, i32::MAX, i32::MAX);
    let outer = Rect::new(4.0, 4.0, 72.0, 52.0);
    let inner = Rect::new(4.0, 4.0, 40.0, 32.0);
    let red_img = [255_u8, 0, 0, 255].repeat(4);
    let mut path = crate::Path::new();
    path.move_to(0.0, 0.0)
        .line_to(80.0, 0.0)
        .line_to(80.0, 60.0)
        .line_to(0.0, 60.0)
        .close();

    let scene = |frame: &mut Frame<'_>| {
        let bounds = frame.bounds();
        // Text behind the container tests settling pending glyphs before saving corners.
        frame.text(
            Font::ui(16.0),
            (2.0, 18.0),
            "BG",
            Color::hex(0x111111),
            bounds,
        );
        frame.within_rounded(outer, 14.0, (0, 0), all, |frame| {
            frame.rect(outer, Color::hex(0x2563eb));
            frame.within_rounded(inner, 8.0, (0, 0), all, |frame| {
                frame.pixels_scaled(inner, 2, 2, &red_img, bounds);
                frame.fill_path(
                    &path,
                    crate::FillRule::NonZero,
                    Color::hex(0x16a34a).alpha(0.5),
                    bounds,
                );
                frame.text(
                    Font::ui(20.0),
                    (4.0, 20.0),
                    "WWWW",
                    Color::hex(0xffffff),
                    bounds,
                );
            });
        });
    };

    for transparent in [false, true] {
        let make = || {
            let mut r = Renderer::offscreen(80.0, 60.0, 2.0, Color::hex(0xffffff))
                .unwrap()
                .with_threads(4);
            r.set_transparent(transparent);
            if !transparent {
                r.set_text_antialias(TextAntialias::Subpixel(SubpixelOrder::Rgb));
            }
            r
        };
        let mut full = make();
        full.draw(scene);
        let expected = full.snapshot().unwrap().pixels.clone();

        // Corner pixels outside the rounded arc keep the backdrop (no red/blue/white child leak).
        let at = |x: u32, y: u32| expected[(y * 160 + x) as usize];
        let corner_bg = at(0, 0);
        assert_eq!(
            at(8, 8),
            corner_bg,
            "outer top-left corner clipped (transparent={transparent})"
        );
        assert_eq!(at(151, 111), corner_bg, "outer bottom-right corner clipped");

        // Partial redraw cutting straight through a rounded corner matches the full frame.
        let mut partial = make();
        partial.draw(scene);
        partial.damage_next_frame(Rect::new(8.0, 4.0, 30.0, 26.0));
        partial.draw(scene);
        assert_eq!(
            partial.snapshot().unwrap().pixels,
            expected,
            "partial corner damage matches full frame (transparent={transparent})"
        );
    }
}

#[test]
fn tabular_figures_give_digits_one_width() {
    let inter = FontSpec::Bytes(include_bytes!(
        "../../../../../../assets/fonts/Inter-Regular.ttf"
    ));
    let set = fonts(&[inter], &[]);
    let renderer = Renderer::offscreen_with(40.0, 40.0, 1.0, Color::hex(0), &set).unwrap();
    let fs = renderer.font_system();
    let font = Font::ui(20.0);
    assert!(fs.measure(font, "1111") < fs.measure(font, "8888"));
    let tabular = font.tabular_nums();
    assert_eq!(fs.measure(tabular, "1111"), fs.measure(tabular, "8888"));
    let caret = fs.caret_x(tabular, "18", crate::Direction::Ltr, 1);
    assert_eq!(caret * 2.0, fs.measure(tabular, "18"), "carets follow");
}

#[test]
fn preloaded_fonts_load_on_a_worker_thread() {
    fn assert_send<T: Send>() {}
    assert_send::<FontPreload>();

    let preload = std::thread::spawn(|| FontPreload::new(&FontSet::default()))
        .join()
        .expect("preload thread panicked")
        .expect("system fonts");
    let mut renderer = Renderer::offscreen_with_preload(80.0, 30.0, 1.0, Color::hex(0), preload);
    let mut direct = Renderer::offscreen(80.0, 30.0, 1.0, Color::hex(0)).unwrap();
    let font = Font::mono(14.0);
    assert_eq!(
        renderer.font_system().metrics(font).cell,
        direct.font_system().metrics(font).cell
    );
    assert_eq!(
        renderer.font_system().measure(font, "hello"),
        direct.font_system().measure(font, "hello")
    );
    let paint = |frame: &mut Frame<'_>| {
        let clip = frame.bounds();
        let cell = frame.metrics(font).cell;
        frame.cell_ascii_run(
            font,
            (4.0, 22.0),
            cell,
            "hello 123",
            Color::hex(0xffffff),
            clip,
        );
    };
    renderer.draw(paint);
    direct.draw(paint);
    assert_eq!(
        renderer.snapshot().unwrap().pixels,
        direct.snapshot().unwrap().pixels
    );
}
