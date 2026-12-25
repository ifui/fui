//! 浮层内表单与文本右键编辑菜单。

use super::*;

#[derive(Default)]
struct FormPop {
    name: String,
    plan: u8,
    open: bool,
    saved: Option<String>,
}

impl App for FormPop {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20)).children(|ui| {
            let r = ui.button("Rename").response();
            let shown = ui.popover(&r).w(260).children(|ui| {
                ui.field("Name").children(|ui| {
                    ui.text_input(&mut self.name).w_fill();
                });
                ui.field("Plan").children(|ui| {
                    let plans = [(0, "Free"), (1, "Pro")];
                    ui.select(&mut self.plan, &plans).w_fill();
                });
                if ui.button("Save").primary().clicked() {
                    self.saved = Some(self.name.clone());
                    ui.close_popover();
                }
            });
            self.open = shown.is_some();
        });
    }
}

#[test]
fn a_form_in_a_popover_takes_text_and_opens_its_own_popups() {
    let mut harness = large(FormPop::default());
    harness.click(Role::Button, "Rename");
    assert!(harness.app.open);
    // Typing goes to the input, and the popover stays.
    harness.click(Role::TextInput, "Name");
    harness.type_text("Report");
    assert_eq!(harness.app.name, "Report");
    assert!(harness.app.open);
    // A select in it opens over it, and choosing an option closes only the select.
    harness.click(Role::ComboBox, "Plan");
    harness.click(Role::ListBoxOption, "Pro");
    assert_eq!(harness.app.plan, 1);
    assert!(harness.app.open, "choosing an option keeps the popover");
    // The button in it reads the form and closes the popover.
    harness.click(Role::Button, "Save");
    assert_eq!(harness.app.saved.as_deref(), Some("Report"));
    assert!(!harness.app.open);
}

#[test]
fn a_right_click_on_text_opens_its_edit_menu_unless_the_app_gives_one() {
    use crate::common::window;

    struct Notes {
        body: String,
        title: String,
    }
    impl App for Notes {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let list = ui.list(1).h(40).show(|ui, _| {
                ui.text_input(&mut self.body);
            });
            ui.context_menu(&list).children(|ui| ui.menu_item("List").clicked());
            let title = ui.text_input(&mut self.title).response();
            ui.context_menu(&title).children(|ui| ui.menu_item("Rename").clicked());
            ui.text("From a label").selectable();
        }
    }

    let mut harness = window(Notes {
        body: "hello world".into(),
        title: "Draft".into(),
    });
    let menu = |harness: &mut Harness<Notes>, on: &Element| {
        harness.secondary_click_at(on.center());
        let items = harness.all(Role::MenuItem);
        let names = items.iter().map(|item| item.name().unwrap_or_default().to_owned());
        names.collect::<Vec<_>>()
    };
    let choose =
        |harness: &mut Harness<Notes>, item: &str| harness.click(Role::MenuItem, item).clipboard;
    let body = harness.all(Role::TextInput).swap_remove(0);
    let edit = ["Cut", "Copy", "Paste", "Select All"];
    assert_eq!(menu(&mut harness, &body), edit, "not the list's around it");
    choose(&mut harness, "Select All");
    menu(&mut harness, &body);
    assert_eq!(choose(&mut harness, "Cut").as_deref(), Some("hello world"));
    assert_eq!(harness.app.body, "");

    let title = harness.all(Role::TextInput).pop().unwrap();
    assert_eq!(menu(&mut harness, &title), ["Rename"], "the app's own");
    harness.key(Key::Escape);

    let label = harness.get(Role::Label, "From a label");
    assert_eq!(menu(&mut harness, &label), ["Copy", "Select All"]);
    choose(&mut harness, "Select All");
    menu(&mut harness, &label);
    assert_eq!(
        choose(&mut harness, "Copy").as_deref(),
        Some("From a label")
    );
}
