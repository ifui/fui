//! 指针点击、焦点与输入框编辑。

use super::*;

#[test]
fn click_counts_once_and_needs_release_on_target() {
    let mut harness = large(Form::default());
    harness.frame();
    harness.frame();
    let at = harness.get(Role::Button, "按钮").center();
    harness.click_at(at);
    harness.frame();
    assert_eq!(harness.app.clicks, 1);

    harness.press_at(at);
    harness.release_at((590.0, 390.0));
    assert_eq!(harness.app.clicks, 1);
}

#[test]
fn input_takes_focus_and_edits_by_grapheme() {
    let mut harness = large(Form::default());
    harness.frame();
    harness.frame();
    let at = harness.only(Role::TextInput).center();
    harness.click_at(at);

    let out = harness.type_text("ab👍🏽c");
    assert!(out.ime, "ime is enabled while focused");
    assert!(out.ime_area.is_some());
    assert_eq!(harness.app.name, "ab👍🏽c");

    // Backspace deletes a whole grapheme cluster.
    harness.ctx.input.keys.extend([Key::Left, Key::Backspace]);
    harness.frame();
    assert_eq!(harness.app.name, "abc");
    harness.type_text("中");
    assert_eq!(harness.app.name, "ab中c");

    harness.key(Key::Enter);
    assert_eq!(harness.app.submitted, 1);

    harness.key(Key::Escape);
    assert!(!harness.frame().ime, "escape releases focus");
}

#[test]
fn clicking_elsewhere_drops_focus() {
    let mut harness = large(Form::default());
    harness.frame();
    harness.frame();
    let at = harness.only(Role::TextInput).center();
    harness.click_at(at);
    assert!(harness.frame().ime);
    harness.click_at((590.0, 390.0));
    assert!(!harness.frame().ime);
    harness.type_text("x");
    assert_eq!(harness.app.name, "", "typing is ignored without focus");
}

/// A touch tap presses and releases in one frame, then the finger leaves.
fn tap(harness: &mut Harness<Form>, at: (f32, f32)) -> bool {
    harness.ctx.input.pointer = Some(at);
    (harness.ctx.input.pressed, harness.ctx.input.released) = (true, true);
    harness.frame();
    harness.leave().ime
}

#[test]
fn tapping_elsewhere_drops_focus() {
    let mut harness = large(Form::default());
    harness.frame();
    harness.frame();
    let at = harness.only(Role::TextInput).center();
    assert!(tap(&mut harness, at));
    assert!(!tap(&mut harness, (590.0, 390.0)));
}
