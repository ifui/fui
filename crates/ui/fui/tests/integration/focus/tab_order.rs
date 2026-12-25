//! Tab 顺序、输入框、滑块、对话框与快捷键。

use super::*;

#[test]
fn tab_moves_focus_in_order_and_space_activates() {
    let mut harness = form(Form::default());
    // The second Tab reaches the button.
    tab(&mut harness, 2, false);
    keys(&mut harness, &[Key::Space]);
    assert_eq!(harness.app.clicks, 1);
    tab(&mut harness, 1, false);
    keys(&mut harness, &[Key::Space]);
    assert!(harness.app.agree);
    tab(&mut harness, 1, true);
    keys(&mut harness, &[Key::Enter]);
    assert_eq!(harness.app.clicks, 2);
    assert_eq!(harness.app.name, "", "the space did not land in the input");
}

#[test]
fn tabbing_into_an_input_selects_its_text() {
    let mut harness = form(Form {
        name: "旧名字".into(),
        ..Form::default()
    });
    tab(&mut harness, 1, false);
    harness.type_text("新");
    assert_eq!(harness.app.name, "新");
}

#[test]
fn arrows_adjust_the_focused_slider_tabs_and_select() {
    let mut harness = form(Form::default());
    tab(&mut harness, 4, false);
    keys(&mut harness, &[Key::Right, Key::Right, Key::Right]);
    assert_eq!(harness.app.volume, 3.0);
    keys(&mut harness, &[Key::End]);
    assert_eq!(harness.app.volume, 10.0);
    tab(&mut harness, 1, false);
    keys(&mut harness, &[Key::Right, Key::Right, Key::Right]);
    assert_eq!(harness.app.tab, 2, "stops at the last one");
    tab(&mut harness, 1, false);
    keys(&mut harness, &[Key::Down]);
    assert_eq!(harness.app.fruit, 1);
    keys(&mut harness, &[Key::Up, Key::Up]);
    assert_eq!(harness.app.fruit, 0);
}

#[test]
fn dialogs_keep_focus_inside() {
    let mut harness = form(Form {
        dialog: true,
        ..Form::default()
    });
    for _ in 0..5 {
        tab(&mut harness, 1, false);
        keys(&mut harness, &[Key::Space]);
    }
    assert_eq!(
        (
            harness.app.dialog_clicks,
            harness.app.clicks,
            harness.app.agree
        ),
        (5, 0, false)
    );
}

#[test]
fn shortcuts_are_reported_to_the_ui() {
    let mut harness = form(Form::default());
    harness.shortcut(Shortcut::command('S'));
    harness.frame();
    assert_eq!(harness.app.saved, 1);
    harness.shortcut(Shortcut::command('s').shift());
    assert_eq!(
        harness.app.saved, 1,
        "with Shift held it is a different shortcut"
    );
}

#[test]
fn clear_focus_takes_the_keyboard_from_widgets_but_not_from_an_open_menu() {
    use fui::accesskit::Role;

    #[derive(Default)]
    struct Editor {
        query: String,
        typed: String,
        holds: bool,
        focus: bool,
        copied: bool,
    }

    impl App for Editor {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let input = ui.text_input(&mut self.query).response();
            if std::mem::take(&mut self.focus) {
                ui.focus(&input);
            }
            // Before the menu, and every frame, as an app that has the keyboard does.
            if self.holds {
                ui.clear_focus();
                self.typed.push_str(&ui.input().text);
            }
            let more = ui.button("More").response();
            ui.dropdown_menu(&more).children(|ui| {
                self.copied |= ui.menu_item("Copy").clicked();
            });
            if ui.button("Settings").clicked() {
                ui.open_dialog("settings");
            }
            ui.dialog("settings").title("Settings").children(|ui| {
                if ui.button("Done").clicked() {
                    ui.close_dialog("settings");
                }
            });
        }
    }

    let mut harness = window(Editor::default());
    harness.app.focus = true;
    assert!(harness.frame().ime);
    harness.app.holds = true;
    assert!(!harness.frame().ime, "the input method closes at once");
    harness.type_text("a");
    assert_eq!(
        (harness.app.query.as_str(), harness.app.typed.as_str()),
        ("", "a")
    );

    harness.click(Role::Button, "More");
    harness.key(Key::Down);
    harness.key(Key::Enter);
    assert!(
        harness.app.copied,
        "the menu is still used from the keyboard"
    );

    // A request that waits for the dialog to close is dropped with the focus.
    harness.app.holds = false;
    harness.click(Role::Button, "Settings");
    (harness.app.holds, harness.app.focus) = (true, true);
    harness.frame();
    harness.app.holds = false;
    harness.click(Role::Button, "Done");
    assert!(!harness.frame().ime);

    harness.app.focus = true;
    assert!(harness.frame().ime, "the input can take the focus again");
}
