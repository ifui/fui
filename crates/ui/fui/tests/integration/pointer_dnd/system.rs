//! 拖出交给系统一次并报告结果。

use super::*;

struct LinkApp {
    drag: DragOut,
    shown: bool,
    ended: Vec<DragEnd>,
    clicks: u32,
}

impl App for LinkApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if !self.shown {
            return;
        }
        let link = ui.button("Link").response();
        self.clicks += u32::from(link.clicked());
        self.ended.extend(ui.drag_out(&link, || self.drag.clone()));
    }
}

#[test]
fn dragging_out_hands_the_payload_to_the_system_once_and_reports_how_it_ended() {
    let link = LinkApp {
        drag: DragOut::text("https://example.com"),
        shown: true,
        ended: Vec::new(),
        clicks: 0,
    };
    let mut harness = window(link);
    let at = harness.get(Role::Button, "Link").center();

    // A small movement is a click.
    harness.press_at(at);
    assert!(harness.move_to((at.0 + 2.0, at.1)).drag_out.is_none());
    harness.release();
    assert_eq!(harness.app.clicks, 1);

    // Past the threshold the drag goes to the system, once, and the release is not a click.
    harness.press_at(at);
    let out = harness.move_to((at.0 + 12.0, at.1));
    assert_eq!(out.drag_out, Some(DragOut::text("https://example.com")));
    assert!(harness.move_to((at.0 + 20.0, at.1)).drag_out.is_none());
    harness.release();
    assert_eq!(harness.app.clicks, 1);

    // How it ended is reported on the frame after, once.
    harness.ctx.input.drag_ended = Some(DragEnd::Dropped);
    harness.frame();
    harness.frame();
    assert_eq!(harness.app.ended, [DragEnd::Dropped]);

    // A source that is gone when it ends does not keep the next drag from starting.
    harness.release();
    harness.press_at(at);
    harness.move_to((at.0 + 12.0, at.1));
    harness.app.shown = false;
    harness.ctx.input.drag_ended = Some(DragEnd::Cancelled);
    harness.frame();
    harness.app.shown = true;
    harness.release();
    harness.press_at(at);
    assert!(harness.move_to((at.0 + 12.0, at.1)).drag_out.is_some());

    // A drag of nothing does not start.
    harness.release();
    harness.app.drag = DragOut::text("");
    harness.press_at(at);
    assert!(harness.move_to((at.0 + 12.0, at.1)).drag_out.is_none());
}
