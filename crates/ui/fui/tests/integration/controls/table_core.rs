//! 数字输入、表格构建与键盘选择。

use super::*;

#[test]
fn number_input_steps_parses_and_clamps() {
    let mut harness = page();
    harness.click(Role::Button, "Increase");
    assert_eq!((harness.app.amount, harness.app.amount_changes), (6.0, 1));
    // Valid input applies at once; out of range clamps.
    let input = harness.only(Role::SpinButton).node;
    assert_eq!(input.value(), Some("6"));
    assert_eq!(input.numeric_value(), Some(6.0));
    assert_eq!(
        (input.min_numeric_value(), input.max_numeric_value()),
        (Some(0.0), Some(10.0))
    );
    harness.click_at(harness.only(Role::SpinButton).center());
    harness.key(Key::SelectAll);
    harness.type_text("3.5");
    assert_eq!(harness.app.amount, 3.5);
    harness.key(Key::SelectAll);
    harness.type_text("abc");
    assert_eq!(harness.app.amount, 3.5, "not a number keeps the old value");
    harness.key(Key::SelectAll);
    harness.type_text("99");
    assert_eq!(harness.app.amount, 10.0);
    harness.key(Key::Down);
    assert_eq!(harness.app.amount, 9.0);
}

#[test]
fn table_builds_visible_rows_and_reports_clicks() {
    let mut harness = page();
    let rows: Vec<usize> = harness.app.cells.iter().map(|&(row, _)| row).collect();
    assert_eq!(rows.first(), Some(&0));
    assert!(
        rows.iter().all(|&row| row < 8),
        "only visible rows are built: {rows:?}"
    );
    assert!(harness.app.cells.contains(&(0, 1)));
    harness.click_at(row_point(&harness, 2));
    assert_eq!(harness.app.picked, Some(2));
}

#[test]
fn arrow_keys_move_the_table_selection_and_keep_it_visible() {
    let mut harness = page();
    harness.click_at(row_point(&harness, 0));
    assert_eq!(harness.app.picked, Some(0));
    for _ in 0..3 {
        harness.key(Key::Down);
    }
    assert_eq!(harness.app.picked, Some(3));
    harness.key(Key::End);
    assert_eq!(harness.app.picked, Some(99));
    harness.frame();
    assert!(
        harness.app.cells.contains(&(99, 0)),
        "{:?}",
        harness.app.cells.last()
    );
    harness.key(Key::Up);
    assert_eq!(harness.app.picked, Some(98));
}

#[test]
fn page_keys_and_a_selection_set_by_the_app_keep_the_row_visible() {
    let mut harness = page();
    harness.click_at(row_point(&harness, 0));
    harness.key(Key::PageDown);
    // About 4 rows are visible, one page.
    let page = harness.app.picked.unwrap();
    assert!((3..=5).contains(&page), "{page}");
    harness.key(Key::PageDown);
    assert_eq!(harness.app.picked, Some(2 * page));
    harness.key(Key::PageUp);
    assert_eq!(harness.app.picked, Some(page));
    harness.app.picked = Some(60);
    harness.frame();
    harness.frame();
    assert!(
        harness.app.cells.contains(&(60, 0)),
        "{:?}",
        harness.app.cells.first()
    );
}
