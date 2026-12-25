//! 日期选择器显示、关闭与键盘操作。

use super::*;

struct Picker {
    day: Option<Date>,
    changes: u32,
}

impl App for Picker {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.button("Other");
        let picker = ui.date_picker(&mut self.day);
        self.changes += u32::from(picker.changed());
    }
}

fn open(harness: &mut Harness<Picker>) {
    harness.click_at(harness.only(Role::ComboBox).center());
    harness.frame();
}

#[test]
fn the_picker_shows_the_date_and_closes_on_a_choice() {
    let mut harness = window(Picker {
        day: None,
        changes: 0,
    });
    let node = harness.only(Role::ComboBox).node;
    assert_eq!(
        (node.value(), node.placeholder()),
        (None, Some("Pick a date"))
    );
    harness.app.day = date(2026, 3, 9);
    harness.frame();
    assert_eq!(
        harness.only(Role::ComboBox).node.value(),
        Some("2026-03-09")
    );
    assert!(days(&harness).is_empty());
    open(&mut harness);
    assert_eq!(harness.only(Role::ComboBox).node.is_expanded(), Some(true));
    assert_eq!(days(&harness).len(), 42);
    harness.click(Role::Button, "2026-03-17");
    harness.frame();
    assert_eq!(
        (harness.app.day, harness.app.changes),
        (date(2026, 3, 17), 1)
    );
    assert!(days(&harness).is_empty(), "closes after a pick");
    assert_eq!(
        harness.only(Role::ComboBox).node.value(),
        Some("2026-03-17")
    );
}

#[test]
fn the_picker_works_from_the_keyboard() {
    // Tall enough for the calendar to open below the button.
    let picker = Picker {
        day: date(2026, 3, 9),
        changes: 0,
    };
    let mut harness = sized(picker, 400.0, 600.0);
    open(&mut harness);
    harness.click(Role::Button, "2026-03-10");
    harness.frame();
    harness.key(Key::Enter);
    harness.frame();
    assert_eq!(days(&harness).len(), 42);
    assert_eq!(harness.app.day, date(2026, 3, 10));
    harness.key(Key::Down);
    harness.key(Key::Right);
    assert_eq!(harness.app.day, date(2026, 3, 18));
    assert_eq!(days(&harness).len(), 42, "arrow keys do not close it");
    harness.key(Key::Enter);
    harness.frame();
    assert!(days(&harness).is_empty());
    assert_eq!(harness.app.day, date(2026, 3, 18));
    harness.key(Key::Enter);
    harness.frame();
    harness.key(Key::Escape);
    harness.frame();
    assert!(days(&harness).is_empty());
    open(&mut harness);
    harness.click(Role::Button, "Other");
    harness.frame();
    assert!(days(&harness).is_empty());
    assert_eq!(harness.app.day, date(2026, 3, 18));
}
