//! 变换中的富文本、自定义区域与忽略变换的滚动浮层。

use super::*;

#[test]
fn rich_text_links_selectable_text_and_custom_area_work_when_transformed() {
    #[derive(Default)]
    struct RichCustomApp {
        link_clicked: bool,
        custom_rect: Rect,
        label_rect: Rect,
    }
    impl App for RichCustomApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.stack().fill().scale(0.5).translate(40.0, 20.0).children(|ui| {
                ui.column().absolute().left(20).top(20).gap(12).children(|ui| {
                    let clicked = ui
                        .rich_text(|t| {
                            t.text("See ");
                            t.link("docs", 1);
                        })
                        .clicked_key();
                    self.link_clicked |= clicked == Some(1);
                    self.label_rect = ui.text("Copy me").selectable().response().rect();
                    self.custom_rect = ui.custom_area(1, 100, 40).response().rect();
                });
            });
        }

        fn paint(&mut self, key: u32, frame: &mut fui::Frame<'_>, rect: Rect) {
            if key == 1 {
                frame.rect(rect, Color::hex(0x16a34a));
            }
        }
    }

    let mut harness = window(RichCustomApp::default());
    harness.click(Role::Link, "docs");
    assert!(harness.app.link_clicked);

    // Custom area draws at its transformed window coordinates.
    let cr = harness.app.custom_rect;
    assert_eq!((cr.w, cr.h), (50.0, 20.0));
    let (cx, cy) = rect_center(cr);
    assert_eq!(
        pixel(harness.snapshot(), cx as u32, cy as u32) & 0x00ff_ffff,
        color_rgb(Color::hex(0x16a34a))
    );

    // Double-clicking selectable text inside the scaled subtree selects and copies the word.
    let lr = harness.app.label_rect;
    let at = (lr.x + 4.0, lr.y + lr.h / 2.0);
    harness.click_at(at);
    harness.click_at(at);
    let out = harness.key(Key::Copy);
    assert_eq!(out.clipboard.as_deref(), Some("Copy"));
}

#[test]
fn scroll_areas_and_overlays_ignore_scale_and_translate_on_themselves() {
    struct IgnoredApp;
    impl App for IgnoredApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.scroll().w(200).h(100).scale(0.5).translate(80, 40).children(|ui| {
                ui.button("InsideScroll").w(100);
            });
            ui.overlay(Place::At(20.0, 140.0)).scale(0.5).translate(80, 40).children(|ui| {
                ui.button("InsideOverlay").w(100);
            });
        }
    }

    let harness = window(IgnoredApp);
    assert_eq!(harness.get(Role::Button, "InsideScroll").rect().w, 100.0);
    assert_eq!(harness.get(Role::Button, "InsideOverlay").rect().w, 100.0);
}
