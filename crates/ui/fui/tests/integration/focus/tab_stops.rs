//! 跳过非停靠点、焦点环边界与滚动裁剪。

use super::*;

#[test]
fn tab_passes_over_a_widget_that_is_no_tab_stop() {
    use fui::accesskit::Role;

    #[derive(Default)]
    struct Bar(Vec<&'static str>);
    impl App for Bar {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            self.0.clear();
            for (label, stop) in [("Close", false), ("Save", true), ("Open", true)] {
                if ui.button(label).tab_stop(stop).response().focused() {
                    self.0.push(label);
                }
            }
        }
    }

    let mut harness = window(Bar::default());
    let tab = |harness: &mut Harness<Bar>, back: bool| {
        harness.hold_shift(back);
        harness.key(Key::Tab);
        harness.hold_shift(false);
        harness.frame();
        harness.app.0.clone()
    };
    assert_eq!(tab(&mut harness, false), ["Save"]);
    assert_eq!(
        tab(&mut harness, true),
        ["Open"],
        "back past it, round to the end"
    );
    harness.click(Role::Button, "Close");
    assert_eq!(harness.app.0, ["Close"], "a press still focuses it");
    assert_eq!(
        tab(&mut harness, false),
        ["Save"],
        "and Tab goes on to its neighbor"
    );
}

#[test]
fn a_focus_ring_the_window_edge_would_cut_goes_inside() {
    // A window button drawn on a canvas, filled by its own painting.
    #[derive(Default)]
    struct Corner {
        target: Option<Response>,
        ask: bool,
    }
    impl App for Corner {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            if std::mem::take(&mut self.ask)
                && let Some(target) = self.target
            {
                ui.focus(&target);
            }
            ui.container(Style::row().w_fill().justify_end()).children(|ui| {
                let button = ui.canvas(46, 32).focusable().paint(|p| {
                    let (w, h) = p.size();
                    p.rect(fui::Rect::new(0.0, 0.0, w, h), p.theme().muted);
                });
                self.target = Some(button);
            });
        }
    }

    for programmatic in [false, true] {
        let mut harness = sized(Corner::default(), 200.0, 100.0);
        // The button's last column, at its middle.
        let rect = harness.app.target.unwrap().rect();
        let (x, y) = ((rect.right() - 1.0) as u32, (rect.y + rect.h / 2.0) as u32);
        let at = |harness: &Harness<Corner>| {
            let image = harness.snapshot();
            image.pixels[(y * image.width + x) as usize]
        };
        let before = at(&harness);
        if programmatic {
            harness.app.ask = true;
            harness.ctx.input.push_key(Key::Right);
            harness.frame();
        } else {
            harness.key(Key::Tab);
        }
        assert_ne!(at(&harness), before, "programmatic: {programmatic}");
    }
}

#[test]
fn a_focus_ring_a_scroll_area_would_cut_goes_inside() {
    // A button drawn on a canvas, in a scroll area as tall as it is, plus `pad` around it.
    struct Strip(f32, fui::Rect);
    impl App for Strip {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.container(Style::column().p(20)).children(|ui| {
                ui.scroll().w(120).h(32.0 + 2.0 * self.0).p(self.0).children(|ui| {
                    let button = ui.canvas(46, 32).focusable().paint(|p| {
                        let (w, h) = p.size();
                        p.rect(fui::Rect::new(0.0, 0.0, w, h), p.theme().muted);
                    });
                    self.1 = button.rect();
                });
            });
        }
    }

    // Whether focusing the button changes the first row of its fill, where an inside ring draws.
    let ring_inside = |pad: f32| {
        let mut harness = sized(Strip(pad, fui::Rect::default()), 200.0, 100.0);
        let at = |harness: &Harness<Strip>| {
            let image = harness.snapshot();
            let (x, y) = (
                (harness.app.1.x + harness.app.1.w / 2.0) as u32,
                harness.app.1.y as u32,
            );
            image.pixels[(y * image.width + x) as usize]
        };
        let before = at(&harness);
        harness.key(Key::Tab);
        at(&harness) != before
    };
    assert!(ring_inside(0.0), "the area's edge would cut it");
    assert!(!ring_inside(4.0), "room around the button keeps it outside");
}
