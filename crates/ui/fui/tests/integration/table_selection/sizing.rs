//! 列边界拖动、列宽绑定与填充列后的拖动。

use super::*;

/// No narrower than the minimum; a double click restores the declared width.
#[test]
fn dragging_a_header_edge_resizes_the_column() {
    let mut harness = window(Wide);
    // Left edges of the second column's header and body text.
    let second = |harness: &Harness<Wide>| (shown(harness, "大小").x0, shown(harness, "乙0").x0);
    assert_eq!(
        second(&harness),
        (145.0, 145.0),
        "border 1, padding 12, first column 120, gap 12"
    );
    assert_eq!(
        (shown(&harness, "名称").x1, shown(&harness, "甲0").x1),
        (133.0, 133.0),
        "the handle takes nothing from its column"
    );
    // The handle is 7 wide, in the gap after the column, centered at 139.5.
    let drag = |harness: &mut Harness<Wide>, from: f32, x: f32| {
        harness.press_at((from, 11.0));
        harness.move_to((x, 11.0));
        harness.release();
        harness.frame();
    };
    drag(&mut harness, 139.5, 219.5);
    assert_eq!(
        second(&harness),
        (225.0, 225.0),
        "the handle's centre follows the pointer: 80 wider"
    );
    drag(&mut harness, 219.5, 20.0);
    assert_eq!(
        second(&harness),
        (65.0, 65.0),
        "not below the minimum width of 40"
    );
    // The handle is now at 13 + 40 + 6.5.
    let at = (59.5, 11.0);
    harness.click_at(at);
    harness.click_at(at);
    harness.frame();
    assert_eq!(second(&harness), (145.0, 145.0));
}

/// The app's empty vector gets filled; drags write to it and its widths are used.
#[derive(Default)]
struct Kept {
    widths: Vec<f32>,
}

impl App for Kept {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let columns = [
            TableColumn::new("名称").w(120).resizable(),
            TableColumn::new("大小"),
        ];
        let table = ui.table(&columns, 3).row_height(20.0);
        table.column_widths(&mut self.widths).show(|row, i| {
            row.text(format_args!("甲{i}"));
            row.text(format_args!("乙{i}"));
        });
    }
}

#[test]
fn column_widths_can_be_bound_to_the_application() {
    let mut harness = window(Kept::default());
    assert_eq!(
        harness.app.widths,
        [-1.0, -1.0],
        "columns never dragged are negative"
    );
    let second = |harness: &Harness<Kept>| shown(harness, "乙0").x0;
    harness.press_at((139.5, 11.0));
    assert_eq!(
        harness.app.widths,
        [-1.0, -1.0],
        "a press alone records no width"
    );
    harness.move_to((219.5, 11.0));
    harness.release();
    harness.frame();
    assert_eq!(harness.app.widths, [200.0, -1.0]);
    assert_eq!(second(&harness), 225.0);
    harness.app.widths = vec![60.0, -1.0];
    harness.frame();
    harness.frame();
    assert_eq!(second(&harness), 85.0);
}

/// The column's own left edge moves as the one before it takes the room it gives up.
struct AfterFill(Vec<f32>);

impl App for AfterFill {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let columns = [
            TableColumn::new("名称"),
            TableColumn::new("大小").w(200).resizable(),
        ];
        let table = ui.table(&columns, 0).column_widths(&mut self.0);
        table.show(|_, _| {});
    }
}

#[test]
fn a_column_after_a_filling_one_narrows_as_far_as_the_pointer_moves() {
    let mut harness = window(AfterFill(Vec::new()));
    // The column ends at 400 - 13; its handle is centered 6.5 past that.
    harness.press_at((393.5, 11.0));
    harness.move_to((383.5, 11.0));
    for _ in 0..3 {
        harness.frame();
    }
    assert_eq!(harness.app.0, [-1.0, 190.0]);
}
