//! 后绑定覆盖与解析失败保留旧键位。

use super::*;

#[test]
fn a_later_binding_takes_the_key() {
    let keymap = Keymap::new().with_overrides::<Command>("save = f2\nnext = f2").0;
    assert_eq!(keymap.keys(Command::Save).count(), 0);
    assert_eq!(keymap.keys(Command::Next).count(), 1);
}

/// The change shows in the same frame as the click.
#[test]
fn state_changed_by_a_clicked_action_shows_in_the_same_frame() {
    struct Counter {
        saves: u32,
        shown: Vec<u32>,
    }
    impl App for Counter {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            // Declared before the action is handled, so another pass is needed.
            ui.text(self.saves);
            self.shown.push(self.saves);
            if ui.action(Command::Save) {
                self.saves += 1;
            }
            ui.button("Save").action(Command::Save);
        }
    }
    let counter = Counter {
        saves: 0,
        shown: Vec::new(),
    };
    let mut harness = sized(counter, 300.0, 100.0);
    let at = harness.get(Role::Button, "Save").center();
    harness.press_at(at);
    harness.app.shown.clear();
    let output = harness.release_at(at);
    assert_eq!(harness.app.saves, 1);
    assert_eq!(
        harness.app.shown.last(),
        Some(&1),
        "the last build pass shows the new value"
    );
    assert!(
        !output.repaint,
        "this frame is settled and needs no repaint"
    );
}

/// The comma separates, so the text reads back unchanged.
#[test]
fn a_minus_key_followed_by_more_keys_round_trips() {
    let defaults = Keymap::new()
        .bind("mod--", Command::Save)
        .bind("f3", Command::Save)
        .bind("-", Command::Next)
        .bind("f4", Command::Next);
    let text = defaults.to_text::<Command>();
    let (same, problems) = Keymap::new().with_overrides::<Command>(&text);
    assert!(problems.is_empty(), "{text}: {problems:?}");
    assert_eq!(same, defaults);
}

/// Reports the problem and keeps the old keys.
#[test]
fn a_line_of_unknown_keys_keeps_the_old_keys() {
    let defaults = Keymap::new().bind("mod-s", Command::Save);
    let (keymap, problems) = defaults.with_overrides::<Command>("save = hyper-x");
    assert_eq!(
        keymap.keys(Command::Save).collect::<Vec<_>>(),
        [Shortcut::command('s')]
    );
    assert!(matches!(
        problems[..],
        [KeymapProblem::UnknownKey { line: 1, .. }]
    ));
}

#[test]
fn a_byte_order_mark_is_ignored() {
    let (keymap, problems) = Keymap::new().with_overrides::<Command>("\u{feff}save = mod-k\n");
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(
        keymap.keys(Command::Save).collect::<Vec<_>>(),
        [Shortcut::command('k')]
    );
}
