//! 光标移动、拖拽选择、掩码、只读与输入法请求。

use super::*;

/// Up and Down keep the caret's column across short rows until another move or edit sets it aside.
#[test]
fn vertical_moves_keep_the_preferred_column() {
    let mut harness = Harness::new(Area {
        text: "12345678\nx\n12345678".into(),
        ..Area::default()
    });
    harness.frame();
    assert_eq!(harness.app.selection.unwrap().caret, 19);
    harness.key(Key::Up);
    assert_eq!(harness.app.selection.unwrap().caret, 10);
    harness.key(Key::Up);
    assert_eq!(harness.app.selection.unwrap().caret, 8);
    harness.key(Key::Down);
    assert_eq!(harness.app.selection.unwrap().caret, 10);
    harness.key(Key::Down);
    assert_eq!(harness.app.selection.unwrap().caret, 19);
    // Shift extends the selection through the short row at the remembered column.
    harness.key(Key::Up);
    harness.hold_shift(true);
    harness.key(Key::Up);
    harness.hold_shift(false);
    let selected = harness.app.selection.unwrap();
    assert_eq!((selected.anchor, selected.caret), (10, 8));
    // A horizontal move sets the column aside, so Up from the short row's end stays there.
    harness.key(Key::Right);
    harness.key(Key::Up);
    assert_eq!(harness.app.selection.unwrap().caret, 1);

    // An edit sets it aside too: the column is taken again from the caret it leaves.
    let mut harness = Harness::new(Area {
        text: "12345678\nx\n12345678".into(),
        ..Area::default()
    });
    harness.frame();
    harness.key(Key::Up);
    harness.type_text("y");
    harness.key(Key::Up);
    assert_eq!(harness.app.selection.unwrap().caret, 2);

    // So does a pointer press, which places the caret at the start of the first row.
    let mut harness = Harness::new(Area {
        text: "12345678\n12345678\n12345678".into(),
        ..Area::default()
    });
    harness.frame();
    harness.key(Key::Up);
    let r = harness.app.input;
    harness.click_at((r.x + 4.0, r.y + 12.0));
    harness.key(Key::Down);
    assert_eq!(harness.app.selection.unwrap().caret, 9);
}

/// Lines kept from the last frame follow an edit that rewraps the paragraph above.
#[test]
fn moving_between_lines_follows_edits_that_rewrap() {
    let mut harness = form("top\nbottom", true);
    harness.focus();
    harness.type_text(&" wrapped".repeat(30));
    harness.keys(&[Key::Down; 12]);
    harness.keys(&[Key::Home]);
    harness.type_text("→");
    assert!(
        harness.app.value.ends_with("\n→bottom"),
        "{:?}",
        harness.app.value
    );
    harness.keys(&[Key::Up; 12]);
    harness.keys(&[Key::Home]);
    harness.type_text("↑");
    assert!(
        harness.app.value.starts_with("↑top wrapped"),
        "{:?}",
        harness.app.value
    );
}

#[test]
fn dragging_selects_text() {
    let mut harness = form("drag to select", false);
    let r = harness.app.input;
    let y = r.y + 12.0;
    harness.press_at((r.x + 11.0, y));
    // Dragging past the right edge selects to the end.
    harness.move_to((r.right() + 40.0, y));
    harness.release();
    harness.type_text("x");
    assert_eq!(harness.app.value, "x");
}

