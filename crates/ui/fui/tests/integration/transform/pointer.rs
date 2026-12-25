//! 变换子树的命中测试、悬停、点击与焦点。

use super::*;

#[test]
fn pointer_hit_testing_hover_and_clicks_follow_scale_and_translate() {
    #[derive(Default)]
    struct ClickApp {
        scale: f32,
        pan: (f32, f32),
        clicks: u32,
        hovered: bool,
        button_rect: Rect,
    }
    impl App for ClickApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.stack()
                .fill()
                .overflow_hidden()
                .scale(self.scale)
                .translate(self.pan.0, self.pan.1)
                .children(|ui| {
                    ui.column().absolute().left(40).top(20).children(|ui| {
                        let btn = ui.button("Trigger").w(120).response();
                        self.button_rect = btn.rect();
                        self.hovered = btn.hovered();
                        if btn.clicked() {
                            self.clicks += 1;
                        }
                    });
                });
        }
    }

    let mut harness = window(ClickApp {
        scale: 0.5,
        pan: (100.0, 60.0),
        ..Default::default()
    });
    // Button is at local (40, 20), width 120 -> window (120, 70), width 60.
    let rect = harness.app.button_rect;
    assert_eq!((rect.x, rect.y, rect.w), (120.0, 70.0, 60.0));

    // Clicking at the old unscaled location (60, 30) must NOT hit.
    harness.click_at((60.0, 30.0));
    assert_eq!(harness.app.clicks, 0);

    // Hovering at the transformed center hovers the button.
    let (cx, cy) = rect_center(rect);
    harness.move_to((cx, cy));
    assert!(harness.app.hovered);

    // Clicking through accessibility (fui-test uses AccessKit bounds) hits the scaled button.
    harness.click(Role::Button, "Trigger");
    assert_eq!(harness.app.clicks, 1);

    // Works at 25% and 200% too.
    for (scale, pan) in [(0.25, (150.0, 120.0)), (2.0, (-40.0, 10.0))] {
        harness.app.scale = scale;
        harness.app.pan = pan;
        harness.frame();
        let before = harness.app.clicks;
        harness.click(Role::Button, "Trigger");
        assert_eq!(harness.app.clicks, before + 1, "scale={scale}");
    }
}

#[test]
fn scaling_moves_siblings_and_hit_targets_and_keeps_focus() {
    struct Node {
        scale: f32,
        hovered: bool,
        clicks: u32,
        value: u32,
    }
    impl App for Node {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.row().children(|ui| {
                // Container's own padding stays in parent coordinates; children and gap scale.
                ui.column().scale(self.scale).p(4).gap(6).children(|ui| {
                    let button = ui.button("Run").w(100).response();
                    self.hovered = button.hovered();
                    if self.hovered {
                        ui.set_cursor(CursorIcon::Pointer);
                    }
                    self.clicks += u32::from(button.clicked());
                    ui.slider(&mut self.value, 0..=100).w(100);
                });
                ui.button("Next").w(60);
            });
        }
    }

    let mut h = window(Node {
        scale: 2.0,
        hovered: false,
        clicks: 0,
        value: 0,
    });
    let run = h.get(Role::Button, "Run");
    let r = run.rect();
    assert_eq!((r.x, r.w), (4.0, 200.0));
    assert_eq!(h.get(Role::Button, "Next").rect().x, 208.0);
    let slider = h.only(Role::Slider).rect();
    assert_eq!((slider.y, slider.h), (r.bottom() + 12.0, 32.0));

    let at = (r.right() - 5.0, run.center().1);
    assert_eq!(h.move_to(at).cursor, CursorIcon::Pointer);
    assert!(h.app.hovered);
    h.click_at(at);
    assert_eq!(h.app.clicks, 1);

    h.app.scale = 0.25;
    h.settle();
    assert_eq!(h.get(Role::Button, "Run").rect().w, 25.0);
    assert_eq!(h.get(Role::Button, "Next").rect().x, 33.0);
    assert!(!h.app.hovered);
    assert_eq!(h.focused().unwrap().id, run.id);

    h.key(Key::Space);
    assert_eq!(h.app.clicks, 2);
    h.key(Key::Tab);
    assert_eq!(h.focused().unwrap().id, h.only(Role::Slider).id);
    h.click_at(at);
    assert_eq!(h.app.clicks, 2);
}
