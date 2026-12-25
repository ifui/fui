//! 多选、同帧键入和输入法组合。

use super::*;

#[test]
fn several_options_are_chosen_and_removed() {
    let mut harness = window(Many::default());
    let field = harness.only(Role::ComboBox);
    assert_eq!(field.node.placeholder(), Some("Pick"));
    harness.click_at(field.center());
    harness.frame();
    harness.click(Role::ListBoxOption, "Banana");
    harness.frame();
    // The list stays open for the next one.
    harness.click(Role::ListBoxOption, "Apple");
    harness.frame();
    assert_eq!(
        (harness.app.fruits.clone(), harness.app.changes),
        (vec![3, 1], 2)
    );
    assert_eq!(harness.only(Role::ComboBox).node.is_expanded(), Some(true));
    // Typing filters, Enter chooses, and the text is cleared for the next search.
    harness.type_text("gr");
    harness.frame();
    harness.key(Key::Enter);
    harness.frame();
    assert_eq!(harness.app.fruits, [3, 1, 5]);
    assert_eq!(harness.only(Role::ComboBox).node.value(), None);
    // Choosing a chosen option removes it.
    harness.click(Role::ListBoxOption, "Apple");
    harness.frame();
    assert_eq!(harness.app.fruits, [3, 5]);
    // Backspace in the empty field removes the last one.
    harness.key(Key::Backspace);
    assert_eq!(harness.app.fruits, [3]);
    // Each chosen option has a button that removes it.
    let remove = (harness.all(Role::Button).into_iter())
        .find(|button| button.node.description() == Some("Banana"));
    harness.click_at(remove.expect("a button to remove Banana").center());
    harness.frame();
    assert!(harness.app.fruits.is_empty());
    assert_eq!(harness.only(Role::ComboBox).node.is_expanded(), Some(true));
    assert_eq!(harness.app.changes, 6);
}

/// Text and a list key in one frame act in the order they arrived, whether the list was open.
#[test]
fn typed_text_and_a_list_key_in_one_frame_act_in_order() {
    let mut harness = window(Many {
        fruits: vec![1],
        changes: 0,
    });
    harness.click_at(harness.only(Role::ComboBox).center());
    harness.frame();
    harness.ctx.input.text.push_str("Grape");
    harness.ctx.input.push_key(Key::Enter);
    harness.frame();
    assert_eq!(harness.app.fruits, [1, 5]);

    // The closed field opens on the text and Enter chooses from the filtered list.
    let mut harness = window(Many {
        fruits: vec![1],
        changes: 0,
    });
    harness.click_at(harness.only(Role::ComboBox).center());
    harness.frame();
    harness.key(Key::Escape);
    harness.frame();
    assert_eq!(harness.only(Role::ComboBox).node.is_expanded(), Some(false));
    harness.ctx.input.text.push_str("Grape");
    harness.ctx.input.push_key(Key::Enter);
    harness.frame();
    assert_eq!(harness.app.fruits, [1, 5]);
}

/// An input method's composition keeps the chosen options until it ends.
#[test]
fn an_input_method_composition_leaves_the_chosen_options_alone() {
    for key in [Key::Backspace, Key::Enter] {
        let mut harness = window(Many {
            fruits: vec![1],
            changes: 0,
        });
        harness.click_at(harness.only(Role::ComboBox).center());
        harness.frame();
        assert_eq!(harness.only(Role::ComboBox).node.is_expanded(), Some(true));
        harness.compose("ni");
        harness.key(key);
        assert_eq!(harness.ctx.input.preedit, "ni");
        assert_eq!(harness.app.fruits, [1]);
    }
}
