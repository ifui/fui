//! 输入法组合、提交光标与多行输入法编辑。

use super::*;

/// The column of the accent caret along the input's middle line, borders excluded.
fn caret_column(harness: &mut Harness<Form>) -> usize {
    harness.frame();
    let image = harness.snapshot();
    let accent = {
        let c = Theme::light().accent;
        let channel = |v: f32| (v * 255.0).round() as u32;
        (channel(c.r) << 16) | (channel(c.g) << 8) | channel(c.b)
    };
    let r = harness.app.input;
    let y = (r.y + r.h / 2.0) as usize;
    let row = &image.pixels[y * image.width as usize..][..image.width as usize];
    let (from, to) = ((r.x + 4.0) as usize, (r.right() - 4.0) as usize);
    (from..to).find(|&x| row[x] & 0x00ff_ffff == accent).expect("caret not found")
}

/// Without a position, or one off a character boundary, the caret is at the end.
#[test]
fn the_caret_follows_the_input_method_inside_the_composition() {
    let mut harness = form("ab", false);
    harness.focus();
    harness.keys(&[Key::End]);
    let plain = caret_column(&mut harness);
    harness.compose("nihao");
    let end = caret_column(&mut harness);
    assert!(
        end > plain,
        "preedit text sits at the caret, with the caret after it"
    );
    harness.ctx.input.preedit_cursor = Some((2, 2));
    let middle = caret_column(&mut harness);
    harness.ctx.input.preedit_cursor = Some((0, 0));
    let start = caret_column(&mut harness);
    assert!(start < middle && middle < end, "{start} {middle} {end}");
    assert_eq!(
        start, plain,
        "at the start of the preedit it matches the original caret"
    );
    // A segment being converted: the caret is at its end.
    harness.ctx.input.preedit_cursor = Some((0, 2));
    assert_eq!(caret_column(&mut harness), middle);
    harness.compose("你好");
    let end = caret_column(&mut harness);
    for invalid in [(1, 1), (0, 4), (9, 9), (3, 0)] {
        harness.ctx.input.preedit_cursor = Some(invalid);
        assert_eq!(caret_column(&mut harness), end, "{invalid:?}");
    }
    harness.ctx.input.preedit_cursor = Some((3, 3));
    assert!(caret_column(&mut harness) < end);
}

#[test]
fn enter_does_not_submit_a_multiline_input_that_cannot_take_a_newline() {
    for (read_only, max_length) in [(true, None), (false, Some(2))] {
        let mut harness = form("ab", true);
        (harness.app.read_only, harness.app.max_length) = (read_only, max_length);
        harness.focus();
        harness.keys(&[Key::End, Key::Enter]);
        assert_eq!(harness.app.value, "ab");
        assert_eq!(
            harness.app.submitted, 0,
            "read_only {read_only}, max_length {max_length:?}"
        );
    }
    // A single line still submits, read-only included.
    let mut harness = form("ab", false);
    harness.app.read_only = true;
    harness.focus();
    harness.keys(&[Key::Enter]);
    assert_eq!(harness.app.submitted, 1);
}

/// Sets the focused input's value the way assistive technology does.
fn set_by_assistive_technology(harness: &mut Harness<Form>, text: &str) {
    use fui::accesskit::{Action, ActionData, ActionRequest, Role, TreeId};
    let target = (harness.all(Role::TextInput).pop())
        .or_else(|| harness.all(Role::MultilineTextInput).pop())
        .unwrap()
        .id;
    assert!(harness.ctx.accessibility_action(ActionRequest {
        action: Action::SetValue,
        target_tree: TreeId::ROOT,
        target_node: target,
        data: Some(ActionData::Value(text.into())),
    }));
    harness.frame();
}

#[test]
fn a_value_set_by_assistive_technology_obeys_the_input_limits() {
    let mut harness = form("", false);
    harness.app.max_length = Some(5);
    harness.frame();
    set_by_assistive_technology(&mut harness, "a\r\nb\ncdefg");
    assert_eq!(harness.app.value, "a b c");
    assert_eq!(harness.app.changed, 1);
    // The same value again is not a change.
    set_by_assistive_technology(&mut harness, "a b c");
    assert_eq!(harness.app.changed, 1);

    let mut harness = form("", true);
    set_by_assistive_technology(&mut harness, "a\r\nb");
    assert_eq!(harness.app.value, "a\nb");
}

#[test]
fn input_methods_compose_after_trailing_spaces_in_multiline_inputs() {
    // At the end of a paragraph, the caret moves past a typed space.
    let mut harness = form("", true);
    harness.focus();
    harness.type_text("hello");
    let ime_x = |harness: &mut Harness<Form>| harness.frame().ime_area.unwrap().x;
    let before = ime_x(&mut harness);
    harness.type_text(" ");
    assert!(ime_x(&mut harness) > before, "the caret passes the space");
    harness.compose("ni");
    harness.type_text("你");
    assert_eq!(harness.app.value, "hello 你");

    // On a line of spaces, before a newline, and among spaces where a line wraps.
    let prefix = "a".repeat(28);
    let inside = [vec![Key::Up, Key::Home], vec![Key::Right; prefix.len() + 1]].concat();
    for (value, keys, composed) in [
        ("   ".to_owned(), vec![], "   你".to_owned()),
        (
            "hello \nworld".to_owned(),
            vec![Key::Up, Key::End],
            "hello 你\nworld".to_owned(),
        ),
        (
            format!("{prefix}   next"),
            inside,
            format!("{prefix} 你  next"),
        ),
    ] {
        let mut harness = form(&value, true);
        harness.focus();
        harness.keys(&keys);
        harness.compose("ni");
        harness.type_text("你");
        assert_eq!(harness.app.value, composed);
    }
}

/// A key pressed while an input method composes leaves the committed caret where it was.
#[test]
fn an_input_method_composition_keeps_the_committed_caret() {
    struct Editor(String);

    impl App for Editor {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.textarea(&mut self.0).mono().w(160).multiline(6).autofocus();
        }
    }

    let mut harness = Harness::new(Editor("abcd".into()));
    harness.frame();
    harness.compose("ni");
    harness.key(Key::Left);
    assert_eq!(harness.ctx.input.preedit, "ni");
    harness.type_text("你");
    assert_eq!(harness.app.0, "abcd你");
}
