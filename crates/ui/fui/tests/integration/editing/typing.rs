//! 输入框的多行编辑、选择与剪贴板基础操作。

use super::*;

/// Three inputs; Enter in the first sends its text and empties it.
#[derive(Default)]
struct Chat {
    inputs: [String; 3],
    sent: Vec<String>,
}

impl App for Chat {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20).gap(10).w(320)).children(|ui| {
            let [first, second, third] = &mut self.inputs;
            if ui.text_input(first).autofocus().response().submitted() {
                self.sent.push(std::mem::take(first));
            }
            ui.text_input(second);
            ui.text_input(third);
        });
    }
}

#[test]
fn text_typed_after_tab_goes_to_the_next_input() {
    let mut harness = window(Chat::default());
    for (i, text) in ["a", "b", "c"].into_iter().enumerate() {
        if i > 0 {
            harness.ctx.input.push_key(Key::Tab);
        }
        harness.ctx.input.text.push_str(text);
    }
    harness.frame();
    assert_eq!(harness.app.inputs, ["a", "b", "c"]);
}

#[test]
fn text_typed_after_enter_follows_what_enter_did() {
    let mut harness = window(Chat::default());
    harness.ctx.input.text.push_str("hi");
    harness.ctx.input.push_key(Key::Enter);
    harness.type_text("x");
    assert_eq!(
        (harness.app.sent.as_slice(), harness.app.inputs[0].as_str()),
        (&["hi".to_owned()][..], "x")
    );
}

#[test]
fn shift_arrows_select_and_words_move_by_word() {
    let mut harness = form("hello big world", false);
    harness.focus();
    // Select the last word and type over it.
    harness.shift_keys(&[Key::WordLeft]);
    harness.type_text("there");
    assert_eq!(harness.app.value, "hello big there");
    // Selects the r.
    harness.keys(&[Key::Left, Key::Left]);
    harness.shift_keys(&[Key::Right]);
    harness.keys(&[Key::Backspace]);
    assert_eq!(harness.app.value, "hello big thee");
}

#[test]
fn copy_and_cut_fill_the_clipboard_and_paste_flattens_newlines() {
    let mut harness = form("剪切这几个字", false);
    harness.focus();
    harness.shift_keys(&[Key::Left, Key::Left, Key::Left]);
    let copied = harness.keys(&[Key::Copy]).clipboard;
    assert_eq!(copied.as_deref(), Some("几个字"));
    assert_eq!(
        harness.app.value, "剪切这几个字",
        "copying leaves the text unchanged"
    );
    let cut = harness.keys(&[Key::Cut]).clipboard;
    assert_eq!(cut.as_deref(), Some("几个字"));
    assert_eq!(harness.app.value, "剪切这");
    // Without a selection, Copy and Cut do nothing.
    assert_eq!(harness.keys(&[Key::Copy, Key::Cut]).clipboard, None);
    // Pasted newlines become spaces in a single-line input.
    harness.type_text("第一行\n第二行");
    assert_eq!(harness.app.value, "剪切这第一行 第二行");
}

#[test]
fn clicking_places_the_caret_and_double_click_selects_a_word() {
    let mut harness = form("alpha beta", false);
    let r = harness.app.input;
    harness.single_click((r.x + 11.0, r.y + 12.0));
    harness.type_text(">");
    assert_eq!(harness.app.value, ">alpha beta");
    let at = (r.x + 10.0 + 60.0, r.y + 12.0);
    harness.single_click(at);
    harness.advance(Duration::from_millis(100));
    harness.click_at(at);
    harness.type_text("gamma");
    assert_eq!(harness.app.value, ">alpha gamma");
}

#[test]
fn long_text_scrolls_to_keep_the_caret_visible() {
    let mut harness = form("", false);
    harness.focus();
    harness.type_text(&"很长的一行文字".repeat(10));
    harness.frame();
    let ime = harness.frame().ime_area.unwrap();
    let r = harness.app.input;
    assert!(ime.x > r.x && ime.x < r.right(), "{ime:?} {r:?}");
    harness.keys(&[Key::Home]);
    let ime = harness.frame().ime_area.unwrap();
    assert!(ime.x < r.x + 20.0, "{ime:?}");
}

#[test]
fn multiline_inputs_insert_newlines_and_move_between_lines() {
    let mut harness = form("", true);
    assert!(
        harness.app.input.h > 60.0,
        "three lines tall: {:?}",
        harness.app.input
    );
    harness.focus();
    harness.type_text("第一行");
    harness.keys(&[Key::Enter]);
    harness.type_text("第二行");
    assert_eq!(harness.app.value, "第一行\n第二行");
    // The text lands near the end of the first line.
    harness.keys(&[Key::Up]);
    harness.keys(&[Key::End]);
    harness.type_text("！");
    assert_eq!(harness.app.value, "第一行！\n第二行");
    harness.keys(&[Key::Down, Key::Home]);
    harness.type_text("→");
    assert_eq!(harness.app.value, "第一行！\n→第二行");
}
