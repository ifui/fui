//! 日期范围点击、拖拽、键盘、限制与自动关闭。

use super::*;

fn range(first: u8, last: u8) -> Option<(Date, Date)> {
    Some((date(2026, 3, first).unwrap(), date(2026, 3, last).unwrap()))
}

struct Span {
    range: Option<(Date, Date)>,
    picker: bool,
    changes: u32,
}

impl Span {
    fn on(range: Option<(Date, Date)>) -> Span {
        Span {
            range,
            picker: false,
            changes: 0,
        }
    }
}

impl App for Span {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let changed = match self.picker {
            true => ui.date_range_picker(&mut self.range).changed(),
            false => ui.calendar_range(&mut self.range).changed(),
        };
        self.changes += u32::from(changed);
    }
}

/// The days drawn as chosen, as days of March.
fn chosen<A: App>(harness: &Harness<A>) -> Vec<String> {
    (harness.all(Role::Button).iter())
        .filter(|button| button.node.is_selected() == Some(true))
        .filter_map(|button| button.name().map(|label| label[8..].to_owned()))
        .collect()
}

#[test]
fn two_clicks_choose_a_range_in_either_order() {
    let mut harness = window(Span::on(range(9, 11)));
    assert_eq!(chosen(&harness), ["09", "10", "11"]);
    harness.click(Role::Button, "2026-03-20");
    harness.frame();
    assert_eq!(
        (harness.app.range, harness.app.changes),
        (range(9, 11), 0),
        "the value waits for the second day"
    );
    assert_eq!(
        chosen(&harness),
        ["20"],
        "the range begun replaces the one shown"
    );
    // The earlier day second: the ends are put in order.
    harness.click(Role::Button, "2026-03-17");
    harness.frame();
    assert_eq!((harness.app.range, harness.app.changes), (range(17, 20), 1));
    assert_eq!(chosen(&harness), ["17", "18", "19", "20"]);
    // The same day twice is that day alone.
    harness.click(Role::Button, "2026-03-05");
    harness.click(Role::Button, "2026-03-05");
    harness.frame();
    assert_eq!((harness.app.range, harness.app.changes), (range(5, 5), 2));
}

#[test]
fn a_range_begun_follows_the_pointer_and_escape_gives_it_up() {
    let mut harness = window(Span::on(range(2, 2)));
    harness.click(Role::Button, "2026-03-10");
    let at = harness.get(Role::Button, "2026-03-13").center();
    harness.move_to(at);
    harness.frame();
    assert_eq!(chosen(&harness), ["10", "11", "12", "13"]);
    assert_eq!(harness.app.range, range(2, 2));
    harness.key(Key::Escape);
    harness.frame();
    assert_eq!(chosen(&harness), ["02"], "the value is shown again");
    assert_eq!((harness.app.range, harness.app.changes), (range(2, 2), 0));
}

#[test]
fn a_range_is_chosen_from_the_keyboard() {
    let mut harness = window(Span::on(range(9, 11)));
    harness.key(Key::Tab);
    harness.key(Key::Tab);
    harness.key(Key::Tab);
    // From the last day of the range.
    harness.key(Key::Right);
    harness.key(Key::Space);
    assert_eq!(harness.app.range, range(9, 11));
    harness.key(Key::Down);
    harness.frame();
    assert_eq!(
        chosen(&harness).len(),
        8,
        "the range reaches to the keyboard's day"
    );
    harness.key(Key::Enter);
    harness.frame();
    assert_eq!((harness.app.range, harness.app.changes), (range(12, 19), 1));
}

#[test]
fn a_range_stays_inside_the_limits() {
    struct Limited(Option<(Date, Date)>);
    impl App for Limited {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let (min, max) = range(5, 20).unwrap();
            ui.calendar_range(&mut self.0).min(min).max(max);
        }
    }
    let mut harness = window(Limited(range(10, 10)));
    assert!(harness.get(Role::Button, "2026-03-04").node.is_disabled());
    harness.click(Role::Button, "2026-03-04");
    harness.click(Role::Button, "2026-03-06");
    harness.click(Role::Button, "2026-03-25");
    assert_eq!(
        harness.app.0,
        range(10, 10),
        "a day outside the limits is not an end"
    );
    harness.click(Role::Button, "2026-03-20");
    assert_eq!(harness.app.0, range(6, 20));
}

#[test]
fn the_range_picker_closes_when_both_ends_are_chosen() {
    let app = Span {
        picker: true,
        ..Span::on(None)
    };
    let mut harness = sized(app, 400.0, 600.0);
    let node = harness.only(Role::ComboBox).node;
    assert_eq!(
        (node.value(), node.placeholder()),
        (None, Some("Pick a date range"))
    );
    let open = |harness: &mut Harness<Span>| {
        harness.click_at(harness.only(Role::ComboBox).center());
        harness.frame();
    };
    harness.app.range = range(9, 11);
    harness.frame();
    open(&mut harness);
    harness.click(Role::Button, "2026-03-17");
    harness.frame();
    assert_eq!(days(&harness).len(), 42, "one end does not close it");
    // Closed halfway, the value is as it was, and the next opening starts again.
    harness.key(Key::Escape);
    harness.frame();
    assert!(days(&harness).is_empty());
    assert_eq!((harness.app.range, harness.app.changes), (range(9, 11), 0));
    open(&mut harness);
    assert_eq!(chosen(&harness), ["09", "10", "11"]);
    harness.click(Role::Button, "2026-03-17");
    harness.click(Role::Button, "2026-03-19");
    harness.frame();
    assert!(days(&harness).is_empty());
    assert_eq!((harness.app.range, harness.app.changes), (range(17, 19), 1));
    let value = harness.only(Role::ComboBox).node;
    assert_eq!(value.value(), Some("2026-03-17 – 2026-03-19"));
}

#[test]
fn dragging_from_one_day_to_another_chooses_the_range() {
    let mut harness = window(Span::on(range(2, 2)));
    let at = |harness: &Harness<Span>, day| harness.get(Role::Button, day).center();
    harness.press_at(at(&harness, "2026-03-10"));
    harness.move_to(at(&harness, "2026-03-12"));
    assert_eq!(
        chosen(&harness),
        ["10", "11", "12"],
        "the range follows the drag"
    );
    // Off the days, the range stays where it reached.
    harness.move_to((1.0, 1.0));
    assert_eq!(chosen(&harness), ["10", "11", "12"]);
    harness.move_to(at(&harness, "2026-03-13"));
    harness.release();
    harness.frame();
    assert_eq!((harness.app.range, harness.app.changes), (range(10, 13), 1));
}
