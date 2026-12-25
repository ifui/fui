//! 下拉菜单、右键菜单、菜单栏、提示与悬停卡片区块。

use super::support::*;
use super::*;

impl Catalog {
    pub(super) fn menu_rows(&mut self, ui: &mut Ui<'_>) {
        row(ui, "ui.dropdown_menu", "Dropdown menu", |ui| {
            let more = ui.button("Options").outline().icon_end(IconName::ChevronDown);
            let more = more.response();
            ui.dropdown_menu(&more).children(|ui| {
                ui.menu_label("My account");
                ui.menu_item("Profile").icon(IconName::User);
                ui.menu_item("Settings")
                    .icon(IconName::Settings)
                    .shortcut(Shortcut::command(','));
                ui.menu_separator();
                ui.menu_item("Sign out").danger();
            });
        });
        row(ui, "ui.dropdown_menu", "Sections and descriptions", |ui| {
            let more = ui
                .button("More")
                .icon(IconName::More)
                .icon_only()
                .ghost()
                .tooltip("More actions")
                .response();
            ui.dropdown_menu(&more).children(|ui| {
                ui.menu_label("Actions");
                ui.menu_item("New file")
                    .icon(IconName::Plus)
                    .description("Create a new file")
                    .shortcut(Shortcut::command('n'));
                ui.menu_item("Edit file")
                    .icon(IconName::Edit)
                    .description("Make changes")
                    .shortcut(Shortcut::command('e'));
                ui.menu_separator();
                ui.menu_label("Danger zone");
                ui.menu_item("Delete file")
                    .icon(IconName::Trash)
                    .description("Move to trash")
                    .danger();
            });
        });
        row(
            ui,
            "ui.dropdown_menu",
            "Several switched on at once",
            |ui| {
                let view = ui.button("View").outline().icon_end(IconName::ChevronDown);
                let view = view.response();
                // A checked item leaves the menu open, so several can be changed in a row.
                ui.dropdown_menu(&view).children(|ui| {
                    ui.menu_label("Show");
                    for (shown, name) in
                        self.menu_shown.iter_mut().zip(["Toolbar", "Sidebar", "Status bar"])
                    {
                        if ui.menu_item(name).checked(*shown).clicked() {
                            *shown = !*shown;
                        }
                    }
                });
            },
        );
        row(ui, "ui.dropdown_menu", "Disabled items", |ui| {
            let edit = ui.button("Edit").outline().icon_end(IconName::ChevronDown);
            let edit = edit.response();
            ui.dropdown_menu(&edit).children(|ui| {
                ui.menu_item("Undo").shortcut(Shortcut::command('z'));
                ui.menu_item("Redo").shortcut(Shortcut::command('z').shift()).disabled(true);
                ui.menu_separator();
                ui.menu_item("Paste").shortcut(Shortcut::command('v')).disabled(true);
            });
        });
        row(ui, "ui.context_menu", "Context menu", |ui| {
            let area = ui.row().w_fill().h(160).center().bg_muted().rounded_md();
            let ((), area) = area.children_with_response(|ui| {
                ui.text("Right-click in this area").text_sm().muted();
            });
            // Any menu content: labels, icons, shortcuts, separators, disabled and danger items.
            ui.context_menu(&area).children(|ui| {
                ui.menu_label("Edit");
                ui.menu_item("Undo").icon(IconName::Undo).shortcut(Shortcut::command('z'));
                ui.menu_item("Redo")
                    .icon(IconName::Redo)
                    .shortcut(Shortcut::command('z').shift())
                    .disabled(true);
                ui.menu_separator();
                ui.menu_item("Cut").shortcut(Shortcut::command('x'));
                ui.menu_item("Copy").shortcut(Shortcut::command('c'));
                ui.menu_item("Paste").shortcut(Shortcut::command('v'));
                ui.menu_separator();
                ui.menu_item("Delete").icon(IconName::Trash).danger();
            });
        });
        row(ui, "ui.menu_bar · ui.menu", "Menu bar and menus", |ui| {
            ui.menu_bar().children(|ui| {
                ui.menu("File").children(|ui| {
                    ui.menu_item("New").shortcut(Shortcut::command('n'));
                    ui.menu_item("Open…").shortcut(Shortcut::command('o'));
                    ui.menu_separator();
                    ui.menu_item("Save").shortcut(Shortcut::command('s'));
                    ui.menu_item("Save As…").shortcut(Shortcut::command('s').shift());
                });
                ui.menu("Edit").children(|ui| {
                    ui.menu_item("Undo").shortcut(Shortcut::command('z'));
                    ui.menu_item("Redo").shortcut(Shortcut::command('z').shift());
                    ui.menu_separator();
                    ui.menu_item("Cut").shortcut(Shortcut::command('x'));
                    ui.menu_item("Copy").shortcut(Shortcut::command('c'));
                    ui.menu_item("Paste").shortcut(Shortcut::command('v'));
                });
                ui.menu("View").children(|ui| {
                    ui.menu_item("Zoom In").shortcut(Shortcut::command('+'));
                    ui.menu_item("Zoom Out").shortcut(Shortcut::command('-'));
                    ui.menu_separator();
                    ui.menu_item("Full Screen").shortcut(Shortcut::command('f').shift());
                });
                ui.menu("Help").children(|ui| {
                    ui.menu_item("Documentation");
                    ui.menu_item("Keyboard Shortcuts");
                });
            });
        });
        row(
            ui,
            "ui.menu_item",
            "Menu items, separator, group label",
            |ui| {
                ui.menu_bar().children(|ui| {
                    ui.menu("File").children(|ui| {
                        ui.menu_label("Document");
                        ui.menu_item("New").icon(IconName::File).shortcut(Shortcut::command('n'));
                        ui.menu_item("Open…")
                            .icon(IconName::Folder)
                            .shortcut(Shortcut::command('o'));
                        ui.menu_item("Download").icon(IconName::Download);
                        ui.menu_separator();
                        ui.menu_label("Share");
                        ui.menu_item("Copy Link")
                            .icon(IconName::Copy)
                            .shortcut(Shortcut::command('l'));
                        ui.menu_item("Send by Mail").icon(IconName::Mail);
                        ui.menu_separator();
                        ui.menu_item("Delete").icon(IconName::Trash).danger();
                    });
                    ui.menu("Edit").children(|ui| {
                        ui.menu_label("Clipboard");
                        ui.menu_item("Cut").shortcut(Shortcut::command('x'));
                        ui.menu_item("Copy").icon(IconName::Copy).shortcut(Shortcut::command('c'));
                        ui.menu_item("Paste").shortcut(Shortcut::command('v'));
                    });
                });
            },
        );
        row(ui, "ui.menu_item", "Disabled", |ui| {
            ui.menu_bar().children(|ui| {
                ui.menu("Edit").children(|ui| {
                    // Nothing to redo, and nothing selected to cut or copy.
                    ui.menu_item("Undo").shortcut(Shortcut::command('z'));
                    ui.menu_item("Redo").shortcut(Shortcut::command('z').shift()).disabled(true);
                    ui.menu_separator();
                    ui.menu_item("Cut").shortcut(Shortcut::command('x')).disabled(true);
                    ui.menu_item("Copy").shortcut(Shortcut::command('c')).disabled(true);
                    ui.menu_item("Paste").shortcut(Shortcut::command('v'));
                });
                ui.menu("View").children(|ui| {
                    ui.menu_item("Zoom In").shortcut(Shortcut::command('+'));
                    ui.menu_item("Zoom Out").shortcut(Shortcut::command('-')).disabled(true);
                });
            });
        });
        row(ui, "ui.toast", "Toast, dismisses itself", |ui| {
            if ui.button("Show toast").outline().clicked() {
                ui.toast("Saved").success();
            }
        });
        row(ui, "ui.toast", "Tone and description", |ui| {
            if ui.button("Show error").outline().clicked() {
                ui.toast("Upload failed")
                    .description("Check your connection and try again.")
                    .danger();
            }
        });
        row(ui, "ui.toast", "Several at once", |ui| {
            // Each has a key of its own, so a new one joins the stack. Point at the stack to open it.
            if ui.button("Add toast").outline().clicked() {
                self.toasts += 1;
                let toast = ui.toast(format_args!("Message {}", self.toasts));
                toast.description("Point at the stack to open it.").key(self.toasts);
            }
        });
        row(ui, "ui.toast", "With an action", |ui| {
            if ui.button("Delete note").outline().clicked() {
                ui.toast("Note deleted").action("Undo", Command::Undo);
            }
            // True once, in the frame the toast's button is pressed.
            if ui.action(Command::Undo) {
                ui.toast("Note restored").success();
            }
        });
        row(ui, "ui.toast", "Position", |ui| {
            ui.grid_cols(3).gap(8).children(|ui| {
                for (name, position) in [
                    ("Top left", ToastPosition::TopLeft),
                    ("Top center", ToastPosition::TopCenter),
                    ("Top right", ToastPosition::TopRight),
                    ("Bottom left", ToastPosition::BottomLeft),
                    ("Bottom center", ToastPosition::BottomCenter),
                    ("Bottom right", ToastPosition::BottomRight),
                ] {
                    if ui.button(name).outline().w_fill().clicked() {
                        // For this toast and the ones after it.
                        ui.set_toast_position(position);
                        ui.toast(name);
                    }
                }
            });
        });
        row(ui, "ui.toast", "Stays until closed", |ui| {
            ui.row().gap(8).children(|ui| {
                if ui.button("Start").outline().clicked() {
                    // The key names the toast, to update or close it later.
                    ui.toast("Exporting…").key("export").persistent();
                }
                if ui.button("Finish").outline().clicked() {
                    ui.close_toast("export");
                }
            });
        });
        row(
            ui,
            "tooltip (any widget)",
            "Appears after hovering for a moment",
            |ui| {
                ui.button("Hover me").outline().tooltip("This is a tooltip");
            },
        );
        row(
            ui,
            "ui.tooltip_with",
            "Placed on a side, after a delay",
            |ui| {
                let hover = ui.button("Hover me").outline().response();
                ui.tooltip_with(&hover, "On top, centered, after 600 ms")
                    .side(Side::Top)
                    .align(Align::Center)
                    .delay(std::time::Duration::from_millis(600));
            },
        );
        row(ui, "ui.tooltip_with", "With content of its own", |ui| {
            let hover = ui.button("Hover me").outline().response();
            ui.tooltip_with(&hover, "Save: writes the file to disk").children(|ui| {
                ui.text("Save").font_medium();
                ui.text("Writes the file to disk");
            });
        });
        row(
            ui,
            "ui.hover_card",
            "Opens while the pointer rests on the trigger",
            |ui| {
                let name = ui.button("@fui").link().response();
                ui.hover_card(&name).w(260).children(|ui| {
                    ui.text("FUI").font_semibold();
                    ui.text("Native interfaces drawn on the CPU.").text_sm().muted();
                });
            },
        );
    }
}
