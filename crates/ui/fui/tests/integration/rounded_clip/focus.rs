//! 圆角裁剪保留内缩焦点环。

use super::*;

/// A rounded clip keeps its inset focus ring over its children at the window edge.
#[test]
fn a_rounded_clip_keeps_its_inset_focus_ring_over_its_children() {
    struct Card {
        child: bool,
        strength: f32,
    }

    impl App for Card {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let style = Style::column()
                .size(100, 60)
                .rounded(8)
                .overflow_hidden()
                .bg(Color::hex(0xffffff))
                .focus_ring(&ui.theme(), self.strength);
            ui.container(style).children(|ui| {
                if self.child {
                    ui.row().size(1, 1);
                }
            });
        }
    }

    let sample = |child: bool, strength: f32| {
        let mut harness = Harness::with(Setup::new().size(240, 160), Card { child, strength });
        harness.settle();
        harness.snapshot().pixels[50]
    };
    assert_ne!(sample(false, 0.0), sample(false, 1.0));
    assert_ne!(sample(true, 0.0), sample(true, 1.0));
}
