//! 图库中的问答、按钮、选择器、浮层、快捷键、代码、渲染与反馈区块。

use super::*;

impl Gallery {
    pub(super) fn questions(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Questions", "ui.accordion", |ui| {
            // As tall as with any one answer open, so that opening another changes nothing.
            let tall = 176.0 * ui.theme().text_scale;
            ui.column().w_fill().h(tall).children(|ui| {
                ui.accordion().default_open(0).children(|a| {
                    for (question, answer) in [
                        (
                            "Does it need a GPU?",
                            "No. Every pixel is drawn on the CPU, so it runs where there is none.",
                        ),
                        (
                            "What is redrawn?",
                            "Only what changed. A window that is not changing costs nothing.",
                        ),
                        (
                            "Where does it run?",
                            "macOS is fully verified; the roadmap says where the others stand.",
                        ),
                    ] {
                        a.item(question).children(|ui| {
                            ui.text(answer).text_sm().muted();
                        });
                    }
                });
            });
        });
    }

    pub(super) fn buttons(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Buttons", "ui.button", |ui| {
            ui.flow().gap(8).children(|ui| {
                ui.button("Primary").primary();
                ui.button("Secondary");
                ui.button("Outline").outline();
            });
            ui.flow().gap(8).children(|ui| {
                ui.button("New").icon(IconName::Plus).small();
                ui.button("Ghost").icon_end(IconName::ChevronRight).ghost().small();
                ui.button("Disabled").small().disabled(true);
                let refresh = ui.button("Refresh").icon(IconName::Refresh).outline().small();
                refresh.icon_only().tooltip("Refresh");
            });
        });
    }

    pub(super) fn pickers(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Pickers", "ui.date_picker", |ui| {
            ui.field("Due").children(|ui| {
                ui.date_picker(&mut self.due).placeholder("Pick a day");
            });
            ui.field("Time zone").children(|ui| {
                ui.combobox(&mut self.zone, &ZONES).w_fill();
            });
            ui.field("Color").children(|ui| {
                ui.color_picker(&mut self.color.0);
            });
        });
    }

    pub(super) fn overlays(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Overlays", "ui.popover", |ui| {
            ui.flow().gap(8).children(|ui| {
                let more = ui.button("Popover").outline().tooltip("Opens a popover").response();
                self.more = more.rect();
                ui.popover(&more).children(|ui| {
                    ui.text("Popover").font_semibold();
                    ui.text("Click outside or press Esc to close.").text_sm().muted();
                });
                let menu = ui.button("Menu").icon_end(IconName::ChevronDown).outline().response();
                ui.dropdown_menu(&menu).children(|ui| {
                    ui.menu_item("Duplicate").icon(IconName::Copy);
                    ui.menu_item("Download").icon(IconName::Download);
                    ui.menu_separator();
                    ui.menu_item("Delete").icon(IconName::Trash).danger();
                });
                if !self.in_page && ui.button("Dialog").outline().clicked() {
                    self.dialog_open = true;
                }
            });
            let t = ui.theme();
            let area = Style::column()
                .w_fill()
                .h(64)
                .justify_center()
                .items_center()
                .rounded(t.radius)
                .border(1, t.border);
            let (_, target) = ui.container(area).children_with_response(|ui| {
                ui.text("Right-click here").text_sm().muted();
            });
            ui.context_menu(&target).children(|ui| {
                ui.menu_item("Copy").icon(IconName::Copy).shortcut(Shortcut::command('c'));
                ui.menu_item("Rename").icon(IconName::Edit);
                ui.menu_separator();
                ui.menu_item("Delete").icon(IconName::Trash).danger();
            });
        });
        if self.in_page {
            return;
        }
        if std::mem::take(&mut self.dialog_open) {
            ui.open_dialog("delete");
        }
        ui.alert_dialog("delete", "Delete this file?")
            .description("The file is moved out of this folder. This cannot be undone.")
            .cancel("Cancel")
            .confirm("Delete")
            .danger();
    }

    pub(super) fn shortcuts(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Shortcuts", "ui.kbd", |ui| {
            for (name, key) in [
                ("Search", 'k'),
                ("Copy", 'c'),
                ("Paste", 'v'),
                ("Undo", 'z'),
            ] {
                labelled(ui, name, |ui| {
                    ui.kbd(Shortcut::command(key));
                });
            }
        });
    }

    pub(super) fn code(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Tabs", "ui.tabs", |ui| {
            ui.tabs(&mut self.file_tab, &[(0, "main.rs"), (1, "Cargo.toml")]);
            let t = ui.theme();
            let lines: &[&str] = match self.file_tab {
                0 => &[
                    "impl App for Counter {",
                    "    fn ui(&mut self, ui: &mut Ui) {",
                    "        ui.button(\"Click\");",
                    "    }",
                    "}",
                ],
                _ => &["[dependencies]", "fui = \"0.1\""],
            };
            // As tall as the longer file, so that switching tabs changes nothing.
            let panel = Style::column().w_fill().h(124).p(12).gap(2).rounded(t.radius).bg(t.muted);
            ui.container(panel).children(|ui| {
                for line in lines {
                    ui.text(line).text_sm().mono();
                }
            });
        });
    }

    pub(super) fn rendering(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Rendering", "ui.number_input", |ui| {
            labelled(ui, "Threads", |ui| {
                ui.number_input(&mut self.threads, 1.0..=16.0).w(120).aria_label("Threads");
            });
            ui.column().w_fill().gap(8).children(|ui| {
                ui.radio(&mut self.redraw, 0, "Only what changed");
                ui.radio(&mut self.redraw, 1, "The whole window");
            });
        });
    }

    pub(super) fn feedback(&mut self, ui: &mut Ui<'_>) {
        let api = if self.in_page {
            "ui.progress"
        } else {
            "ui.toast"
        };
        block(ui, "Feedback", api, |ui| {
            ui.flow().gap(8).children(|ui| {
                if ui.button("Upload").outline().small().clicked() {
                    self.upload = (self.upload + 20).min(100);
                    if !self.in_page {
                        let toast = ui.toast(format_args!("Uploading {}%", self.upload));
                        toast.description("scan-004.pdf").key("upload");
                    }
                }
                if ui.button("Reset").ghost().small().clicked() {
                    self.upload = 0;
                }
                if self.in_page {
                    return;
                }
                if ui.button("Save").outline().small().clicked() {
                    ui.toast("Saved").success();
                }
                if ui.button("Delete").outline().small().clicked() {
                    self.deleted += 3;
                    ui.toast(format_args!("Deleted {} files", self.deleted))
                        .key("deleted")
                        .action("Undo", Command::Undo);
                }
            });
            if ui.action(Command::Undo) {
                self.deleted = 0;
                ui.toast("Restored");
            }
            ui.column().w_fill().gap(10).children(|ui| {
                labelled(ui, "scan-004.pdf", |ui| {
                    ui.text(format_args!("{}%", self.upload)).text_sm().muted();
                });
                ui.progress(f64::from(self.upload) / 100.0).aria_label("Upload");
            });
            ui.flow().gap(6).children(|ui| {
                ui.badge("Draft");
                ui.badge("Synced").icon(IconName::Check);
                ui.badge("Shared");
            });
        });
    }
}
