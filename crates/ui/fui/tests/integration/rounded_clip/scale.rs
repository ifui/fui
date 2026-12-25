//! 子树缩放下的圆角边框匹配显示缩放。

use super::*;

/// A fractional rounded-clip border draws the same width under a subtree scale as at the same
/// display scale.
#[test]
fn a_rounded_clip_border_matches_the_display_scale_under_a_subtree_scale() {
    struct BoxApp {
        zoom: f32,
        child: bool,
        width: f32,
    }

    impl App for BoxApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.stack().fill().scale(self.zoom).children(|ui| {
                let style = Style::column()
                    .size(100, 60)
                    .rounded(8)
                    .overflow_hidden()
                    .bg(Color::hex(0xffffff))
                    .border(self.width, Color::hex(0xff0000));
                ui.container(style).children(|ui| {
                    if self.child {
                        ui.row().size(1, 1);
                    }
                });
            });
        }
    }

    let diff = |child: bool, width: f32| {
        let draw = |dpi: f32, zoom| {
            let setup = Setup::new().size(240.0 / dpi, 160.0 / dpi).scale(dpi);
            let mut harness = Harness::with(setup, BoxApp { zoom, child, width });
            harness.settle();
            harness.snapshot().pixels.to_vec()
        };
        let (a, b) = (draw(2.0, 1.0), draw(1.0, 2.0));
        assert_eq!(a.len(), b.len());
        a.iter().zip(&b).filter(|(p, q)| p != q).count()
    };

    assert_eq!((diff(true, 0.5), diff(true, 1.5)), (0, 0));
}
