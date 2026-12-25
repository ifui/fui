//! 锚定浮层跟随滚动和滚轮滑动。

use super::*;

#[derive(Default)]
struct Anchors {
    offset: Option<f32>,
    builds: u32,
    derived: bool,
    edge_hints: bool,
}

impl App for Anchors {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.builds += 1;
        let (_, area) = ui
            .scroll()
            .w_fill()
            .h(240)
            .scrollbar(fui::Scrollbar::Never)
            .children_with_response(|ui| {
                if self.edge_hints {
                    anchored_hint(ui, "Top", false);
                    ui.row().h(560);
                    anchored_hint(ui, "Bottom", false);
                } else {
                    ui.row().h(144);
                    anchored_hint(ui, "Middle", self.derived);
                    ui.row().h(420);
                }
            });
        if let Some(offset) = self.offset {
            ui.set_scroll_offset(&area, offset);
        }
    }
}

fn anchored_hint(ui: &mut Ui<'_>, name: &str, derived: bool) {
    let anchor = ui.button(name).response();
    let rect = anchor.rect();
    let place = Place::Anchored {
        anchor: if derived { rect.inset(2.0, 3.0) } else { rect },
        side: fui::Side::Right,
        align: fui::Align::Start,
    };
    let overlay = if derived {
        ui.overlay_for(&anchor, place)
    } else {
        ui.overlay(place)
    };
    overlay.p(8).bg_surface().children(|ui| {
        ui.text(format_args!("{name} hint"));
    });
}

fn anchor_rects(harness: &Harness<Anchors>, widget: &str, hint: &str) -> (Rect, Rect) {
    (
        harness.get(Role::Button, widget).rect(),
        harness.get(Role::Label, hint).rect(),
    )
}

#[test]
fn an_anchored_overlay_follows_scroll_requests_and_wheel_glides_in_the_same_frame() {
    for derived in [false, true] {
        let mut harness = gliding(Anchors {
            derived,
            ..Anchors::default()
        });
        let rects = |h: &Harness<Anchors>| anchor_rects(h, "Middle", "Middle hint");
        let (button, hint) = rects(&harness);
        let gap = hint.y - button.y;
        assert_eq!(gap, if derived { 11.0 } else { 8.0 });
        harness.app.offset = Some(32.0);
        harness.frame();
        harness.app.offset = None;
        let (scrolled, hint) = rects(&harness);
        assert_eq!(scrolled.y, button.y - 32.0);
        assert_eq!(
            hint.y - scrolled.y,
            gap,
            "programmatic scroll, derived={derived}"
        );

        harness.ctx.input.pointer = Some((20.0, 50.0));
        harness.ctx.input.scroll = 80.0;
        harness.ctx.input.scroll_notches = true;
        for _ in 0..16 {
            let frame = harness.advance(Duration::from_millis(16));
            let (button, hint) = rects(&harness);
            assert_eq!(hint.y - button.y, gap, "wheel glide, derived={derived}");
            if !frame.repaint {
                break;
            }
        }
        assert!(rects(&harness).0.y < scrolled.y, "the wheel scrolled");
    }
}

#[test]
fn an_anchored_overlay_stays_put_when_the_wheel_goes_past_an_edge() {
    let mut harness = gliding(Anchors {
        edge_hints: true,
        ..Anchors::default()
    });
    for (name, hint, step) in [("Top", "Top hint", -40.0), ("Bottom", "Bottom hint", 40.0)] {
        if name == "Top" {
            // Return to the top from within the area before testing a gesture at the edge.
            harness.app.offset = Some(24.0);
            harness.frame();
            harness.app.offset = Some(0.0);
        } else {
            harness.app.offset = Some(1000.0);
        }
        harness.frame();
        harness.app.offset = None;
        harness.ctx.input.pointer = Some(harness.get(Role::Button, name).center());
        harness.frame();
        let edge = anchor_rects(&harness, name, hint);
        harness.ctx.input.scroll = step;
        harness.ctx.input.scroll_notches = true;
        for _ in 0..8 {
            let builds = harness.app.builds;
            harness.advance(Duration::from_millis(16));
            assert_eq!(anchor_rects(&harness, name, hint), edge, "past {name}");
            assert_eq!(harness.app.builds, builds + 1, "overshoot at {name}");
        }
    }
}
