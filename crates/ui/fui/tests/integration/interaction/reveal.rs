//! 滚动显现与滚动到可见。

use super::*;

#[test]
fn a_row_taller_than_the_view_shows_its_top_when_revealed() {
    /// Rows 32 high in a view less than that, as a table with a row selected or a list scrolled
    /// to a row.
    struct Tall {
        table: bool,
        row: Option<usize>,
    }
    impl App for Tall {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            if self.table {
                let columns = [TableColumn::new("Name")];
                let table = ui.table(&columns, 5).row_height(32).h(56);
                table.selected(&mut self.row).show(|row, i| {
                    row.text(format_args!("Row {i}"));
                });
            } else {
                let list = ui.list(5).row_height(32).h(24).show(|ui, i| {
                    ui.text(format_args!("Row {i}"));
                });
                if let Some(row) = self.row.take() {
                    ui.scroll_to_row(&list, row);
                }
            }
        }
    }
    for table in [true, false] {
        let mut harness = window(Tall { table, row: None });
        let top = |harness: &Harness<Tall>, label: &str| {
            let text = harness.find(Role::Label, label)?;
            text.node.bounds().map(|b| b.y0)
        };
        let start = top(&harness, "Row 0").unwrap();
        harness.app.row = Some(2);
        harness.frame();
        harness.frame();
        assert_eq!(top(&harness, "Row 2"), Some(start), "table: {table}");
    }
}

#[test]
fn scroll_into_view_shows_a_widget_without_focusing_it() {
    struct Items {
        reveal: Option<usize>,
    }
    impl App for Items {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.scroll().w_fill().h(100).children(|ui| {
                for n in 0..20 {
                    let item = ui.button(format_args!("Item {n}")).response();
                    if self.reveal == Some(n) {
                        ui.scroll_into_view(&item);
                    }
                }
            });
            self.reveal = None;
        }
    }
    let mut harness = large(Items { reveal: None });
    harness.frame();
    let (top, _) = extent(&harness, "Item 15");
    assert!(top > 100.0, "starts below the area: {top}");

    harness.app.reveal = Some(15);
    harness.frame();
    let (top, bottom) = extent(&harness, "Item 15");
    assert!(top >= 0.0 && bottom <= 100.0, "{top}..{bottom}");
    assert_eq!(harness.focused(), None, "the item is not focused");
}
