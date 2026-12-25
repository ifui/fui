//! 宽表格横向滚动、键盘选择与调整列宽。

use super::*;

/// Columns of 300 and 200 in the 360 beside a strip, as beside an app's sidebar, and then in a
/// scroll area there that scrolls across itself.
#[derive(Default)]
struct Panned {
    wrapped: bool,
    widths: Vec<f32>,
    across: Option<ScrollMetrics>,
}

impl App for Panned {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.row().w_fill().gap(0).children(|ui| {
            ui.column().w(40).children(|_| {});
            let mut table = |ui: &mut Ui<'_>| {
                let columns = [
                    TableColumn::new("名称").w(300).resizable(),
                    TableColumn::new("大小").w(200).resizable(),
                ];
                let table = ui.table(&columns, 1).column_widths(&mut self.widths);
                let table = table.show(|row, _| {
                    row.text("甲");
                    row.text("乙");
                });
                self.across = ui.scroll_metrics_x(&table.response());
            };
            ui.column().fill().children(|ui| match self.wrapped {
                true => {
                    ui.scroll().flex_row().w_fill().children(table);
                }
                false => table(ui),
            });
        });
    }
}

#[test]
fn columns_wider_than_the_table_scroll_across_with_their_headers() {
    let mut harness = window(Panned::default());
    harness.frame();
    let across = |harness: &Harness<Panned>| {
        let m = harness.app.across.unwrap();
        (m.offset, m.viewport, m.extent)
    };
    assert_eq!(
        across(&harness),
        (0.0, 358.0, 536.0),
        "the table keeps its place"
    );
    // The wheel over the header scrolls as over the rows.
    harness.scroll_at((200.0, 11.0), 40.0, 0.0);
    harness.frame();
    assert_eq!(
        (shown(&harness, "大小").x0, shown(&harness, "乙").x0),
        (325.0, 325.0)
    );
    // Past the first column's edge, the second's, out of view until focused.
    harness.key(Key::Tab);
    harness.key(Key::Tab);
    let edge = harness.get(Role::Splitter, "大小").node.bounds().unwrap();
    assert!(edge.x1 <= 400.0, "{edge:?}");
    // Then the table, which Left and Right scroll.
    harness.key(Key::Tab);
    let from = across(&harness).0;
    harness.key(Key::Left);
    harness.frame();
    assert_eq!(across(&harness).0, from - 40.0);
    harness.app.widths = vec![150.0, 100.0];
    harness.frame();
    harness.frame();
    assert_eq!(across(&harness), (0.0, 358.0, 358.0), "they fit again");
    (harness.app.wrapped, harness.app.widths) = (true, Vec::new());
    harness.frame();
    harness.frame();
    assert_eq!(
        across(&harness),
        (0.0, 536.0, 536.0),
        "the area around scrolls"
    );
}

/// With nothing selected, keys toward the end start from the end, as in a list box.
#[test]
fn without_a_selection_keys_start_from_the_end_they_point_to() {
    for (key, row) in [
        (Key::Down, 0),
        (Key::PageDown, 0),
        (Key::Home, 0),
        (Key::Up, 7),
        (Key::PageUp, 7),
        (Key::End, 7),
    ] {
        let mut harness = window(Page::default());
        harness.key(Key::Tab);
        harness.key(key);
        assert_eq!(harness.app.last, Some(row), "{key:?}");
    }
}

/// The edge is a Tab stop: arrows step the width, Enter restores the declared one.
#[test]
fn the_keyboard_resizes_a_column_from_its_edge() {
    let mut harness = window(Wide);
    let second = |harness: &Harness<Wide>| shown(harness, "乙0").x0;
    let edge = harness.get(Role::Splitter, "名称").node;
    let range = (edge.min_numeric_value(), edge.max_numeric_value());
    assert_eq!(edge.numeric_value(), Some(120.0));
    assert_eq!(range.0, Some(40.0));
    assert!(range.1 >= Some(120.0));
    harness.key(Key::Tab);
    harness.key(Key::Right);
    harness.frame();
    assert_eq!(second(&harness), 161.0);
    assert_eq!(
        harness.get(Role::Splitter, "名称").node.numeric_value(),
        Some(136.0)
    );
    for _ in 0..8 {
        harness.key(Key::Left);
    }
    harness.frame();
    assert_eq!(second(&harness), 65.0, "not below the minimum width of 40");
    harness.key(Key::Enter);
    harness.frame();
    assert_eq!(second(&harness), 145.0);
}
