//! 月历六周、年份限制、点击、键盘、禁用日期与区域设置。

use super::*;

#[test]
fn it_shows_six_weeks_around_the_selected_month() {
    let harness = window(Month::on(date(2026, 3, 9)));
    assert_eq!(heading(&harness), "March 2026");
    let days = days(&harness);
    assert_eq!(days.len(), 42);
    // March 1, 2026 is a Sunday, where English weeks start.
    assert_eq!(
        (days[0].as_str(), days[41].as_str()),
        ("2026-03-01", "2026-04-11")
    );
    let selected = harness.get(Role::Button, "2026-03-09").node;
    assert_eq!(selected.is_selected(), Some(true));
    assert_eq!(
        harness.get(Role::Button, "2026-03-10").node.is_selected(),
        Some(false)
    );
}

#[test]
fn days_outside_the_supported_years_leave_blank_cells() {
    let first = window(Month::on(date(1, 1, 1)));
    let last = window(Month::on(date(9999, 12, 31)));
    let day_bounds =
        |harness: &Harness<Month>, date| harness.get(Role::Button, date).node.bounds().unwrap();
    let first_day = day_bounds(&first, "0001-01-01");
    let last_day = day_bounds(&last, "9999-12-31");
    assert_eq!(
        first_day.x0,
        first_day.x1 - first_day.x0,
        "Monday is in the second column"
    );
    assert_eq!(
        last_day.x0,
        5.0 * (last_day.x1 - last_day.x0),
        "Friday is in the sixth column"
    );
    assert_eq!(days(&first).len(), 41);
    assert_eq!(days(&last).len(), 34);
    let _ = accesskit_consumer::Tree::new(last.ctx.accessibility(), true);
}

#[test]
fn clicking_a_day_selects_it_and_the_arrows_turn_the_month() {
    let mut harness = window(Month::on(date(2026, 3, 9)));
    harness.click(Role::Button, "2026-03-20");
    assert_eq!(
        (harness.app.day, harness.app.changes),
        (date(2026, 3, 20), 1)
    );
    harness.click(Role::Button, "2026-03-20");
    assert_eq!(
        harness.app.changes, 1,
        "clicking the same day again is not a change"
    );
    harness.click(Role::Button, "Next month");
    harness.frame();
    assert_eq!(heading(&harness), "April 2026");
    assert_eq!(
        harness.app.day,
        date(2026, 3, 20),
        "changing the month keeps the value"
    );
    harness.click(Role::Button, "Previous month");
    harness.click(Role::Button, "Previous month");
    harness.frame();
    assert_eq!(heading(&harness), "February 2026");
    // A neighboring month's day selects it and turns the month.
    harness.click(Role::Button, "2026-03-03");
    harness.frame();
    assert_eq!(harness.app.day, date(2026, 3, 3));
    assert_eq!(heading(&harness), "March 2026");
    harness.app.day = date(2027, 12, 25);
    harness.frame();
    harness.frame();
    assert_eq!(heading(&harness), "December 2027");
}

#[test]
fn the_keyboard_moves_by_days_weeks_and_months() {
    let mut harness = window(Month::on(date(2026, 3, 9)));
    harness.click(Role::Button, "2026-03-11");
    for (key, expected) in [
        (Key::Right, date(2026, 3, 12)),
        (Key::Down, date(2026, 3, 19)),
        (Key::Left, date(2026, 3, 18)),
        (Key::Up, date(2026, 3, 11)),
        // March 11 is a Wednesday.
        (Key::Home, date(2026, 3, 8)),
        (Key::End, date(2026, 3, 14)),
        (Key::PageDown, date(2026, 4, 14)),
        (Key::PageUp, date(2026, 3, 14)),
    ] {
        harness.key(key);
        assert_eq!(harness.app.day, expected, "{key:?}");
    }
    harness.app.day = date(2026, 3, 31);
    harness.frame();
    harness.key(Key::Right);
    harness.frame();
    assert_eq!(
        (harness.app.day, heading(&harness).as_str()),
        (date(2026, 4, 1), "April 2026")
    );
}

#[test]
fn days_outside_the_limits_cannot_be_chosen() {
    let mut harness = window(Month {
        min: date(2026, 3, 5),
        max: date(2026, 3, 20),
        ..Month::on(date(2026, 3, 9))
    });
    assert!(harness.get(Role::Button, "2026-03-04").node.is_disabled());
    assert!(!harness.get(Role::Button, "2026-03-05").node.is_disabled());
    harness.click(Role::Button, "2026-03-25");
    assert_eq!(
        (harness.app.day, harness.app.changes),
        (date(2026, 3, 9), 0)
    );
    harness.click(Role::Button, "2026-03-19");
    harness.key(Key::Down);
    assert_eq!(harness.app.day, date(2026, 3, 20));
    harness.key(Key::PageUp);
    assert_eq!(harness.app.day, date(2026, 3, 5));
}

#[test]
fn disabled_dates_and_weekdays_are_passed_over() {
    let mut harness = window(Month {
        closed: true,
        ..Month::on(date(2026, 3, 9))
    });
    // The 7th is a Saturday.
    assert!(harness.get(Role::Button, "2026-03-07").node.is_disabled());
    harness.click(Role::Button, "2026-03-07");
    assert_eq!(harness.app.changes, 0);
    harness.click(Role::Button, "2026-03-06");
    harness.key(Key::Right);
    harness.key(Key::Right);
    assert_eq!(harness.app.day, date(2026, 3, 11));
    harness.key(Key::Left);
    harness.key(Key::Left);
    assert_eq!(harness.app.day, date(2026, 3, 6));
}

#[test]
fn the_locale_names_the_months_and_starts_the_week() {
    let mut harness = window(Month::on(date(2026, 3, 9)));
    harness.ctx.set_locale(Locale::zh_cn());
    harness.frame();
    assert_eq!(heading(&harness), "2026年3月");
    // Chinese weeks start on Monday, so Sunday March 1 ends the first row.
    let days = days(&harness);
    assert_eq!(
        (days[0].as_str(), days[6].as_str()),
        ("2026-02-23", "2026-03-01")
    );
    harness.get(Role::Button, "上个月");
}
