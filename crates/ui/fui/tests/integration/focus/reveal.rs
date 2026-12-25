//! Tab 显现滚动区域、内部裁剪与开关轨道。

use super::*;

#[test]
fn tab_reveals_widgets_in_vertical_scroll_areas_without_reaching_hidden_stops() {
    struct Page {
        nested: bool,
        clicked: bool,
        offset: Option<f32>,
    }

    impl App for Page {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().fill().children(|ui| {
                let (_, area) = ui.scroll().w_fill().h(150).children_with_response(|ui| {
                    ui.button("A");
                    ui.column().h(220).children(|_| {});
                    let mut end = |ui: &mut Ui<'_>| {
                        ui.button("Disabled").disabled(true);
                        ui.button("Not a Tab stop").tab_stop(false);
                        ui.column().w_fill().h(24).overflow_hidden().children(|ui| {
                            ui.column().h(48).children(|_| {});
                            ui.button("Permanently clipped");
                        });
                        self.clicked |= ui.button("B").clicked();
                        ui.column().h(180).children(|_| {});
                    };
                    if self.nested {
                        ui.scroll().w_fill().h(80).children(end);
                    } else {
                        end(ui);
                    }
                });
                if let Some(offset) = self.offset {
                    ui.set_scroll_offset(&area, offset);
                }
                ui.button("Outside");
            });
        }
    }

    for (nested, scale, requested_y) in [
        (true, 1.25, None),
        (false, 1.0, Some(290.0)), // The app's offset alone leaves B below the viewport.
        (false, 1.0, Some(42.0)),  // The app's offset already reveals B.
    ] {
        let mut harness = Harness::with(
            Setup::new().size(400.0, 350.0).scale(scale),
            Page {
                nested,
                clicked: false,
                offset: None,
            },
        );
        harness.key(Key::Tab);
        let before = harness.get(Role::Button, "B").rect();
        assert!(before.y >= 150.0);
        assert_eq!(harness.focused().unwrap().name(), Some("A"));
        harness.app.offset = requested_y.map(|y| before.y - y);
        harness.key(Key::Tab);
        let b = harness.focused().unwrap();
        assert_eq!(b.name(), Some("B"), "nested: {nested}");
        assert!(b.rect().y >= 0.0 && b.rect().bottom() <= 150.0, "{b:?}");
        if requested_y == Some(42.0) {
            assert_eq!(b.rect().y, 42.0);
        }
        if nested {
            // The center must be reachable through both clips, not just inside the outer bounds.
            harness.click(Role::Button, "B");
            assert!(harness.app.clicked);
            assert!(harness.get(Role::Button, "A").rect().bottom() <= 0.0);

            harness.hold_shift(true);
            harness.key(Key::Tab);
            let a = harness.focused().unwrap();
            assert_eq!(a.name(), Some("A"));
            assert!(a.rect().y >= 0.0 && a.rect().bottom() <= 150.0, "{a:?}");
        }
    }
}

#[test]
fn tab_reveals_the_part_of_a_widget_that_survives_an_inner_clip() {
    struct Page {
        clicked: bool,
    }

    impl App for Page {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.scroll().w_fill().h(150).children(|ui| {
                ui.button("A");
                ui.column().h(300).children(|_| {});
                ui.column().w_fill().h(24).overflow_hidden().children(|ui| {
                    ui.column().offset(0, -300).children(|ui| {
                        self.clicked |= ui
                            .canvas(80, 320)
                            .focusable()
                            .aria_label("Chart")
                            .paint(|_| {})
                            .clicked();
                    });
                });
            });
            ui.button("Outside");
        }
    }
    let mut harness = window(Page { clicked: false });
    harness.key(Key::Tab);
    assert_eq!(harness.focused().unwrap().name(), Some("A"));
    harness.key(Key::Tab);
    let chart = harness.focused().unwrap();
    assert_eq!(chart.name(), Some("Chart"));
    // Only the bottom 20 pixels of the chart are inside the inner clip.
    let bottom = chart.rect().bottom();
    assert!((20.0..=150.0).contains(&bottom), "{chart:?}");
    harness.click_at((10.0, bottom - 10.0));
    assert!(harness.app.clicked);
}

#[test]
fn tab_reveals_the_switch_track_rather_than_its_padding() {
    struct Page(bool);
    impl App for Page {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.scroll().w(125).h(40).children(|ui| {
                ui.column().h(110).children(|_| {});
                ui.switch(&mut self.0, "").min_w(72).min_h(100).aria_label("Sync");
                ui.column().h(160).children(|_| {});
            });
            ui.button("Next");
        }
    }
    let mut h = sized(Page(false), 180.0, 160.0);
    let switch = h.get(Role::Switch, "Sync");
    assert!(switch.rect().y >= 40.0);
    h.key(Key::Tab);
    let focused = h.focused().unwrap();
    assert_eq!(focused.id, switch.id);
    let (x, y) = focused.center();
    assert!(
        (10.0..=30.0).contains(&y),
        "track center at {y} in a 40 px viewport"
    );
    let image = h.snapshot();
    assert_ne!(
        image.pixels[(y as u32 * image.width + x as u32) as usize],
        image.pixels[0]
    );
    h.key(Key::Tab);
    assert_eq!(h.focused().unwrap().name(), Some("Next"));
}
