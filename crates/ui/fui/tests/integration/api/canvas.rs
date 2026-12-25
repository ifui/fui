//! 画布绘制记录与淡入不透明画布。

use super::*;

struct Chart {
    value: f32,
    sizes: Vec<(f32, f32)>,
}

impl App for Chart {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20).w_fill()).children(|ui| {
            let value = self.value;
            let sizes = &mut self.sizes;
            ui.canvas(Sizing::FILL, 100).paint(|p| {
                sizes.push(p.size());
                let (w, h) = p.size();
                p.rect(Rect::new(0.0, 0.0, w, h), Color::hex(0x101418));
                p.rect(Rect::new(0.0, 0.0, w * value, h), Color::hex(0x00ff00));
                p.text(
                    Font::ui(14.0),
                    (4.0, 4.0),
                    format_args!("{:.0}%", value * 100.0),
                    Color::hex(0xffffff),
                );
                p.opaque();
            });
        });
    }
}

#[test]
fn canvas_records_draws_and_skips_unchanged_frames() {
    let mut harness = large(Chart {
        value: 0.5,
        sizes: Vec::new(),
    });

    // The first presented frame already uses real sizes.
    assert!(!harness.output().repaint);
    assert_eq!(harness.app.sizes, vec![(0.0, 0.0), (560.0, 100.0)]);

    let image = harness.snapshot();
    let px = |x: u32, y: u32| image.pixels[(y * image.width + x) as usize] & 0x00ff_ffff;
    assert_eq!(px(150, 100), 0x00ff00);
    assert_eq!(px(450, 100), 0x101418);

    assert_eq!(harness.frame().damaged, 0.0);
    harness.app.value = 0.8;
    let changed = harness.frame();
    assert!(
        changed.damaged > 0.0 && changed.damaged < 600.0 * 400.0 * 0.4,
        "{}",
        changed.damaged
    );
    let image = harness.snapshot();
    assert_eq!(
        image.pixels[(100 * image.width + 450) as usize] & 0x00ff_ffff,
        0x00ff00
    );
}

#[test]
fn a_faded_opaque_canvas_blends_over_the_background() {
    struct Faded {
        opacity: f32,
        opaque: bool,
    }
    impl App for Faded {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let opaque = self.opaque;
            ui.column().opacity(self.opacity).children(|ui| {
                ui.canvas(100, 100).paint(|p| {
                    p.rect(Rect::new(0.0, 0.0, 100.0, 100.0), Color::hex(0xff0000));
                    if opaque {
                        p.opaque();
                    }
                });
            });
        }
    }

    let draw =
        |opacity: f32, opaque: bool| large(Faded { opacity, opaque }).snapshot().pixels.clone();
    // Faded or hidden, it draws as a canvas that is not opaque.
    for opacity in [0.0, 0.5] {
        assert!(
            draw(opacity, true) == draw(opacity, false),
            "opacity {opacity}"
        );
    }
}
