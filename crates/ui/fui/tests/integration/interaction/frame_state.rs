//! 稳定重建、消失滚动区域的偏移与锚点重建。

use super::*;

#[test]
fn focusing_the_focused_widget_every_frame_lets_the_window_idle() {
    #[derive(Default)]
    struct Palette {
        query: String,
        passes: u32,
    }
    impl App for Palette {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            self.passes += 1;
            let search = ui.text_input(&mut self.query).response();
            ui.focus(&search);
        }
    }
    // Focus ring motion would request redraws itself.
    let theme = Theme {
        motion: 0.0,
        ..Theme::light()
    };
    let mut harness = Harness::with(Setup::new().size(600, 400).theme(theme), Palette::default());
    harness.frame();
    let before = harness.app.passes;
    let output = harness.frame();
    assert_eq!(harness.app.passes, before + 1, "an idle frame builds once");
    assert!(!output.repaint);
}

/// A later area with the same id starts at the top.
#[test]
fn a_scroll_area_that_disappears_forgets_its_offset() {
    struct Pages {
        shown: bool,
        first: Rect,
    }
    impl App for Pages {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            if self.shown {
                ui.scroll().h(100).children(|ui| {
                    for i in 0..40 {
                        let r = ui.button(format_args!("第 {i} 项")).response();
                        if i == 0 {
                            self.first = r.rect();
                        }
                    }
                });
            }
        }
    }
    let mut harness = large(Pages {
        shown: true,
        first: Rect::default(),
    });
    harness.frame();
    let top = harness.app.first.y;
    harness.scroll_at((20.0, 50.0), 0.0, 300.0);
    harness.frame();
    assert!(harness.app.first.y < top, "has scrolled");
    harness.app.shown = false;
    harness.frame();
    harness.app.shown = true;
    harness.frame();
    harness.frame();
    assert_eq!(
        harness.app.first.y, top,
        "starts from the top when it reappears"
    );
}

#[test]
fn scrolling_with_an_unrelated_anchor_builds_once_per_frame() {
    #[derive(Default)]
    struct Page {
        passes: u32,
    }
    impl App for Page {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            self.passes += 1;
            let fixed =
                ui.button("Outside the scroll area").w(100).absolute().top(0).left(0).response();
            ui.overlay_for(&fixed, Place::Below(fixed.rect())).children(|ui| {
                ui.text("Fixed hint");
            });
            ui.scroll().fill().children(|ui| {
                ui.column().w_fill().gap(12).children(|ui| {
                    ui.scroll().w_fill().h(120).children(|ui| {
                        ui.button("Inner").w(100);
                        for i in 0..20 {
                            ui.text(format_args!("Inner {i}"));
                        }
                    });
                    for i in 0..30 {
                        ui.text(format_args!("Row {i}"));
                    }
                });
            });
        }
    }

    let mut harness = large(Page::default());
    // The fixed anchor and the moving button begin with the same rectangle.
    assert_eq!(
        harness.get(Role::Button, "Outside the scroll area").rect(),
        harness.get(Role::Button, "Inner").rect(),
    );
    let before = harness.get(Role::Label, "Row 0").rect();
    let passes = harness.app.passes;
    harness.scroll_at((20.0, 300.0), 0.0, 25.0);
    assert_eq!(harness.app.passes, passes + 1);
    assert_eq!(harness.get(Role::Label, "Row 0").rect().y, before.y - 25.0);
}
