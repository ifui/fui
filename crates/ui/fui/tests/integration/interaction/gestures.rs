//! 嵌套滚动区域与双向手势。

use super::*;

/// A page with a scroll area in it, as offsets (page, inner) after the last layout.
#[derive(Default)]
struct Nested {
    offsets: (f32, f32),
}

impl App for Nested {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let mut inner = None;
        let (_, page) = ui.scroll().w_fill().h(200).children_with_response(|ui| {
            let area = ui.scroll().w_fill().h(100).children_with_response(|ui| {
                for i in 0..20 {
                    ui.text(format_args!("Inner {i}"));
                }
            });
            inner = Some(area.1);
            for i in 0..30 {
                ui.text(format_args!("Page {i}"));
            }
        });
        self.offsets = (ui.scroll_offset(&page), ui.scroll_offset(&inner.unwrap()));
    }
}

#[test]
fn a_gesture_keeps_to_its_area_and_the_next_one_at_its_edge_moves_the_area_around() {
    let (mut harness, mut since) = (gliding(Nested::default()), 0);
    let mut at = |ms: u64, scroll: f32, touch: bool| {
        frame_at(&mut harness, &mut since, ms, |input| {
            input.pointer = Some((50.0, 30.0));
            (input.scroll, input.touch_scroll, input.down) = (scroll, touch, touch);
            // The finger lifts in the frame after it moved, and later touches the trackpad again.
            input.released = !touch && ms == 64;
            input.scroll_began = ms == 864;
        });
        harness.app.offsets
    };
    at(0, 0.0, false);
    // A drag past the inner area's end stops there, and its fling does not carry on outside.
    for ms in [16, 32, 48] {
        at(ms, 150.0, true);
    }
    at(64, 0.0, false);
    let (page, inner) = at(400, 0.0, false);
    assert!(page == 0.0 && inner > 200.0, "{page} {inner}");
    // After a pause, a new gesture moves the page, and keeps to it even back past where it
    // started.
    at(800, 50.0, false);
    assert_eq!(at(816, 0.0, false), (50.0, inner));
    at(832, -400.0, false);
    assert_eq!(at(848, 0.0, false), (0.0, inner));
    // A finger touching the trackpad starts the next one at once, in the innermost area with
    // room again.
    at(864, -50.0, false);
    assert_eq!(at(880, 0.0, false), (0.0, inner - 50.0));
}

/// A sheet larger than its area both ways, as offsets (across, down) after the last layout.
#[derive(Default)]
struct Sheet {
    offsets: (f32, f32),
}

impl App for Sheet {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let (_, sheet) = ui.scroll().both_axes().w(200).h(100).children_with_response(|ui| {
            for row in 0..30 {
                ui.row().children(|ui| {
                    for column in 0..10 {
                        ui.text(format_args!("{row}:{column}")).w(60);
                    }
                });
            }
        });
        self.offsets = (ui.scroll_offset_x(&sheet), ui.scroll_offset(&sheet));
    }
}

#[test]
fn an_area_scrolling_both_ways_moves_and_flings_diagonally() {
    let (mut harness, mut since) = (gliding(Sheet::default()), 0);
    let mut at = |ms: u64, (dx, dy): (f32, f32), touch: bool| {
        frame_at(&mut harness, &mut since, ms, |input| {
            input.pointer = Some((100.0, 50.0));
            (input.scroll_x, input.scroll) = (dx, dy);
            (input.touch_scroll, input.down) = (touch, touch);
            input.released = !touch && ms == 112;
        });
        harness.app.offsets
    };
    at(0, (0.0, 0.0), false);
    at(16, (40.0, 30.0), false);
    assert_eq!(at(32, (0.0, 0.0), false), (40.0, 30.0));
    // A finger moves it both ways at once, and it glides on both ways after the lift.
    for ms in [48, 64, 80, 96] {
        at(ms, (8.0, 6.0), true);
    }
    let lifted = at(112, (0.0, 0.0), false);
    let (x, y) = at(200, (0.0, 0.0), false);
    assert!(
        lifted.0 >= 72.0 && x > lifted.0 && y > lifted.1,
        "{lifted:?} {x} {y}"
    );
}
