//! 覆盖层中的缩放重置与异常变换值净化。

use super::*;

#[test]
fn subtree_scale_reports_composed_factor_and_resets_in_overlays() {
    struct Layers(f32, f32);
    impl App for Layers {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            assert_eq!(ui.subtree_scale(), 1.0);
            ui.column().scale(self.0).children(|ui| {
                assert_eq!(ui.subtree_scale(), self.0);
                ui.row().scale(self.1).children(|ui| {
                    let expected = (self.0 * self.1).clamp(0.05, 16.0);
                    assert_eq!(ui.subtree_scale(), expected);
                    ui.button("Inner").w(40);
                    ui.overlay(Place::At(200.0, 20.0)).children(|ui| {
                        assert_eq!(ui.subtree_scale(), 1.0);
                        ui.button("Popup").w(80);
                    });
                });
                assert_eq!(ui.subtree_scale(), self.0);
            });
            assert_eq!(ui.subtree_scale(), 1.0);
        }
    }

    let mut h = window(Layers(2.0, 0.75));
    assert_eq!(h.get(Role::Button, "Inner").rect().w, 60.0);
    let popup = h.get(Role::Button, "Popup").rect();
    assert_eq!((popup.x, popup.y, popup.w), (200.0, 20.0, 80.0));

    h.app.0 = 8.0;
    h.app.1 = 4.0;
    h.frame();
    // Composed 8.0 * 4.0 = 32.0 clamps to 16.0 -> 40 * 16 = 640.
    assert_eq!(h.get(Role::Button, "Inner").rect().w, 640.0);
}

#[test]
fn non_finite_and_out_of_range_transform_values_are_sanitized() {
    struct EdgeApp {
        scale: f32,
        pan: (f32, f32),
    }
    impl App for EdgeApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().scale(self.scale).translate(self.pan.0, self.pan.1).children(|ui| {
                ui.button("OK").w(100);
            });
        }
    }

    let mut harness = window(EdgeApp {
        scale: f32::NAN,
        pan: (f32::NAN, f32::INFINITY),
    });
    let r = harness.get(Role::Button, "OK").rect();
    assert_eq!((r.x, r.y, r.w), (0.0, 0.0, 100.0));

    harness.app.scale = 0.001;
    harness.frame();
    assert_eq!(harness.get(Role::Button, "OK").rect().w, 5.0);
}
