//! 圆角裁剪子项、边框、嵌套与开关。

use super::*;

#[test]
fn rounded_overflow_hidden_clips_children_borders_nested_and_toggling() {
    struct Scene {
        clip: bool,
        radius: f32,
        photo: Bitmap,
        path: Path,
    }

    impl App for Scene {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let red = Color::hex(0xdc2626);
            let blue = Color::hex(0x2563eb);
            let green = Color::hex(0x16a34a);
            let black = Color::hex(0x111111);
            let path = &mut self.path;

            ui.column().p(8).gap(8).children(|ui| {
                ui.row().gap(8).children(|ui| {
                    // 1. Plain rounded clipped box with a square opaque child (must not hoist to base).
                    let box1 = Style::column().size(60, 60).rounded(self.radius);
                    let box1 = if self.clip {
                        box1.overflow_hidden()
                    } else {
                        box1
                    };
                    ui.container(box1).children(|ui| {
                        ui.container(Style::column().fill().bg(red));
                    });

                    // 2. Bordered rounded clipped box with full-bleed child, image, text and path.
                    ui.column()
                        .size(60, 60)
                        .bg(blue)
                        .border(2, black)
                        .rounded(14)
                        .overflow_hidden()
                        .children(|ui| {
                            ui.stack().fill().children(|ui| {
                                ui.image(&self.photo).size(60, 60);
                                ui.canvas(60, 60).paint(|p| {
                                    path.clear();
                                    path.move_to(0.0, 0.0)
                                        .line_to(60.0, 0.0)
                                        .line_to(60.0, 60.0)
                                        .line_to(0.0, 60.0)
                                        .close();
                                    p.fill_path(path, FillRule::NonZero, green.alpha(0.3));
                                });
                                ui.text("WWWW").text_size(24).text_color(Color::hex(0xffffff));
                            });
                        });

                    // 3. Odd-dimension full circle clipping a square image.
                    ui.column().size(41, 41).rounded_full().overflow_hidden().children(|ui| {
                        ui.image(&self.photo).size(41, 41);
                    });
                });

                ui.row().gap(8).children(|ui| {
                    // 4. Nested rounded clips sharing the top-left corner.
                    ui.column().size(60, 60).bg(blue).rounded(16).overflow_hidden().children(
                        |ui| {
                            ui.column().size(36, 36).rounded(8).overflow_hidden().children(|ui| {
                                ui.container(Style::column().fill().bg(red));
                            });
                        },
                    );

                    // 5. Opaque custom area inside a rounded clip must keep the background in corners.
                    ui.column().size(60, 60).rounded(16).overflow_hidden().children(|ui| {
                        ui.custom_area(1, Sizing::Fixed(60.0), Sizing::Fixed(60.0)).opaque();
                    });

                    // 6. Translucent rounded container must apply opacity once to its children.
                    ui.column().size(40, 40).rounded(10).opacity(0.5).overflow_hidden().children(
                        |ui| {
                            ui.container(Style::column().fill().bg(Color::hex(0x000000)));
                        },
                    );
                });
            });
        }

        fn paint(&mut self, _key: u32, frame: &mut Frame<'_>, rect: Rect) {
            frame.rect(rect, Color::hex(0xf59e0b));
        }
    }

    let photo = Bitmap::from_rgba(2, 2, [220_u8, 38, 38, 255].repeat(4)).unwrap();
    let mut target = Offscreen::new(220.0, 150.0, 1.0).unwrap();
    let mut ctx = Context::new(Theme::light());
    let mut app = Scene {
        clip: true,
        radius: 14.0,
        photo,
        path: Path::new(),
    };
    ctx.frame(&mut target, &mut app);
    let bg = pixel(&target, 1, 1);

    // 1. Box 1 at (8, 8): the same pixels as a rounded box of its child's color.
    struct Direct;
    impl App for Direct {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().p(8).children(|ui| {
                ui.container(Style::column().size(60, 60).rounded(14).bg(Color::hex(0xdc2626)));
            });
        }
    }
    let mut direct = Offscreen::new(220.0, 150.0, 1.0).unwrap();
    Context::new(Theme::light()).frame(&mut direct, &mut Direct);
    for y in 8..68 {
        for x in 8..68 {
            assert_eq!(
                pixel(&target, x, y),
                pixel(&direct, x, y),
                "box 1 differs from rounded rect at ({x}, {y})"
            );
        }
    }

    // 2. Bordered box at (76, 8, 60, 60): corners show backdrop, border stays intact over children.
    assert_eq!(pixel(&target, 77, 9), bg);
    assert_eq!(pixel(&target, 134, 66), bg);
    assert_eq!(pixel(&target, 106, 8), 0xff11_1111, "top border intact");
    assert_eq!(pixel(&target, 106, 67), 0xff11_1111, "bottom border intact");
    assert_eq!(pixel(&target, 76, 38), 0xff11_1111, "left border intact");
    assert_eq!(pixel(&target, 135, 38), 0xff11_1111, "right border intact");

    // 3. Odd 41×41 circle at (144, 18) (centered in the 60px row): corners show backdrop, center
    // shows the red photo.
    assert_eq!(pixel(&target, 145, 19), bg);
    assert_eq!(pixel(&target, 183, 57), bg);
    assert_eq!(pixel(&target, 164, 38), 0xffdc_2626);

    // 4. Nested rounded clips at (8, 76): outer top-left corner shows backdrop, inner bottom-right
    // corner shows outer blue, inner center shows red.
    assert_eq!(pixel(&target, 9, 77), bg);
    assert_eq!(pixel(&target, 43, 111), 0xff25_63eb);
    assert_eq!(pixel(&target, 26, 94), 0xffdc_2626);

    // 5. Opaque custom area at (76, 76): corners show backdrop (not skipped by cover), center gold.
    assert_eq!(pixel(&target, 77, 77), bg);
    assert_eq!(pixel(&target, 106, 106), 0xfff5_9e0b);

    // 6. Faded rounded container at (144, 76): corner clipped, child blended at 0.5 (not 0.25).
    assert_eq!(pixel(&target, 145, 77), bg);
    let mid = pixel(&target, 164, 96) & 0xff;
    let bg_ch = bg & 0xff;
    assert!(
        mid.abs_diff(bg_ch / 2) <= 2,
        "expected ~{}, got {mid}",
        bg_ch / 2
    );

    // Toggling `clip` off and back on damages and updates the corners without a full invalidation.
    app.clip = false;
    assert!(ctx.frame(&mut target, &mut app).damaged > 0.0);
    assert_eq!(pixel(&target, 9, 9), 0xffdc_2626);

    app.clip = true;
    assert!(ctx.frame(&mut target, &mut app).damaged > 0.0);
    assert_eq!(pixel(&target, 9, 9), bg);

    // Changing radius damages and updates the clip shape.
    app.radius = 24.0;
    assert!(ctx.frame(&mut target, &mut app).damaged > 0.0);
    assert_eq!(pixel(&target, 14, 14), bg);
}
