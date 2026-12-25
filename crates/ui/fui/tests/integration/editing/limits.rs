//! 输入上限、可清除图标与无障碍设值限制。

use super::*;

/// The limit counts characters; replacing a selection frees room.
#[test]
fn max_length_stops_typing_and_pasting_at_the_limit() {
    let mut harness = form("中文", false);
    harness.app.max_length = Some(4);
    harness.focus();
    harness.type_text("abc");
    assert_eq!(
        harness.app.value, "中文ab",
        "room for only two more characters"
    );
    let changes = harness.app.changed;
    harness.type_text("x");
    assert_eq!(
        (harness.app.value.as_str(), harness.app.changed),
        ("中文ab", changes)
    );
    harness.shift_keys(&[Key::Left, Key::Left]);
    harness.type_text("xyz");
    assert_eq!(harness.app.value, "中文xy");
    // Already overlong text stays; it only cannot grow.
    harness.app.value = "已经超过四个字".into();
    harness.frame();
    harness.keys(&[Key::End]);
    harness.type_text("!");
    assert_eq!(harness.app.value, "已经超过四个字");
    harness.keys(&[Key::Backspace]);
    assert_eq!(harness.app.value, "已经超过四个");
}

/// Clicks land on the right character beside the icon. The clear button shows only with text,
/// empties it, reports a change and keeps focus.
#[test]
fn inputs_with_an_icon_can_be_cleared() {
    use fui::accesskit::Role;
    let mut harness = form("alpha beta", false);
    let plain = harness.app.input;
    harness.app.search = true;
    harness.frame();
    harness.frame();
    let r = harness.app.input;
    assert!(
        r.x > plain.x + 10.0 && r.right() < plain.right() - 10.0,
        "both sides make room"
    );
    harness.single_click((r.x + 1.0, r.y + 12.0));
    harness.type_text(">");
    assert_eq!(harness.app.value, ">alpha beta");
    // Clicking the icon also focuses.
    harness.keys(&[Key::Escape]);
    harness.single_click((plain.x + 12.0, r.y + 12.0));
    harness.keys(&[Key::SelectAll]);
    harness.type_text("abc");
    assert_eq!(harness.app.value, "abc");

    let clear =
        |harness: &Harness<Form>| harness.find(Role::Button, "Clear").map(|clear| clear.center());
    let changes = harness.app.changed;
    let at = clear(&harness).expect("clear button shown when there is text");
    harness.single_click(at);
    assert_eq!(harness.app.value, "");
    assert_eq!(harness.app.changed, changes + 1);
    assert!(
        clear(&harness).is_none(),
        "clear button disappears once empty"
    );
    harness.type_text("x");
    assert_eq!(harness.app.value, "x", "focus stays in the input");
}
