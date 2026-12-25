//! 动作触发一次、禁用、输入框保留按键与模态对话框。

use super::*;

#[test]
fn a_key_triggers_its_action_once() {
    for query_after in [false, true] {
        let mut harness = editor(Editor {
            query_after,
            ..Editor::default()
        });
        press(&mut harness, Shortcut::command('s'));
        assert_eq!(
            harness.app.count(Command::Save),
            1,
            "query after the button: {query_after}"
        );
        press(&mut harness, Shortcut::new(Key::F5));
        press(&mut harness, Shortcut::command('r'));
        assert_eq!(harness.app.count(Command::Rescan), 2);
        press(&mut harness, Shortcut::command('s').shift());
        assert_eq!(
            harness.app.count(Command::Save),
            1,
            "with Shift held it is a different key"
        );
    }
}

#[test]
fn a_bound_button_triggers_its_action_once() {
    for query_after in [false, true] {
        let mut harness = editor(Editor {
            query_after,
            ..Editor::default()
        });
        let at = harness.get(Role::Button, "保存").center();
        click(&mut harness, at);
        assert_eq!(
            harness.app.count(Command::Save),
            1,
            "query after the button: {query_after}"
        );
        assert_eq!(harness.app.count(Command::Rescan), 0);
    }
}

#[test]
fn a_disabled_action_ignores_keys_and_disables_its_buttons() {
    let mut harness = editor(Editor {
        busy: true,
        ..Editor::default()
    });
    press(&mut harness, Shortcut::new(Key::F5));
    let at = harness.get(Role::Button, "重新扫描").center();
    click(&mut harness, at);
    assert_eq!(harness.app.count(Command::Rescan), 0);
    harness.app.busy = false;
    harness.frame();
    press(&mut harness, Shortcut::new(Key::F5));
    let at = harness.get(Role::Button, "重新扫描").center();
    click(&mut harness, at);
    assert_eq!(harness.app.count(Command::Rescan), 2);
}

#[test]
fn a_focused_text_input_keeps_its_keys() {
    let mut harness = editor(Editor::default());
    press(&mut harness, Shortcut::new('j'));
    press(&mut harness, Shortcut::command('a'));
    assert_eq!(
        (
            harness.app.count(Command::Next),
            harness.app.count(Command::SelectAll)
        ),
        (1, 1)
    );
    let at = harness.only(Role::TextInput).center();
    click(&mut harness, at);
    press(&mut harness, Shortcut::new('j'));
    press(&mut harness, Shortcut::command('a'));
    press(&mut harness, Shortcut::command('s'));
    assert_eq!(
        (
            harness.app.count(Command::Next),
            harness.app.count(Command::SelectAll)
        ),
        (1, 1),
        "characters and select-all go to the input"
    );
    assert_eq!(
        harness.app.count(Command::Save),
        1,
        "the input does not handle ⌘S"
    );
}

#[test]
fn ui_shortcut_skips_keys_the_focused_widget_handles() {
    struct Probe {
        text: String,
        seen: u32,
    }
    impl App for Probe {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            self.seen += u32::from(ui.shortcut_pressed(Shortcut::command('a')));
            ui.text_input(&mut self.text);
        }
    }
    let probe = Probe {
        text: String::new(),
        seen: 0,
    };
    let mut harness = sized(probe, 300.0, 100.0);
    harness.shortcut(Shortcut::command('a'));
    assert_eq!(harness.app.seen, 1);
    let r = harness.only(Role::TextInput).rect();
    harness.click_at((r.x + 4.0, r.y + r.h / 2.0));
    harness.shortcut(Shortcut::command('a'));
    assert_eq!(
        harness.app.seen, 1,
        "select-all goes to the input while it has focus"
    );
}

#[test]
fn a_modal_dialog_keeps_keys_from_actions_outside_it() {
    let mut harness = editor(Editor {
        dialog: true,
        ..Editor::default()
    });
    harness.frame();
    press(&mut harness, Shortcut::new('j'));
    press(&mut harness, Shortcut::command('s'));
    assert_eq!(
        (harness.app.in_dialog, harness.app.count(Command::Next)),
        (1, 0)
    );
    assert_eq!(harness.app.count(Command::Save), 0);
}

#[test]
fn trigger_reports_the_action_within_the_same_frame() {
    let mut harness = editor(Editor::default());
    let passes = harness.app.passes;
    harness.app.palette = Some(Command::Save);
    harness.frame();
    assert_eq!(harness.app.count(Command::Save), 1);
    // The passes trigger, deliver to the app, and show its change.
    assert_eq!(harness.app.passes, passes + 3);
    harness.frame();
    assert_eq!(harness.app.count(Command::Save), 1);
}
