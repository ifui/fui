//! Actions and keymaps: triggering, what blocks keys, and reading and writing key text.

use crate::common::sized;
use fui::{Action, App, Key, KeyCode, Keymap, KeymapProblem, Mods, Shortcut, Ui};
use fui_test::{Harness, Role};

fui::actions! {
    enum Command {
        Save = "save",
        Rescan = "rescan",
        SelectAll = "select-all",
        Next = "next",
    }
}

#[derive(Default)]
struct Editor {
    text: String,
    busy: bool,
    dialog: bool,
    /// Query the action after declaring the button.
    query_after: bool,
    /// Triggered by `Ui::trigger` next frame.
    palette: Option<Command>,
    counts: [u32; 4],
    in_dialog: u32,
    save_key: Option<Shortcut>,
    passes: u32,
}

impl Editor {
    fn handle(&mut self, ui: &Ui<'_>) {
        for &command in Command::all() {
            if ui.action(command) {
                self.counts[command as usize] += 1;
            }
        }
    }

    fn count(&self, command: Command) -> u32 {
        self.counts[command as usize]
    }
}

impl App for Editor {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.passes += 1;
        ui.set_action_enabled(Command::Rescan, !self.busy);
        if let Some(command) = self.palette.take() {
            ui.trigger(command);
        }
        if !self.query_after {
            self.handle(ui);
        }
        self.save_key = ui.key_for(Command::Save);
        ui.button("保存").action(Command::Save);
        ui.button("重新扫描").action(Command::Rescan);
        ui.text_input(&mut self.text);
        if self.dialog {
            ui.open_dialog("dialog");
        }
        let mut in_dialog = 0;
        ui.dialog("dialog").title("对话框").children(|ui| {
            in_dialog += u32::from(ui.action(Command::Next));
        });
        self.in_dialog += in_dialog;
        self.dialog = ui.is_dialog_open("dialog");
        if self.query_after {
            self.handle(ui);
        }
    }
}

/// The editor with the keys bound and its second frame built.
fn editor(app: Editor) -> Harness<Editor> {
    let mut harness = sized(app, 400.0, 400.0);
    harness.ctx.set_keymap(
        Keymap::new()
            .bind("mod-s", Command::Save)
            .bind("f5", Command::Rescan)
            .bind("mod-r", Command::Rescan)
            .bind("mod-a", Command::SelectAll)
            .bind("j", Command::Next),
    );
    harness.frame();
    harness
}

/// Presses `shortcut`, then draws an idle frame.
fn press(harness: &mut Harness<Editor>, shortcut: Shortcut) {
    harness.ctx.input.shortcuts.push(shortcut);
    if let Some(key) = editing_key(shortcut) {
        harness.ctx.input.keys.push(key);
    }
    harness.frame();
    harness.frame();
}

fn click(harness: &mut Harness<Editor>, at: (f32, f32)) {
    harness.move_to(at);
    harness.click_at(at);
    harness.frame();
}

/// The editing key a host sends with a shortcut; only select all is needed.
fn editing_key(shortcut: Shortcut) -> Option<Key> {
    (shortcut == Shortcut::command('a')).then_some(Key::SelectAll)
}

mod bindings;
mod dispatch;
mod text;
