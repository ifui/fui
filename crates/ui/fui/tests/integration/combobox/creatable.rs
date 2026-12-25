//! 创建新选项与字段点击归属。

use super::*;

/// Tags the user may create: the app adds each one to its options and chooses it.
#[derive(Default)]
struct Tags {
    known: Vec<(String, String)>,
    chosen: Vec<String>,
    created: Option<String>,
    made: Vec<String>,
}

impl App for Tags {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.button("Other");
        ui.multi_combobox(&mut self.chosen, &self.known)
            .creatable(&mut self.created)
            .changed();
        if let Some(name) = self.created.take() {
            self.known.push((name.clone(), name.clone()));
            self.chosen.push(name.clone());
            self.made.push(name);
        }
    }
}

#[test]
fn a_typed_text_that_matches_no_option_is_offered_as_a_new_one() {
    let known = ["Apple", "Apricot"].map(|name| (name.to_owned(), name.to_owned()));
    let mut harness = window(Tags {
        known: known.into(),
        ..Tags::default()
    });
    open(&mut harness);
    // Text that names an option, whatever its case, offers nothing: Enter chooses the option.
    harness.type_text("APPLE");
    harness.frame();
    assert_eq!(options(&harness), ["Apple"]);
    harness.key(Key::Enter);
    assert_eq!((harness.app.chosen.len(), harness.app.made.len()), (1, 0));
    // Text some options contain adds a row after them, reached with the arrow keys.
    harness.type_text("ap");
    harness.frame();
    assert_eq!(options(&harness), ["Apple", "Apricot", "Create “ap”"]);
    harness.key(Key::Down);
    harness.key(Key::Down);
    harness.key(Key::Enter);
    harness.frame();
    assert_eq!(harness.app.made, ["ap"]);
    // The field is cleared and the list stays open with the new option in it.
    assert_eq!(harness.only(Role::ComboBox).node.value(), None);
    assert_eq!(options(&harness), ["Apple", "Apricot", "ap"]);
    // With no match the row is the only one, the spaces around the text are left out, and a
    // click is as good as Enter.
    harness.type_text(" Fig ");
    harness.frame();
    assert_eq!(options(&harness), ["Create “Fig”"]);
    harness.key(Key::Enter);
    harness.type_text("Kiwi");
    harness.frame();
    harness.click(Role::ListBoxOption, "Create “Kiwi”");
    harness.frame();
    assert_eq!(harness.app.made, ["ap", "Fig", "Kiwi"]);
}

#[test]
fn a_click_on_the_arrow_or_a_check_is_on_the_field_or_its_option() {
    let mut harness = window(Many::default());
    // The arrow is past the end of the text, and a check at the end of its option.
    let text = harness.only(Role::ComboBox).node.bounds().unwrap();
    harness.click_at((text.x1 as f32 + 13.0, (text.y0 + text.y1) as f32 / 2.0));
    assert_eq!(harness.only(Role::ComboBox).node.is_expanded(), Some(true));
    harness.click(Role::ListBoxOption, "Banana");
    harness.frame();
    let option = harness.get(Role::ListBoxOption, "Banana").node.bounds().unwrap();
    harness.click_at((
        option.x1 as f32 - 13.0,
        (option.y0 + option.y1) as f32 / 2.0,
    ));
    assert!(harness.app.fruits.is_empty());
}
