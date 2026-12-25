//! 表格多选点击、拖出、键盘、消失行与次级点击。

use super::*;

#[test]
fn clicks_select_one_row_toggle_with_command_and_extend_with_shift() {
    let mut harness = window(Page::default());
    click(&mut harness, 1, false, false);
    assert_eq!((picked(&harness), harness.app.last), (vec![1], Some(1)));
    click(&mut harness, 4, true, false);
    assert_eq!(picked(&harness), [1, 4]);
    click(&mut harness, 4, true, false);
    assert_eq!(picked(&harness), [1]);
    // Shift selects from the last anchor.
    click(&mut harness, 6, false, true);
    assert_eq!(picked(&harness), [4, 5, 6]);
    click(&mut harness, 2, false, true);
    assert_eq!(picked(&harness), [2, 3, 4]);
    click(&mut harness, 0, false, false);
    assert_eq!(picked(&harness), [0]);
    let rows = harness.all(Role::Row);
    let selected: Vec<_> = rows.iter().map(|row| row.node.is_selected()).collect();
    assert_eq!(selected[..2], [Some(true), Some(false)]);
}

#[test]
fn a_row_is_a_drag_out_source_and_the_table_keeps_its_clicks() {
    let mut harness = window(Page {
        drag_out: true,
        ..Page::default()
    });
    click(&mut harness, 1, false, false);
    click(&mut harness, 4, true, false);
    assert_eq!(picked(&harness), [1, 4]);

    // Past the threshold the row's drag goes to the system, and its release is no click.
    let at = harness.all(Role::Row)[2].center();
    harness.press_at(at);
    let out = harness.move_to((at.0 + 12.0, at.1));
    assert_eq!(
        out.drag_out.map(|out| out.label()).as_deref(),
        Some("1 file")
    );
    harness.release();
    assert_eq!(picked(&harness), [1, 4], "the drag did not select the row");
}

#[test]
fn the_keyboard_moves_extends_and_selects_all() {
    let mut harness = window(Page::default());
    click(&mut harness, 2, false, false);
    harness.key(Key::Down);
    assert_eq!(picked(&harness), [3]);
    harness.hold_shift(true);
    harness.key(Key::Down);
    harness.key(Key::Down);
    assert_eq!(
        picked(&harness),
        [3, 4, 5],
        "Shift with an arrow extends from the anchor"
    );
    harness.key(Key::Up);
    assert_eq!(picked(&harness), [3, 4]);
    harness.hold_shift(false);
    harness.key(Key::SelectAll);
    assert_eq!(picked(&harness), (0..8).collect::<Vec<_>>());
    let changes = harness.app.changes;
    harness.key(Key::SelectAll);
    harness.frame();
    assert_eq!(harness.app.changes, changes);
}

#[test]
fn rows_that_are_gone_leave_the_selection() {
    let mut harness = window(Page::default());
    click(&mut harness, 6, false, false);
    let changes = harness.app.changes;
    harness.app.shrunk = true;
    harness.frame();
    assert_eq!((picked(&harness), harness.app.last), (vec![], None));
    assert!(harness.app.changes > changes, "reported as a change");
    // Back, row 6 is another record: it stays deselected, so Enter activates nothing.
    harness.app.shrunk = false;
    harness.frame();
    assert_eq!((picked(&harness), harness.app.last), (vec![], None));
    // Shift selects from the target, as the anchor is gone too.
    click(&mut harness, 1, false, true);
    assert_eq!(picked(&harness), [1]);
}

#[test]
fn a_secondary_click_keeps_a_selection_it_lands_on() {
    let mut harness = window(Page::default());
    click(&mut harness, 1, false, false);
    click(&mut harness, 3, false, true);
    let rows = harness.all(Role::Row);
    let secondary = |harness: &mut Harness<Page>, row: usize| {
        harness.secondary_click_at(rows[row].center());
        harness.frame();
    };
    secondary(&mut harness, 2);
    assert_eq!(picked(&harness), [1, 2, 3]);
    secondary(&mut harness, 6);
    assert_eq!(picked(&harness), [6]);
}
