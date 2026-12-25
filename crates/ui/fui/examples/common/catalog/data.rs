//! 列表、标签页、树与其他数据展示控件区块。

use super::support::*;
use super::*;

impl Catalog {
    pub(super) fn data(&mut self, ui: &mut Ui<'_>) {
        group(ui, "Data");
        row(
            ui,
            "ui.list",
            "Virtual list: builds only the visible rows",
            |ui| {
                ui.list(1000).row_height(24).h(120).bordered().rounded_md().show(|ui, i| {
                    ui.row().px(10).h_fill().children(|ui| {
                        ui.text(format_args!("Row {i} of 1000")).text_sm();
                    });
                });
            },
        );
        row(ui, "ui.reorderable", "Drag, or Alt with an arrow", |ui| {
            ui.reorderable(&mut self.tasks, |task| *task)
                .w_fill()
                .gap(4)
                .show(|ui, task, _| {
                    ui.row().w_fill().px(10).py(6).gap(8).bordered().rounded_md().children(|ui| {
                        let muted = ui.theme().muted_foreground;
                        ui.icon(IconName::GripVertical).text_color(muted);
                        ui.text(*task);
                    });
                });
        });
        row(ui, "ui.list", "Rows with several widgets", |ui| {
            ui.list(1000).row_height(32).h(128).show(|ui, i| {
                ui.row().w_fill().px(8).gap(8).children(|ui| {
                    ui.icon(IconName::File);
                    ui.text(format_args!("File {i}"));
                    ui.spacer();
                    ui.text(format_args!("{} KB", 4 + i)).text_sm().muted();
                });
            });
        });
        row(
            ui,
            "ui.table",
            "Table: multi-select, sorting, resizable columns, arrow keys",
            |ui| {
                let columns = [
                    TableColumn::new("File"),
                    TableColumn::new("Type"),
                    TableColumn::new("Size").w(84),
                ];
                ui.table(&columns, 50).h(130).show(|row, i| {
                    row.text(format_args!("report-{i:02}.pdf"));
                    row.text("PDF").muted();
                    row.text(format_args!("{} KB", 120 + i * 7)).mono();
                });
            },
        );
        row(ui, "ui.table", "Single selection", |ui| {
            let columns = [TableColumn::new("File"), TableColumn::new("Size").w(84)];
            // A click or the arrow keys choose a row.
            ui.table(&columns, 50).h(130).selected(&mut self.row).show(|row, i| {
                row.text(format_args!("report-{i:02}.pdf"));
                row.text(format_args!("{} KB", 120 + i * 7)).mono();
            });
        });
        row(ui, "ui.table", "Multiple selection", |ui| {
            let columns = [TableColumn::new("File"), TableColumn::new("Size").w(84)];
            // Command or Shift with a click adds rows.
            ui.table(&columns, 50).h(130).selection(&mut self.rows).show(|row, i| {
                row.text(format_args!("report-{i:02}.pdf"));
                row.text(format_args!("{} KB", 120 + i * 7)).mono();
            });
        });
        row(ui, "ui.table", "Sorting", |ui| {
            let columns = [
                TableColumn::new("File").sortable(),
                TableColumn::new("Size").w(84).sortable(),
            ];
            // The table shows the sort; the application orders its rows.
            let descending = self.sort.is_some_and(|s| s.direction == SortDirection::Descending);
            ui.table(&columns, 50).h(130).sort(&mut self.sort).show(|row, i| {
                let i = if descending { 49 - i } else { i };
                row.text(format_args!("report-{i:02}.pdf"));
                row.text(format_args!("{} KB", 120 + i * 7)).mono();
            });
        });
        row(ui, "ui.table", "Resizable columns", |ui| {
            let columns = [
                TableColumn::new("File").w(200).resizable(),
                TableColumn::new("Type").w(80).resizable(),
                TableColumn::new("Size"),
            ];
            // Drag the edge of a header; keep `widths` to restore them later.
            ui.table(&columns, 50).h(130).column_widths(&mut self.widths).show(|row, i| {
                row.text(format_args!("report-{i:02}.pdf"));
                row.text("PDF").muted();
                row.text(format_args!("{} KB", 120 + i * 7)).mono();
            });
        });
        row(ui, "ui.table", "Column alignment", |ui| {
            let columns = [
                TableColumn::new("Start"),
                TableColumn::new("Center").align(Align::Center),
                TableColumn::new("End").align(Align::End),
            ];
            ui.table(&columns, 3).h(130).show(|row, i| {
                row.text(format_args!("Row {i}"));
                row.text("PDF").muted();
                row.text(format_args!("{} KB", 120 + i * 7)).mono();
            });
        });
        row(ui, "ui.table", "Row height", |ui| {
            let columns = [TableColumn::new("File"), TableColumn::new("Size").w(84)];
            ui.table(&columns, 50).row_height(24).h(130).show(|row, i| {
                row.text(format_args!("report-{i:02}.pdf")).text_sm();
                row.text(format_args!("{} KB", 120 + i * 7)).text_sm().mono();
            });
        });
        row(ui, "ui.table", "Cells with any widget", |ui| {
            let columns = [TableColumn::new("File"), TableColumn::new("State").w(100)];
            ui.table(&columns, 3).h(130).show(|row, i| {
                row.cell(|ui| {
                    ui.row().gap(8).children(|ui| {
                        ui.icon(IconName::File);
                        ui.text(format_args!("report-{i:02}.pdf"));
                    });
                });
                row.cell(|ui| {
                    ui.badge("Synced").success();
                });
            });
        });
        row(ui, "ui.pagination", "Pages, gaps, simple, disabled", |ui| {
            ui.column().w_fill().gap(10).children(|ui| {
                ui.row().gap(12).children(|ui| {
                    ui.pagination(&mut self.pager, 10);
                    ui.text(format_args!("Page {}", self.pager + 1)).text_sm().muted();
                });
                ui.pagination(&mut self.pager_many, 42).siblings(2);
                ui.pagination(&mut self.pager_simple, 5).simple();
                ui.pagination(&mut self.pager_off, 5).simple().disabled(true);
            });
        });
        row(
            ui,
            "ui.breadcrumb",
            "Links back up the path, the page last",
            |ui| {
                ui.breadcrumb().children(|path| {
                    path.item("Home").icon(IconName::Home);
                    path.item("Projects");
                    path.item("FUI");
                    path.current("Docs");
                });
            },
        );
        row(ui, "ui.steps", "Done, current and to come", |ui| {
            ui.steps(1).children(|steps| {
                steps.item("Account");
                steps.item("Profile").description("Name and photo");
                steps.item("Review");
            });
        });
        row(
            ui,
            "ui.description_list",
            "Read-only values beside their labels",
            |ui| {
                ui.description_list().children(|list| {
                    list.item("Status").children(|ui| {
                        ui.badge("Shipped").success();
                    });
                    list.item("Customer").children(|ui| {
                        ui.button("Ada Lovelace").link();
                    });
                    list.item("Delivery address").text("12 St James's Square, London");
                });
            },
        );
        row(ui, "ui.tree", "Tree: expanding, arrow keys", |ui| {
            ui.tree(&mut self.folder).children(|tree| {
                tree.item(1, "src").icon(IconName::Folder).default_open(true).children(|tree| {
                    tree.item(2, "main.rs").icon(IconName::File).show();
                    tree.item(3, "ui").icon(IconName::Folder).children(|tree| {
                        tree.item(4, "button.rs").icon(IconName::File).show();
                    });
                });
                tree.item(5, "Cargo.toml").icon(IconName::File).show();
            });
        });
    }
}
