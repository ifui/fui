//! 多行输入框随内容与剩余高度伸缩。

use super::*;

/// A message box that grows to three rows, near the bottom of a page.
#[derive(Default)]
struct Message {
    text: String,
    scrolled: f32,
}

impl App for Message {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.scroll().fill().children(|ui| {
            ui.column().h(250).children(|_| {});
            let area = ui.textarea(&mut self.text).multiline(1).max_rows(3);
            let area = area.aria_label("信息").response();
            self.scrolled = ui.scroll_offset(&area);
        });
    }
}

#[test]
fn a_multiline_input_grows_with_its_text_up_to_its_limit() {
    let mut harness = crate::common::window(Message::default());
    let bounds = |harness: &fui_test::Harness<Message>| {
        let node = harness.get(fui::accesskit::Role::MultilineTextInput, "信息").node;
        node.bounds().unwrap()
    };
    let height = |harness: &fui_test::Harness<Message>| bounds(harness).y1 - bounds(harness).y0;
    let one = height(&harness);
    harness.key(Key::Tab);
    harness.key(Key::Enter);
    let row = height(&harness) - one;
    harness.key(Key::Enter);
    harness.frame();
    assert_eq!(
        (height(&harness) - one, harness.app.scrolled),
        (2.0 * row, 0.0),
        "all shows"
    );
    harness.key(Key::Enter);
    harness.frame();
    assert_eq!(height(&harness) - one, 2.0 * row, "no taller than three");
    assert!(harness.app.scrolled > 0.0);
    assert!(
        bounds(&harness).y1 <= 300.0,
        "the page follows the caret as the box grows"
    );
    harness.app.text.clear();
    harness.frame();
    assert_eq!(height(&harness), one);
    // A composition grows it too, and the page follows that as well.
    harness.compose(&"zhongwen shurufa ".repeat(8));
    harness.frame();
    assert!(height(&harness) > one && bounds(&harness).y1 <= 300.0);
}

/// A notepad: a text area between a header and a status line, with a limit on its growing that
/// its height overrides.
#[derive(Default)]
struct Notepad {
    text: String,
    metrics: Option<ScrollMetrics>,
}

impl App for Notepad {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().fill().children(|ui| {
            ui.text("Header");
            let area = ui.textarea(&mut self.text).h_fill().max_rows(200).aria_label("正文");
            let area = area.response();
            self.metrics = ui.scroll_metrics(&area);
            ui.text("Status");
        });
    }
}

#[test]
fn a_multiline_input_takes_the_remaining_height() {
    use fui::accesskit::Role;
    type Pad = fui_test::Harness<Notepad>;
    let area = |harness: &Pad| harness.get(Role::MultilineTextInput, "正文").node.bounds().unwrap();
    let status = |harness: &Pad| harness.all(Role::Label).pop().unwrap().node.bounds().unwrap();
    let mut harness = crate::common::window(Notepad::default());
    let empty = area(&harness);
    assert_eq!(
        status(&harness).y1,
        300.0,
        "the status line is at the bottom of the window"
    );
    // Long text scrolls inside it and does not push the status line out.
    harness.app.text = "line\n".repeat(100);
    harness.frame();
    harness.scroll_at((empty.x0 as f32 + 20.0, empty.y0 as f32 + 20.0), 0.0, 40.0);
    harness.frame();
    assert_eq!(area(&harness).y1, empty.y1);
    assert_eq!(harness.app.metrics.unwrap().offset, 40.0);
    // A press in the space below shorter text puts the caret at its end.
    harness.app.text = "one\ntwo".to_owned();
    harness.frame();
    harness.click_at((empty.x1 as f32 - 40.0, empty.y1 as f32 - 10.0));
    harness.type_text("!");
    assert_eq!(harness.app.text, "one\ntwo!");
}
