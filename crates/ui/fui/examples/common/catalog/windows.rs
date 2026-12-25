//! 弹窗、抽屉、警示对话框等浮层窗口区块。

use super::support::*;
use super::*;

impl Catalog {
    pub(super) fn popup_windows(&mut self, ui: &mut Ui<'_>) {
        row(
            ui,
            "ui.popover",
            "Popover: click outside or press Esc to close",
            |ui| {
                let more = ui.button("Open popover").outline().response();
                ui.popover(&more).children(|ui| {
                    ui.text("Popover").font_bold();
                    ui.text("Click outside the panel or press Esc to close.").text_sm().muted();
                });
            },
        );
        row(ui, "ui.popover", "Alignment", |ui| {
            // Apart, so that where each panel sits under its button shows.
            ui.row().gap(56).children(|ui| {
                for (name, align) in [
                    ("Start", Align::Start),
                    ("Center", Align::Center),
                    ("End", Align::End),
                ] {
                    let button = ui.button(name).outline().response();
                    ui.popover(&button).align(align).w(200).children(|ui| {
                        ui.text(format_args!("Aligned to the {}", name.to_lowercase())).text_sm();
                    });
                }
            });
        });
        row(ui, "ui.popover", "Side", |ui| {
            ui.row().gap(8).children(|ui| {
                for (name, side) in [
                    ("Left", Side::Left),
                    ("Bottom", Side::Bottom),
                    ("Right", Side::Right),
                ] {
                    let button = ui.button(name).outline().response();
                    ui.popover(&button).side(side).children(|ui| {
                        ui.text(format_args!("On the {}", name.to_lowercase())).text_sm();
                    });
                }
            });
        });
        row(ui, "ui.popover", "With a form", |ui| {
            let size = ui.button("Dimensions").outline().response();
            ui.popover(&size).w(280).children(|ui| {
                // The heading and what it is about, close together.
                ui.column().gap(2).children(|ui| {
                    ui.text("Dimensions").font_medium();
                    ui.text("Set the size of the layer.").text_sm().muted();
                });
                // Labels beside their inputs, in one column.
                ui.form().children(|ui| {
                    ui.field("Width").children(|ui| {
                        ui.text_input(&mut self.width).w_fill();
                    });
                    ui.field("Height").children(|ui| {
                        ui.text_input(&mut self.height).w_fill();
                    });
                });
                ui.row().w_fill().gap(8).justify_end().children(|ui| {
                    let cancel = ui.button("Cancel").outline().clicked();
                    let apply = ui.button("Apply").primary().clicked();
                    if cancel || apply {
                        ui.close_popover();
                    }
                });
            });
        });
        row(ui, "ui.dialog", "Dialog", |ui| {
            if ui.button("Open dialog").outline().clicked() {
                ui.open_dialog("rename");
            }
            ui.dialog("rename").title("Rename").children(|ui| {
                ui.text_input(&mut self.name).autofocus();
                ui.row().w_fill().gap(8).justify_end().children(|ui| {
                    let cancel = ui.button("Cancel").outline().clicked();
                    let save = ui.button("Save").primary().clicked();
                    if cancel || save {
                        ui.close_dialog("rename");
                    }
                });
            });
        });
        row(
            ui,
            "ui.sheet",
            "Sheet: a panel along an edge of the window",
            |ui| {
                if ui.button("Open sheet").outline().clicked() {
                    ui.open_dialog("profile");
                }
                let sheet = ui.sheet("profile").title("Edit profile");
                let sheet = sheet.description("Changes are saved when you press Save.");
                sheet.children(|ui| {
                    ui.field("Name").children(|ui| {
                        ui.text_input(&mut self.full_name).placeholder("Jane Doe");
                    });
                    ui.field("Username").children(|ui| {
                        ui.text_input(&mut self.username);
                    });
                    // The buttons go to the bottom of the sheet.
                    ui.spacer();
                    ui.row().w_fill().gap(8).justify_end().children(|ui| {
                        let cancel = ui.button("Cancel").outline().clicked();
                        let save = ui.button("Save").primary().clicked();
                        if cancel || save {
                            ui.close_dialog("profile");
                        }
                    });
                });
            },
        );
        row(ui, "ui.sheet", "Side", |ui| {
            ui.row().gap(8).children(|ui| {
                for (name, side) in [
                    ("Left", Side::Left),
                    ("Right", Side::Right),
                    ("Top", Side::Top),
                    ("Bottom", Side::Bottom),
                ] {
                    if ui.button(name).outline().clicked() {
                        ui.open_dialog(("sheet", name));
                    }
                    let sheet = ui.sheet(("sheet", name)).title(name).side(side).size(240);
                    sheet.children(|ui| {
                        ui.text("Press Esc or click outside to close.").muted();
                    });
                }
            });
        });
        row(
            ui,
            "ui.drawer",
            "Drawer: drag the handle down to close",
            |ui| {
                if ui.button("Open drawer").outline().clicked() {
                    ui.open_dialog("goal");
                }
                let drawer = ui.drawer("goal").title("Move goal");
                drawer.description("Set your daily activity goal.").children(|ui| {
                    ui.number_input(&mut self.goal, 0..=1000).step(10).w_fill();
                    if ui.button("Submit").primary().w_fill().clicked() {
                        ui.close_dialog("goal");
                    }
                    if ui.button("Cancel").outline().w_fill().clicked() {
                        ui.close_dialog("goal");
                    }
                });
            },
        );
        row(ui, "ui.alert_dialog", "Alert dialog", |ui| {
            if ui.button("Delete file…").danger().clicked() {
                ui.open_dialog("delete");
            }
            ui.alert_dialog("delete", "Delete this file?")
                .description("The file is removed from this device and from everyone it is shared with. This cannot be undone.")
                .cancel("Cancel")
                .confirm("Delete")
                .danger();
        });
        row(ui, "ui.alert_dialog", "Acting on the answer", |ui| {
            if ui.button("Reset settings…").outline().clicked() {
                ui.open_dialog("reset");
            }
            // True once, in the frame the confirm button is pressed.
            if ui.alert_dialog("reset", "Reset all settings?").confirm("Reset").confirmed() {
                ui.toast("Settings reset");
            }
        });
    }
}
