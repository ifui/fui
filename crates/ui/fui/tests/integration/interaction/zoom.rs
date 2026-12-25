//! 修饰键加滚轮缩放。

use super::*;

/// A page that scrolls, with a canvas taking pinches at its top left.
#[derive(Default)]
struct Zoomable {
    pinch: Option<fui::Pinch>,
    page: f32,
}

impl App for Zoomable {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let mut canvas = None;
        let (_, page) = ui.scroll().w_fill().h(200).children_with_response(|ui| {
            canvas = Some(ui.canvas(100, 100).paint(|_| {}));
            for i in 0..30 {
                ui.text(format_args!("Line {i}"));
            }
        });
        self.pinch = ui.pinch_on(&canvas.unwrap());
        self.page = ui.scroll_offset(&page);
    }
}

#[test]
fn command_with_the_wheel_pinches_a_widget_taking_pinches_and_scrolls_elsewhere() {
    let mut harness = large(Zoomable::default());
    harness.frame();
    harness.frame();
    let wheel = |harness: &mut Harness<Zoomable>, at: (f32, f32), scroll: f32| {
        (
            harness.ctx.input.pointer,
            harness.ctx.input.command,
            harness.ctx.input.scroll,
        ) = (Some(at), true, scroll);
        harness.frame();
    };
    // Down over the canvas zooms out about the pointer, from the canvas's top left, and does not
    // scroll.
    wheel(&mut harness, (50.0, 40.0), 40.0);
    let pinch = harness.app.pinch.unwrap();
    assert!(
        (pinch.factor - (-0.2f32).exp()).abs() < 1e-5,
        "{}",
        pinch.factor
    );
    assert_eq!((pinch.center, harness.app.page), ((50.0, 40.0), 0.0));
    // Away from it, the page scrolls.
    wheel(&mut harness, (300.0, 40.0), 40.0);
    assert_eq!((harness.app.pinch, harness.app.page), (None, 40.0));
}
