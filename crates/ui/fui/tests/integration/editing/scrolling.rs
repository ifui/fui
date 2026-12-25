//! 单行滚动、整像素绘制、滚动条与跨程序文本拖入。

use super::*;

/// Code in an input whose lines are not wrapped.
#[derive(Default)]
struct Source {
    code: String,
    across: Option<ScrollMetrics>,
    down: f32,
    caret: usize,
    selected: usize,
}

impl App for Source {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let area = ui.textarea(&mut self.code).mono().no_wrap().w(200);
        let area = area.response();
        self.across = ui.scroll_metrics_x(&area);
        self.down = ui.scroll_offset(&area);
        let selection = ui.text_selection(&area);
        (self.caret, self.selected) = selection.map_or((0, 0), |s| (s.caret, s.range().len()));
    }
}

#[test]
fn unwrapped_lines_scroll_across_with_the_caret() {
    let code = "x\nlet total = first + second + third + fourth;".to_owned();
    let source = Source {
        code,
        ..Source::default()
    };
    let mut harness = crate::common::window(source);
    harness.frame();
    let offset = |harness: &fui_test::Harness<Source>| harness.app.across.unwrap().offset;
    // Tab leaves the caret at the end, selecting nothing, and brings it into view.
    harness.key(Key::Tab);
    harness.frame();
    assert_eq!(harness.app.selected, 0);
    assert!(offset(&harness) > 0.0, "scrolled across");
    // A short line above shows from its start, not from where the caret is on it.
    harness.key(Key::Up);
    harness.frame();
    assert_eq!(offset(&harness), 0.0);
}

/// A line too long for its input, above notes that wrap.
#[derive(Default)]
struct Narrow {
    line: String,
    notes: String,
    jump: Option<f32>,
    metrics: [Option<ScrollMetrics>; 2],
}

impl App for Narrow {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let line = ui.text_input(&mut self.line).autofocus().w(200).response();
        if let Some(offset) = self.jump.take() {
            ui.set_scroll_offset(&line, offset);
        }
        let notes = ui.textarea(&mut self.notes).w(200).response();
        self.metrics = [ui.scroll_metrics(&line), ui.scroll_metrics(&notes)];
    }
}

fn narrow() -> fui_test::Harness<Narrow> {
    let line = "a line of text that is longer than its input".to_owned();
    let app = Narrow {
        line,
        ..Narrow::default()
    };
    let mut harness = crate::common::window(app);
    harness.frame();
    harness
}

#[test]
fn autofocus_and_caret_keys_show_the_caret() {
    let mut harness = narrow();
    let offset = |harness: &fui_test::Harness<Narrow>| harness.app.metrics[0].unwrap().offset;
    let end = offset(&harness);
    assert!(end > 0.0, "autofocus shows the end, where the caret is");
    harness.app.jump = Some(0.0);
    harness.frame();
    assert_eq!(offset(&harness), 0.0);
    // The caret is already at the end: the key still shows it.
    harness.key(Key::End);
    harness.frame();
    assert_eq!(offset(&harness), end);
}

#[test]
fn a_scrolled_line_is_drawn_by_whole_pixels() {
    let mut harness = narrow();
    let mut drawn_at = |offset: f32| {
        harness.app.jump = Some(offset);
        harness.frame();
        harness.frame();
        harness.snapshot().pixels.clone()
    };
    // Less than half a pixel apart: drawn by fractions, the characters would move unevenly.
    assert!(drawn_at(20.0) == drawn_at(20.3));
}

#[test]
fn a_composition_scrolls_and_wraps_with_the_text() {
    let mut harness = narrow();
    let metrics = |harness: &fui_test::Harness<Narrow>, i: usize| harness.app.metrics[i].unwrap();
    let before = metrics(&harness, 0).extent;
    harness.compose("zhongwenshurufa");
    harness.frame();
    let line = metrics(&harness, 0);
    assert!(line.extent > before);
    assert_eq!(line.offset, line.extent - line.viewport, "its end shows");
    harness.compose("");
    harness.key(Key::Tab);
    let before = metrics(&harness, 1).extent;
    harness.compose("zhongwen shurufa zhongwen shurufa");
    harness.frame();
    assert!(metrics(&harness, 1).extent > before, "onto a second line");
    assert_eq!(harness.app.notes, "", "nothing is committed yet");
}

#[test]
fn a_text_inputs_scrollbar_drags_and_leaves_the_focus() {
    let code = vec!["line"; 30].join("\n");
    let end = code.len();
    let source = Source {
        code,
        ..Source::default()
    };
    let mut harness = crate::common::window(source);
    harness.key(Key::Tab);
    harness.frame();
    let at_end = harness.app.down;
    let area = harness.only(fui::accesskit::Role::MultilineTextInput).node;
    let bounds = area.bounds().unwrap();
    // The thumb, at the bottom of the bar along the right.
    let (x, y) = (bounds.x1 as f32 - 5.0, bounds.y1 as f32 - 6.0);
    harness.move_to((x, y));
    harness.frame();
    harness.press();
    harness.move_to((x, y - 30.0));
    harness.release();
    assert!(harness.app.down < at_end, "dragged up");
    assert_eq!(
        harness.app.caret, end,
        "the press is the bar's, not the text's"
    );
    assert!(harness.frame().ime, "still focused");
}

#[test]
fn text_dropped_from_another_program_goes_in_where_it_is_dropped_as_one_undo_step() {
    let mut harness = form("ab", false);
    // Over the input, which takes the text and the focus.
    let r = harness.app.input;
    harness.move_to((r.x + 1.0, r.y + 12.0));
    harness.ctx.input.dropped_text = Some("x\ny".into());
    harness.frame();
    assert_eq!(
        harness.app.value, "x yab",
        "put at the pointer, on one line"
    );
    assert!(harness.app.changed > 0);
    assert!(harness.focused().is_some(), "the input is focused");
    harness.keys(&[Key::Undo]);
    assert_eq!(harness.app.value, "ab");

    // Away from it, nothing is taken.
    harness.move_to((r.x + 1.0, r.bottom() + 40.0));
    harness.ctx.input.dropped_text = Some("z".into());
    harness.frame();
    assert_eq!(harness.app.value, "ab");
}
