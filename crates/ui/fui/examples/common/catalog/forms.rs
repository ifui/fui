//! 表单字段与表单布局区块。

use super::support::*;
use super::*;

impl Catalog {
    pub(super) fn forms(&mut self, ui: &mut Ui<'_>) {
        group(ui, "Forms");
        row(ui, "ui.field", "Field: a label over a control", |ui| {
            ui.field("Full name").children(|ui| {
                ui.text_input(&mut self.full_name).placeholder("Jane Doe");
            });
        });
        row(ui, "ui.field", "Required, with an error", |ui| {
            // The error shows until the value is one you accept.
            let invalid = !self.email.contains('@');
            let field = ui.field("Email").required();
            let field = field.when(invalid, |f| f.error("Enter an email address."));
            field.children(|ui| {
                ui.text_input(&mut self.email).placeholder("name@example.com");
            });
        });
        row(ui, "ui.field", "With a description", |ui| {
            ui.field("Username").description("Letters, digits and dashes.").children(|ui| {
                ui.text_input(&mut self.username);
            });
        });
        row(ui, "ui.field", "Any control", |ui| {
            let roles = [(0, "Viewer"), (1, "Editor"), (2, "Owner")];
            ui.column().w_fill().gap(16).children(|ui| {
                ui.field("Role").children(|ui| {
                    ui.select(&mut self.role, &roles).w_fill();
                });
                ui.field("Seats").description("From 1 to 99.").children(|ui| {
                    ui.number_input(&mut self.seats, 1..=99).w(120);
                });
                ui.field("About").children(|ui| {
                    ui.text_input(&mut self.about).placeholder("A few words").multiline(3);
                });
                ui.field("Updates").children(|ui| {
                    ui.switch(&mut self.updates, "Email me about new versions");
                });
            });
        });
        row(ui, "ui.field", "Several fields and a submit button", |ui| {
            ui.column().w_fill().gap(16).children(|ui| {
                ui.field("Project").required().children(|ui| {
                    ui.text_input(&mut self.project_name).placeholder("my-app");
                });
                ui.field("Description")
                    .description("Shown on the project page.")
                    .children(|ui| {
                        ui.text_input(&mut self.project_about);
                    });
                ui.row().w_fill().gap(8).justify_end().children(|ui| {
                    ui.button("Cancel").outline();
                    // Nothing to send without the required field.
                    ui.button("Create").primary().disabled(self.project_name.is_empty());
                });
            });
        });
        row(ui, "ui.form", "Form with aligned labels", |ui| {
            ui.form().children(|ui| {
                ui.field("Name").children(|ui| {
                    ui.text_input(&mut self.name).placeholder("Jane Doe");
                });
                ui.field("Seats").children(|ui| {
                    ui.number_input(&mut self.seats, 1..=99).w(120);
                });
            });
        });
        row(ui, "ui.form", "Different controls", |ui| {
            let roles = [(0, "Viewer"), (1, "Editor"), (2, "Owner")];
            ui.form().children(|ui| {
                ui.field("Owner").required().children(|ui| {
                    ui.text_input(&mut self.owner);
                });
                ui.field("Role").children(|ui| {
                    ui.select(&mut self.role, &roles);
                });
                ui.field("Backups").description("Once a day.").children(|ui| {
                    ui.switch(&mut self.backups, "Enabled");
                });
            });
        });
    }
}
