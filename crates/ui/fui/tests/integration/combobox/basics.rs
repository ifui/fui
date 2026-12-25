//! 占位符、惰性格式化与忽略大小写过滤。

use super::*;

#[test]
fn it_shows_the_placeholder_until_a_value_matches() {
    let mut harness = window(Page::default());
    let node = harness.only(Role::ComboBox).node;
    assert_eq!((node.value(), node.placeholder()), (None, Some("Pick")));
    assert_eq!(node.is_expanded(), Some(false));
    harness.app.fruit = 3;
    harness.frame();
    assert_eq!(harness.only(Role::ComboBox).node.value(), Some("Banana"));
}

#[test]
fn a_closed_unfocused_combobox_skips_match_formatting() {
    struct Label {
        text: &'static str,
        formats: Cell<usize>,
    }

    impl fmt::Display for Label {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            self.formats.set(self.formats.get() + 1);
            f.write_str(self.text)
        }
    }

    struct Picker {
        selected: Vec<u8>,
        multiple: bool,
        width: Option<Sizing>,
        options: [(u8, Label); 2],
    }

    impl App for Picker {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().w(260).children(|ui| {
                let field = if self.multiple {
                    ui.multi_combobox(&mut self.selected, &self.options)
                } else {
                    ui.combobox(&mut self.selected[0], &self.options)
                };
                field.when_some(self.width, |field, width| field.w(width));
            });
        }
    }

    for (width, multiple, formats) in [
        (Some(Sizing::Fixed(200.0)), false, 0),
        (Some(Sizing::FILL), false, 0),
        (Some(Sizing::Percent(0.75)), false, 0),
        (None, true, 0),
        (None, false, 1), // Automatic width still checks its measurement cache.
    ] {
        let mut harness = window(Picker {
            selected: vec![1],
            multiple,
            width,
            options: [(1, "Apple"), (2, "Pear")].map(|(id, text)| {
                (
                    id,
                    Label {
                        text,
                        formats: Cell::new(0),
                    },
                )
            }),
        });
        harness.app.options[1].1.formats.set(0);
        harness.frame();
        let field = harness.only(Role::ComboBox);
        assert_eq!(field.node.is_expanded(), Some(false));
        assert_eq!(
            harness.app.options[1].1.formats.get(),
            formats,
            "unselected label formats with width {width:?}, multiple: {multiple}"
        );

        harness.app.options[1].1.text = "Green pear";
        harness.click_at(field.center());
        harness.frame();
        harness.click(Role::ListBoxOption, "Green pear");
        let expected: &[u8] = if multiple { &[1, 2] } else { &[2] };
        assert_eq!(harness.app.selected, expected);
    }
}

#[test]
fn typing_filters_the_options_ignoring_case() {
    let mut harness = window(Page::default());
    open(&mut harness);
    assert_eq!(harness.only(Role::ComboBox).node.is_expanded(), Some(true));
    assert_eq!(options(&harness).len(), 5);
    harness.type_text("AP");
    harness.frame();
    assert_eq!(options(&harness), ["Apple", "Apricot", "Grape"]);
    harness.type_text("r");
    harness.frame();
    assert_eq!(options(&harness), ["Apricot"]);
    harness.type_text("zz");
    harness.frame();
    assert!(options(&harness).is_empty());
    harness.get(Role::Label, "No results");
    assert_eq!(
        (harness.app.fruit, harness.app.changes),
        (0, 0),
        "filtering does not change the value"
    );
}
