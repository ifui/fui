//! 高亮随滚动裁剪、过滤消失与后方字段接住点击。

use super::*;

#[test]
fn the_highlight_stays_with_its_row_as_the_list_scrolls_and_clips() {
    const LONG: [(usize, &str); 16] = [
        (0, "Option 00"),
        (1, "Option 01"),
        (2, "Option 02"),
        (3, "Option 03"),
        (4, "Option 04"),
        (5, "Option 05"),
        (6, "Option 06"),
        (7, "Option 07"),
        (8, "Option 08"),
        (9, "Option 09"),
        (10, "Option 10"),
        (11, "Option 11"),
        (12, "Option 12"),
        (13, "Option 13"),
        (14, "Option 14"),
        (15, "Option 15"),
    ];

    struct Long {
        value: usize,
    }

    impl App for Long {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.button("Other");
            ui.combobox(&mut self.value, &LONG).w(200);
        }
    }

    let mut harness = Harness::with(Setup::new().size(400, 300).motion(true), Long { value: 0 });
    harness.click_at(harness.only(Role::ComboBox).center());
    harness.settle();
    let panel = harness.only(Role::ListBox).rect();
    let at = rect_center(panel);
    // The pointer rests in the list: it takes over the highlight only when it moves, so the
    // keyboard and the scrolls below leave the active option alone.
    harness.move_to(at);
    harness.settle();
    let on = harness
        .all(Role::ListBoxOption)
        .into_iter()
        .find(|row| row.rect().y <= at.1 && at.1 < row.rect().bottom())
        .and_then(|row| row.node.position_in_set())
        .expect("the pointer is over an option");
    for _ in on..8 {
        harness.key(Key::Down);
    }
    harness.settle();
    let active = harness.get(Role::ListBoxOption, "Option 08").rect();
    let x = active.x + 5.0;
    let span = |harness: &Harness<Long>| highlight(harness, x, panel.y, panel.bottom());
    assert_eq!(span(&harness), row_span(active));

    // Scrolling the list moves the highlight with its row at once.
    harness.scroll_at(at, 0.0, 28.0);
    let active = harness.get(Role::ListBoxOption, "Option 08").rect();
    assert_eq!(span(&harness), row_span(active));
    harness.scroll_at(at, 0.0, -28.0);
    let active = harness.get(Role::ListBoxOption, "Option 08").rect();
    assert_eq!(span(&harness), row_span(active));

    // A scroll while the highlight is moving carries it along with its rows.
    harness.key(Key::Down);
    harness.advance(Duration::from_millis(50));
    let moving = span(&harness).expect("the highlight is moving");
    let next = harness.get(Role::ListBoxOption, "Option 09").rect().y;
    harness.scroll_at(at, 0.0, 28.0);
    let moved = span(&harness).expect("the highlight is still shown");
    let next = next - harness.get(Role::ListBoxOption, "Option 09").rect().y;
    assert_ne!(next, 0.0, "the list scrolled");
    assert_eq!(moved.0, moving.0 - next);
    harness.advance(Duration::from_millis(400));
    let active = harness.get(Role::ListBoxOption, "Option 09").rect();
    assert_eq!(span(&harness), row_span(active));

    // Scrolled out of view, the highlight is clipped away with its row.
    harness.scroll_at(at, 0.0, -400.0);
    harness.settle();
    let panel = harness.only(Role::ListBox).rect();
    assert_eq!(highlight(&harness, x, panel.y, panel.bottom()), None);
}

#[test]
fn filtering_out_the_active_option_drops_the_highlight() {
    let mut harness = window(Page::default());
    open(&mut harness);
    let apple = harness.get(Role::ListBoxOption, "Apple").rect();
    let x = apple.x + 5.0;
    let panel = harness.only(Role::ListBox).rect();
    assert!(highlight(&harness, x, panel.y, panel.bottom()).is_some());
    harness.type_text("zz");
    harness.frame();
    assert!(options(&harness).is_empty());
    assert_eq!(highlight(&harness, x, panel.y, panel.bottom()), None);
}

#[test]
fn a_field_over_a_combobox_scrolled_out_of_view_takes_the_press() {
    #[derive(Default)]
    struct Scrolled {
        name: String,
        fruit: u8,
    }

    impl App for Scrolled {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.text_input(&mut self.name).w(200);
            ui.scroll().h(80).children(|ui| {
                ui.combobox(&mut self.fruit, &FRUITS).w(200);
                ui.column().h(200);
            });
        }
    }

    let mut harness = window(Scrolled::default());
    // The combobox scrolls up under the field.
    harness.scroll_at((50.0, 60.0), 0.0, 40.0);
    harness.click_at(harness.only(Role::TextInput).center());
    harness.type_text("Kiwi");
    assert_eq!(harness.app.name, "Kiwi");
}
