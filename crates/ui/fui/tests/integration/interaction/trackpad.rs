//! 触控板手势的归属、兄弟区域与覆盖处理。

use super::*;

/// Two sibling scroll areas, each with room below, as their offsets (left, right).
#[derive(Default)]
struct Panes {
    offsets: (f32, f32),
    left_open: bool,
    cover: bool,
}

impl App for Panes {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.row().gap(0.0).w_fill().h_fill().children(|ui| {
            if self.left_open {
                ui.key("left", |ui| {
                    let (_, area) = ui.scroll().w(200.0).h(200.0).children_with_response(|ui| {
                        ui.column().h(600.0).children(|_| {});
                    });
                    self.offsets.0 = ui.scroll_offset(&area);
                });
            }
            ui.key("right", |ui| {
                let (_, area) = ui.scroll().w(200.0).h(200.0).children_with_response(|ui| {
                    ui.column().h(600.0).children(|_| {});
                });
                self.offsets.1 = ui.scroll_offset(&area);
            });
        });
        if self.cover {
            ui.overlay(Place::Fill).style(Style::default()).children(|_| {});
        }
    }
}

trait PanesExt {
    fn scroll(&mut self, at: (f32, f32), amount: f32, notches: bool, began: bool) -> (f32, f32);
}

impl PanesExt for Harness<Panes> {
    fn scroll(&mut self, at: (f32, f32), amount: f32, notches: bool, began: bool) -> (f32, f32) {
        let input = &mut self.ctx.input;
        input.pointer = Some(at);
        input.scroll = amount;
        input.scroll_notches = notches;
        input.scroll_began = began;
        self.frame();
        self.app.offsets
    }
}

#[test]
fn a_trackpad_gesture_keeps_its_pane_across_a_sibling() {
    let mut h = Harness::with(
        Setup::new().size(400, 200),
        Panes {
            left_open: true,
            ..Panes::default()
        },
    );
    h.frame();
    h.frame();
    let left = (50.0, 50.0);
    let right = (250.0, 50.0);
    assert_eq!(h.scroll(left, 40.0, false, true), (40.0, 0.0));
    // Coasting over the sibling keeps scrolling where the gesture began.
    h.advance(Duration::from_millis(16));
    assert_eq!(h.scroll(right, 20.0, false, false), (60.0, 0.0));
    // Momentum that begins after the fingers lift goes on with the same gesture.
    h.ctx.input.scroll_ended = true;
    h.frame();
    h.advance(Duration::from_millis(16));
    assert_eq!(h.scroll(right, 10.0, false, false), (70.0, 0.0));
    // A wheel notch after it ends routes to the pane under the pointer again.
    h.ctx.input.scroll_ended = true;
    h.frame();
    assert_eq!(h.scroll(right, 20.0, true, false), (70.0, 20.0));
    // A new direct gesture starts at the pane under the pointer.
    assert_eq!(h.scroll(right, 20.0, false, true), (70.0, 40.0));
}

#[test]
fn the_rest_of_a_gesture_is_dropped_when_its_pane_closes_or_is_covered() {
    for close in [true, false] {
        let mut h = Harness::with(
            Setup::new().size(400, 200),
            Panes {
                left_open: true,
                ..Panes::default()
            },
        );
        h.frame();
        h.frame();
        assert_eq!(h.scroll((50.0, 50.0), 40.0, false, true), (40.0, 0.0));
        if close {
            h.app.left_open = false;
        } else {
            h.app.cover = true;
        }
        h.frame();
        h.advance(Duration::from_millis(16));
        let at = if close { (50.0, 50.0) } else { (250.0, 50.0) };
        assert_eq!(
            h.scroll(at, 20.0, false, false),
            (40.0, 0.0),
            "close={close}"
        );
        if close {
            assert_eq!(
                h.scroll(at, 20.0, false, true),
                (40.0, 20.0),
                "a new gesture starts fresh"
            );
        }
    }
}
