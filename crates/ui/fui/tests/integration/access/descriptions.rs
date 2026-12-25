//! 控件描述来自应用或提示气泡。

use super::*;

#[test]
fn controls_are_described_by_the_app_else_by_their_tooltip() {
    #[derive(Default)]
    struct Settings {
        sync: bool,
        name: String,
        fruit: usize,
    }

    impl App for Settings {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.switch(&mut self.sync, "Sync")
                .tooltip("Syncs now")
                .aria_description("Every hour");
            ui.button("Save").tooltip("Writes the file");
            ui.button("Close").tooltip("Close");
            ui.combobox(&mut self.fruit, &[(0, "Pear")])
                .aria_label("Fruit")
                .aria_description("One a day");
            ui.field("Name").description("As on the passport").children(|ui| {
                ui.text_input(&mut self.name).tooltip("Your name");
            });
        }
    }

    let harness = window(Settings::default());
    for (role, name, description) in [
        (Role::Switch, "Sync", Some("Every hour")),
        (Role::Button, "Save", Some("Writes the file")),
        // The tooltip only repeats the name.
        (Role::Button, "Close", None),
        (Role::TextInput, "Name", Some("As on the passport")),
        // The input inside a combobox is what is named and described.
        (Role::ComboBox, "Fruit", Some("One a day")),
    ] {
        assert_eq!(
            harness.get(role, name).node.description(),
            description,
            "{name}"
        );
    }
}
