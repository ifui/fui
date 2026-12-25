//! 变换中的键盘焦点、滚动、浮层与嵌套变换。

use super::*;

#[test]
fn keyboard_focus_and_scrolling_work_inside_transformed_subtree() {
    #[derive(Default)]
    struct ScrollNodeApp {
        scale: f32,
        clicked: Option<usize>,
        scroll_rect: Rect,
    }
    impl App for ScrollNodeApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.stack()
                .fill()
                .overflow_hidden()
                .scale(self.scale)
                .translate(30.0, 20.0)
                .children(|ui| {
                    ui.column().absolute().left(10).top(10).w(180).gap(8).children(|ui| {
                        let (_, area) =
                            ui.scroll().w(180).h(120).gap(4).children_with_response(|ui| {
                                for i in 0..12 {
                                    if ui.button(format!("Item {i}")).w_fill().clicked() {
                                        self.clicked = Some(i);
                                    }
                                }
                            });
                        self.scroll_rect = area.rect();
                    });
                });
        }
    }

    let mut harness = sized(
        ScrollNodeApp {
            scale: 0.5,
            ..Default::default()
        },
        400.0,
        300.0,
    );
    let sr = harness.app.scroll_rect;
    assert_eq!((sr.w, sr.h), (90.0, 60.0));

    // Tab navigates focus into the scaled scroll area and scrolls hidden items into view.
    for _ in 0..8 {
        harness.key(Key::Tab);
    }
    harness.key(Key::Enter);
    assert_eq!(harness.app.clicked, Some(7));

    // Wheel over the scaled scroll area scrolls it.
    let before = harness.get(Role::Button, "Item 0").rect().y;
    harness.scroll_at((sr.x + sr.w / 2.0, sr.y + sr.h / 2.0), 0.0, -80.0);
    let after = harness.get(Role::Button, "Item 0").rect().y;
    assert!(
        after > before,
        "scrolling up should move items down: before={before}, after={after}"
    );
}

#[test]
fn popups_open_in_window_coordinates_anchored_to_transformed_triggers() {
    #[derive(Default)]
    struct PopupApp {
        trigger_rect: Rect,
        open: bool,
    }
    impl App for PopupApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.stack().fill().scale(0.5).translate(100.0, 50.0).children(|ui| {
                ui.column().absolute().left(40).top(20).children(|ui| {
                    let btn = ui.button("Options").w(120).response();
                    self.trigger_rect = btn.rect();
                    if btn.clicked() {
                        self.open = !self.open;
                    }
                    if self.open {
                        ui.popover(&btn).children(|ui| {
                            ui.button("Choice").w(100);
                        });
                    }
                });
            });
        }
    }

    let mut harness = window(PopupApp::default());
    harness.click(Role::Button, "Options");
    assert!(harness.app.open);

    let trigger = harness.app.trigger_rect;
    let choice = harness.get(Role::Button, "Choice").rect();
    // Popover is unscaled with 16 px padding and opens 4 px below the transformed trigger.
    assert_eq!(choice.w, 100.0);
    assert_eq!(choice.x, trigger.x + 16.0);
    assert_eq!(choice.y, trigger.bottom() + 4.0 + 16.0);
}

#[test]
fn nested_transforms_and_scroll_outer_compose() {
    #[derive(Default)]
    struct NestedApp {
        clicks: u32,
        btn_rect: Rect,
    }
    impl App for NestedApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            assert_eq!(ui.subtree_scale(), 1.0);
            ui.scroll().fill().children(|ui| {
                ui.column().scale(0.5).translate(20.0, 10.0).children(|ui| {
                    assert_eq!(ui.subtree_scale(), 0.5);
                    ui.column().scale(2.0).translate(10.0, 4.0).children(|ui| {
                        assert_eq!(ui.subtree_scale(), 1.0);
                        let btn = ui.button("Deep").w(80).response();
                        self.btn_rect = btn.rect();
                        if btn.clicked() {
                            self.clicks += 1;
                        }
                    });
                    assert_eq!(ui.subtree_scale(), 0.5);
                });
            });
            assert_eq!(ui.subtree_scale(), 1.0);
        }
    }

    let mut harness = window(NestedApp::default());
    // 0.5 * 2.0 = 1.0 net scale -> 80px width; origin = (20 + 10*0.5, 10 + 4*0.5) = (25, 12).
    let r = harness.app.btn_rect;
    assert_eq!((r.x, r.y, r.w), (25.0, 12.0, 80.0));
    harness.click(Role::Button, "Deep");
    assert_eq!(harness.app.clicks, 1);
}
