//! Multiple selection in tables.

use crate::common::window;

use std::collections::BTreeSet;

use fui::accesskit::Role;
use fui::{Align, App, DragOut, Key, ScrollMetrics, TableColumn, Ui};
use fui_test::Harness;

#[derive(Default)]
struct Page {
    picked: BTreeSet<usize>,
    last: Option<usize>,
    changes: u32,
    /// Shows 3 rows instead of 8.
    shrunk: bool,
    /// Leaves the last chosen row to the table.
    unbound: bool,
    /// Makes every row a source of files that are not made until a program takes them.
    drag_out: bool,
}

impl App for Page {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let columns = [TableColumn::new("名称")];
        let rows = if self.shrunk { 3 } else { 8 };
        let table = ui.table(&columns, rows).row_height(20.0).h(240).selection(&mut self.picked);
        let table = if self.unbound {
            table
        } else {
            table.selected(&mut self.last)
        };
        let drag_out = self.drag_out;
        let result = table.show(|row, i| {
            let response = row.response();
            row.cell(|ui| {
                ui.text(format_args!("第 {i} 行"));
                if drag_out {
                    ui.drag_out(&response, || {
                        DragOut::files_later(1, || panic!("not asked for"))
                    });
                }
            });
        });
        self.changes += u32::from(result.changed());
    }
}

fn click(harness: &mut Harness<Page>, row: usize, command: bool, shift: bool) {
    let rows = harness.all(Role::Row);
    harness.hold_command(command);
    harness.hold_shift(shift);
    harness.click_at(rows[row].center());
    harness.hold_command(false);
    harness.hold_shift(false);
}

fn picked(harness: &Harness<Page>) -> Vec<usize> {
    harness.app.picked.iter().copied().collect()
}

mod layout;
mod selection;
mod sizing;

/// Where the text `value` is shown.
fn shown<A: App>(harness: &Harness<A>, value: &str) -> fui::accesskit::Rect {
    harness.get(Role::Label, value).node.bounds().unwrap()
}

struct Wide;

impl App for Wide {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let columns = [
            TableColumn::new("名称").w(120).resizable().align(Align::End),
            TableColumn::new("大小"),
        ];
        ui.table(&columns, 3).row_height(20.0).show(|row, i| {
            row.text(format_args!("甲{i}"));
            row.text(format_args!("乙{i}"));
        });
    }
}
