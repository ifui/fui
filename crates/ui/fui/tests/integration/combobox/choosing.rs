//! 方向键、点击选择、取消与恢复。

use super::*;

#[test]
fn han_queries_match_contiguous_text_in_mixed_labels() {
    #[derive(Default)]
    struct Picker(usize);

    impl App for Picker {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.button("Other");
            ui.combobox(
                &mut self.0,
                &[
                    (1, "工具Kit"),
                    (2, "工具CATALOG"),
                    (3, "工Tool具"),
                    (4, "Device工具Kit"),
                ],
            )
            .w(200);
        }
    }

    let mut harness = window(Picker::default());
    harness.click_at(harness.only(Role::ComboBox).center());
    harness.frame();

    let preedit = "gongju";
    assert!(harness.compose(preedit).ime);
    assert_eq!(harness.only(Role::ListBox).node.size_of_set(), Some(4));
    harness.compose("");

    harness.type_text("工具");
    assert_eq!(
        options(&harness),
        ["工具Kit", "工具CATALOG", "Device工具Kit"]
    );
    harness.type_text("kIT");
    assert_eq!(options(&harness), ["工具Kit", "Device工具Kit"]);
    harness.key(Key::Down);
    harness.key(Key::Enter);
    assert_eq!(harness.app.0, 4);
}

#[test]
fn arrows_move_through_the_matches_and_enter_chooses() {
    let mut harness = window(Page::default());
    open(&mut harness);
    harness.type_text("a");
    harness.frame();
    assert_eq!(options(&harness), ["Apple", "Apricot", "Banana", "Grape"]);
    harness.key(Key::Down);
    harness.key(Key::Down);
    harness.key(Key::Up);
    harness.key(Key::Enter);
    assert_eq!((harness.app.fruit, harness.app.changes), (2, 1));
    let node = harness.only(Role::ComboBox).node;
    assert_eq!(
        (node.value(), node.is_expanded()),
        (Some("Apricot"), Some(false))
    );
    assert!(
        options(&harness).is_empty(),
        "the list closes after a selection"
    );
    // Focus stays: an arrow shows every option again, with the current one highlighted.
    harness.key(Key::Down);
    harness.frame();
    assert_eq!(options(&harness).len(), 5);
    assert_eq!(
        harness.app.fruit, 2,
        "the arrow that opens it does not move"
    );
    harness.key(Key::Down);
    harness.key(Key::Enter);
    assert_eq!(harness.app.fruit, 3);
}

#[test]
fn clicking_an_option_chooses_it() {
    let mut harness = window(Page::default());
    open(&mut harness);
    harness.click(Role::ListBoxOption, "Cherry");
    harness.frame();
    assert_eq!((harness.app.fruit, harness.app.changes), (4, 1));
    open(&mut harness);
    let selected: Vec<_> = (harness.all(Role::ListBoxOption).into_iter())
        .filter(|option| option.node.is_selected() == Some(true))
        .map(|option| option.name().unwrap().to_owned())
        .collect();
    assert_eq!(selected, ["Cherry"]);
    // Choosing the same option is not a change.
    harness.click(Role::ListBoxOption, "Cherry");
    harness.frame();
    assert_eq!(harness.app.changes, 1);
}

#[test]
fn escape_and_a_press_outside_close_it_without_choosing() {
    let mut harness = window(Page::default());
    open(&mut harness);
    harness.type_text("ban");
    harness.key(Key::Escape);
    harness.frame();
    assert!(options(&harness).is_empty());
    assert_eq!(harness.app.fruit, 0);
    open(&mut harness);
    assert_eq!(options(&harness).len(), 5);
    harness.click(Role::Button, "Other");
    harness.frame();
    assert!(options(&harness).is_empty());
    assert_eq!((harness.app.fruit, harness.app.changes), (0, 0));
}

#[test]
fn typing_in_the_closed_field_opens_the_list() {
    let mut harness = window(Page::default());
    harness.key(Key::Tab);
    harness.key(Key::Tab);
    assert_eq!(harness.only(Role::ComboBox).node.is_expanded(), Some(false));
    harness.type_text("ch");
    harness.frame();
    assert_eq!(options(&harness), ["Cherry"]);
    harness.key(Key::Enter);
    assert_eq!(harness.app.fruit, 4);
    assert_eq!(harness.only(Role::ComboBox).node.value(), Some("Cherry"));
}

#[test]
fn closing_without_choosing_puts_the_chosen_option_back() {
    let mut harness = window(Page {
        fruit: 3,
        ..Page::default()
    });
    open(&mut harness);
    // The chosen text is selected, so typing replaces it; every option shows until then.
    assert_eq!(options(&harness).len(), 5);
    harness.type_text("gr");
    harness.frame();
    assert_eq!(harness.only(Role::ComboBox).node.value(), Some("gr"));
    harness.key(Key::Escape);
    harness.frame();
    assert_eq!(harness.only(Role::ComboBox).node.value(), Some("Banana"));
    assert_eq!((harness.app.fruit, harness.app.changes), (3, 0));
    // Closing the list leaves the keyboard in the field.
    assert_eq!(harness.focused(), Some(harness.only(Role::ComboBox)));
}
