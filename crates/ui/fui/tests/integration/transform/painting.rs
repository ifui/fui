//! 缩放和平移后的绘制边界与局部重画。

use super::*;

#[test]
fn scaled_and_translated_painting_matches_transformed_bounds() {
    struct BoxApp {
        scale: f32,
        pan: (f32, f32),
        fill: Color,
    }
    impl App for BoxApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.stack()
                .fill()
                .overflow_hidden()
                .scale(self.scale)
                .translate(self.pan.0, self.pan.1)
                .children(|ui| {
                    ui.row()
                        .absolute()
                        .left(20)
                        .top(10)
                        .size(80, 40)
                        .bg(self.fill)
                        .children(|_| {});
                });
        }
    }

    let fill = Color::hex(0x2563eb);
    let mut harness = sized(
        BoxApp {
            scale: 0.5,
            pan: (50.0, 30.0),
            fill,
        },
        300.0,
        200.0,
    );
    let snap = harness.snapshot();
    let expected = color_rgb(fill);
    // Local (20, 10, 80, 40) at scale 0.5 + pan (50, 30) -> window (60, 35, 40, 20).
    assert_eq!(pixel(snap, 60, 35) & 0x00ff_ffff, expected);
    assert_eq!(pixel(snap, 99, 54) & 0x00ff_ffff, expected);
    // Outside transformed box (and at old unscaled coords) stays background.
    assert_ne!(pixel(snap, 59, 45) & 0x00ff_ffff, expected);
    assert_ne!(pixel(snap, 100, 45) & 0x00ff_ffff, expected);
    assert_ne!(pixel(snap, 30, 20) & 0x00ff_ffff, expected);

    // Zoom to 2x and pan so part is clipped at the viewport's right edge.
    harness.app.scale = 2.0;
    harness.app.pan = (220.0, 10.0);
    harness.frame();
    let snap = harness.snapshot();
    // Local x=20..100 -> window x=260..420, clipped at viewport width 300.
    // Local y=10..50 -> window y=30..110.
    assert_eq!(pixel(snap, 260, 30) & 0x00ff_ffff, expected);
    assert_eq!(pixel(snap, 299, 109) & 0x00ff_ffff, expected);
    assert_ne!(pixel(snap, 259, 50) & 0x00ff_ffff, expected);
    assert_ne!(pixel(snap, 70, 45) & 0x00ff_ffff, expected);
}

#[test]
fn partial_redraws_during_zoom_and_pan_match_full_frames() {
    struct Graph {
        scale: f32,
        pan: (f32, f32),
        value: f32,
    }
    impl App for Graph {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.stack()
                .fill()
                .overflow_hidden()
                .scale(self.scale)
                .translate(self.pan.0, self.pan.1)
                .children(|ui| {
                    ui.card().absolute().left(20).top(20).w(180).children(|ui| {
                        ui.heading("Node");
                        ui.slider(&mut self.value, 0.0..=1.0);
                        ui.row().h(24).rounded_md().overflow_hidden().bg_muted().children(|ui| {
                            ui.button("Apply").primary();
                        });
                    });
                });
        }
    }

    let steps = [
        (1.0, (0.0, 0.0), 0.25),
        (0.5, (40.0, 30.0), 0.25),
        (0.5, (85.5, 12.25), 0.6),
        (1.75, (-10.0, 5.0), 0.9),
        (0.25, (100.0, 60.0), 0.1),
    ];
    let theme = Theme {
        motion: 0.0,
        ..Theme::light()
    };
    let mut target = Offscreen::with_fonts(400.0, 300.0, 1.0, &fui_test::fonts()).unwrap();
    let mut ctx = Context::new(theme);
    let mut app = Graph {
        scale: 1.0,
        pan: (0.0, 0.0),
        value: 0.25,
    };

    for (scale, pan, value) in steps {
        (app.scale, app.pan, app.value) = (scale, pan, value);
        ctx.frame(&mut target, &mut app);

        let mut fresh_target =
            Offscreen::with_fonts(400.0, 300.0, 1.0, &fui_test::fonts()).unwrap();
        let mut fresh_ctx = Context::new(theme);
        let mut fresh_app = Graph { scale, pan, value };
        fresh_ctx.frame(&mut fresh_target, &mut fresh_app);

        assert_eq!(
            target.snapshot().pixels,
            fresh_target.snapshot().pixels,
            "partial frame must match full frame at scale={scale}, pan={pan:?}"
        );
    }
}