#[test]
fn passwords_are_masked_and_cannot_be_copied() {
    use fui::accesskit::Role;
    let mut harness = form("密码ab", false);
    harness.app.password = true;
    harness.frame();
    let shown = |harness: &Harness<Form>| {
        harness.only(Role::PasswordInput).node.value().unwrap().to_owned()
    };
    assert_eq!(
        shown(&harness),
        "••••",
        "one dot per character, hidden from assistive technology too"
    );
    harness.focus();
    harness.type_text("c");
    assert_eq!(
        (harness.app.value.as_str(), shown(&harness).as_str()),
        ("密码abc", "•••••")
    );
    harness.keys(&[Key::SelectAll]);
    assert_eq!(harness.keys(&[Key::Copy]).clipboard, None);
    let cut = harness.keys(&[Key::Cut]).clipboard;
    assert_eq!((cut, harness.app.value.as_str()), (None, "密码abc"));
    // Arrows move by characters.
    harness.keys(&[Key::End, Key::Left, Key::Left, Key::Left, Key::Backspace]);
    assert_eq!(harness.app.value, "密abc");
    let r = harness.app.input;
    harness.single_click((r.x + 11.0, r.y + 12.0));
    harness.type_text("<");
    harness.single_click((r.right() - 4.0, r.y + 12.0));
    harness.type_text(">");
    assert_eq!(harness.app.value, "<密abc>");
    // A double click selects everything, not a word.
    harness.app.value = "one two".into();
    harness.frame();
    harness.single_click((r.x + 14.0, r.y + 12.0));
    harness.advance(Duration::from_millis(100));
    harness.click_at((r.x + 14.0, r.y + 12.0));
    harness.type_text("x");
    assert_eq!(harness.app.value, "x");
    harness.app.value = "a".repeat(200);
    harness.frame();
    assert_eq!(shown(&harness).chars().count(), 200);
    harness.keys(&[Key::End]);
    harness.type_text("b");
    assert!(harness.app.value.ends_with("ab") && harness.app.value.len() == 201);
}

/// A paste is reported once, with the text the clipboard held or without, as when it held an
/// image; a read-only input takes none.
#[test]
fn pastes_are_reported_with_or_without_text() {
    let mut harness = form("", false);
    harness.focus();
    harness.shortcut(Shortcut::command('v'));
    assert_eq!((harness.app.pasted, harness.app.changed), (1, 0));
    harness.ctx.input.shortcuts.push(Shortcut::command('v'));
    harness.type_text("粘贴");
    assert_eq!(
        (harness.app.pasted, harness.app.value.as_str()),
        (2, "粘贴")
    );
    harness.app.read_only = true;
    harness.shortcut(Shortcut::command('v'));
    assert_eq!(harness.app.pasted, 2);
}

/// Focus, selection and copy work; nothing changes the text.
#[test]
fn read_only_inputs_can_be_copied_but_not_changed() {
    use fui::accesskit::Role;
    let mut harness = form("只读的内容", false);
    harness.app.read_only = true;
    harness.frame();
    assert!(harness.only(Role::TextInput).node.is_read_only());
    harness.focus();
    harness.type_text("新");
    harness.keys(&[Key::Backspace, Key::Delete, Key::Enter]);
    harness.keys(&[Key::SelectAll]);
    let cut = harness.keys(&[Key::Cut]).clipboard;
    assert_eq!((cut, harness.app.changed), (None, 0));
    harness.type_text("替换");
    assert_eq!(harness.app.value, "只读的内容");
    let copied = harness.keys(&[Key::Copy]).clipboard;
    assert_eq!(copied.as_deref(), Some("只读的内容"));
}

#[test]
fn only_an_editable_input_asks_for_the_input_method() {
    use fui::accesskit::Role;
    let mut harness = form("ab", false);
    harness.focus();
    let out = harness.frame();
    assert!(
        out.ime && out.ime_area.is_some(),
        "an editable input enables the IME"
    );

    harness.app.read_only = true;
    let out = harness.frame();
    assert!(
        !out.ime && out.ime_area.is_none(),
        "a read-only input leaves the IME off"
    );
    assert_eq!(
        harness.focused(),
        Some(harness.only(Role::TextInput)),
        "it keeps focus"
    );
    let drawn = |harness: &mut Harness<Form>| {
        harness.frame();
        harness.snapshot().pixels.clone()
    };
    let before = drawn(&mut harness);
    harness.compose("nihao");
    assert_eq!(drawn(&mut harness), before, "composition does not show");
    harness.app.read_only = false;
    let editable = drawn(&mut harness);
    harness.compose("");
    assert_ne!(
        drawn(&mut harness),
        editable,
        "but does in an editable input"
    );
    harness.app.read_only = true;
    harness.keys(&[Key::SelectAll]);
    let copied = harness.keys(&[Key::Copy]).clipboard;
    assert_eq!(copied.as_deref(), Some("ab"), "it can still be copied");
}
