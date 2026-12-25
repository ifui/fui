//! 长列表懒构建、跟随键盘与高亮移动。

use super::*;

struct NumberedLabel {
    number: usize,
    formats: Cell<usize>,
}

impl fmt::Display for NumberedLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.formats.set(self.formats.get() + 1);
        write!(f, "Option {}", self.number)
    }
}

/// A combobox of a thousand options.
struct Thousand {
    value: usize,
    options: Vec<(usize, NumberedLabel)>,
}

impl App for Thousand {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.button("Other");
        ui.combobox(&mut self.value, &self.options).w(200);
    }
}

#[test]
fn a_long_list_builds_and_formats_the_options_near_view_and_follows_the_keyboard() {
    let options = (0..1000)
        .map(|i| {
            (
                i,
                NumberedLabel {
                    number: i,
                    formats: Cell::new(0),
                },
            )
        })
        .collect();
    let mut harness = window(Thousand { value: 0, options });
    harness.click_at(harness.only(Role::ComboBox).center());
    harness.frame();
    assert_eq!(harness.only(Role::ListBox).node.size_of_set(), Some(1000));
    for (_, label) in &harness.app.options {
        label.formats.set(0);
    }
    harness.frame();
    let formats: usize = harness.app.options.iter().map(|(_, label)| label.formats.get()).sum();
    assert!(formats < 60, "formatted {formats} labels");

    let built = |harness: &Harness<Thousand>| harness.all(Role::ListBoxOption).len();
    assert!(built(&harness) < 60, "built {} options", built(&harness));
    for _ in 0..100 {
        harness.key(Key::Down);
    }
    assert!(built(&harness) < 60);
    assert_eq!(
        harness.get(Role::ListBoxOption, "Option 100").node.position_in_set(),
        Some(100)
    );
    harness.key(Key::Enter);
    assert_eq!(harness.app.value, 100);

    // Opening with a selection further down and then clearing a query both restore all rows.
    harness.key(Key::Down);
    assert_eq!(
        harness.get(Role::ListBoxOption, "Option 100").node.is_selected(),
        Some(true)
    );
    harness.type_text("999");
    harness.frame();
    assert_eq!(harness.only(Role::ListBox).node.size_of_set(), Some(1));
    for _ in 0..3 {
        harness.key(Key::Backspace);
    }
    assert_eq!(harness.only(Role::ListBox).node.size_of_set(), Some(1000));
    harness.app.options.clear();
    harness.frame();
    assert_eq!(harness.only(Role::ListBox).node.size_of_set(), Some(0));
    harness.key(Key::Enter);
    assert_eq!(harness.app.value, 100);
}

#[test]
fn the_highlight_follows_the_active_option() {
    let mut harness = window(Page::default());
    open(&mut harness);
    let apple = harness.get(Role::ListBoxOption, "Apple").rect();
    let apricot = harness.get(Role::ListBoxOption, "Apricot").rect();
    let (x, top, bottom) = (apple.x + 5.0, apple.y - 2.0, apricot.bottom() + 2.0);
    assert_eq!(highlight(&harness, x, top, bottom), row_span(apple));
    harness.key(Key::Down);
    assert_eq!(highlight(&harness, x, top, bottom), row_span(apricot));
}

#[test]
fn enter_chooses_the_active_option_before_the_highlight_arrives() {
    let mut harness = Harness::with(Setup::new().size(400, 300).motion(true), Page::default());
    open(&mut harness);
    harness.settle();
    let apple = harness.get(Role::ListBoxOption, "Apple").rect();
    let x = apple.x + 5.0;
    let span =
        |harness: &Harness<Page>| highlight(harness, x, apple.y - 2.0, apple.bottom() + 60.0);
    assert_eq!(span(&harness), row_span(apple));
    harness.key(Key::Down);
    assert_eq!(span(&harness), row_span(apple), "no time passed yet");
    harness.key(Key::Enter);
    assert_eq!(harness.app.fruit, 2, "Enter chose the active option");
}

#[test]
fn reversing_retargets_the_highlight_from_where_it_is() {
    let mut harness = Harness::with(Setup::new().size(400, 300).motion(true), Page::default());
    open(&mut harness);
    harness.settle();
    let apple = harness.get(Role::ListBoxOption, "Apple").rect();
    let apricot = harness.get(Role::ListBoxOption, "Apricot").rect();
    let x = apple.x + 5.0;
    let span =
        |harness: &Harness<Page>| highlight(harness, x, apple.y - 40.0, apricot.bottom() + 40.0);
    harness.key(Key::Down);
    harness.advance(Duration::from_millis(50));
    let moving = span(&harness).expect("the highlight is moving");
    assert!(
        moving.0 > apple.y && moving.0 < apricot.y,
        "between rows: {moving:?}"
    );
    harness.key(Key::Up);
    assert_eq!(
        span(&harness),
        Some(moving),
        "it carries on from where it is"
    );
    harness.advance(Duration::from_millis(400));
    assert_eq!(span(&harness), row_span(apple));
}
