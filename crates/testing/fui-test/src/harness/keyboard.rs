//! 键盘输入：按键、快捷键、修饰键、组合输入与文本。

use super::*;
use fui::{Key, KeyCode, Mods, Shortcut};

/// The keyboard.
impl<A: App> Harness<A> {
    /// Presses a key alone, as [`shortcut`](Harness::shortcut) does with no modifier keys.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Key;
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Counter(u32);
    /// # impl fui::App for Counter {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         if ui.button("Add one").clicked() {
    /// #             self.0 += 1;
    /// #         }
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Counter(0));
    /// harness.key(Key::Tab);
    /// harness.key(Key::Enter);
    /// assert_eq!(harness.app.0, 1);
    /// ```
    pub fn key(&mut self, key: Key) -> FrameOutput {
        self.shortcut(Shortcut::new(key))
    }

    /// Presses a key with modifier keys held, and brings what a window brings with the press: the
    /// shortcut, the editing key it stands for, Shift and the command key held for that frame,
    /// and the character of a key pressed alone.
    ///
    /// What a character key types with Shift or Option depends on the keyboard: give it with
    /// [`type_text`](Harness::type_text). There is no clipboard here: what a copy takes is in the
    /// [`clipboard`](FrameOutput::clipboard) of the frame returned, and what a paste brings is
    /// put in [`ctx.input.text`](fui::Input::text) before its shortcut.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Shortcut;
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Form(String);
    /// # impl fui::App for Form {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.field("Name").children(|ui| {
    /// #             ui.text_input(&mut self.0);
    /// #         });
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Form("Ada".into()));
    /// harness.click(Role::TextInput, "Name");
    /// harness.shortcut(Shortcut::command('a'));
    /// let output = harness.shortcut(Shortcut::command('x'));
    /// assert_eq!(output.clipboard.as_deref(), Some("Ada"));
    /// assert_eq!(harness.app.0, "");
    /// ```
    pub fn shortcut(&mut self, shortcut: Shortcut) -> FrameOutput {
        let input = &mut self.ctx.input;
        let held = (input.shift, input.command);
        let mods = shortcut.mods;
        // The command key is the one a shortcut made for it holds.
        let command = Shortcut::command(shortcut.key).mods;
        input.shift |= mods.shift;
        input.command |= (command.cmd && mods.cmd) || (command.ctrl && mods.ctrl);
        input.push_shortcut(shortcut);
        if let KeyCode::Char(c) = shortcut.key
            && mods == Mods::default()
        {
            input.text.push(c);
        }
        let output = self.frame();
        (self.ctx.input.shift, self.ctx.input.command) = held;
        output
    }

    /// Holds Shift down for what follows, or lets it go: a click with it extends a selection.
    /// No frame is drawn. A key pressed with Shift needs none of this: give it as
    /// [`Shortcut::shift`] to [`shortcut`](Harness::shortcut).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # use std::collections::BTreeSet;
    /// # struct Files(BTreeSet<usize>);
    /// # impl fui::App for Files {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         let columns = [fui::TableColumn::new("Name")];
    /// #         ui.table(&columns, 5).selection(&mut self.0).show(|row, i| {
    /// #             row.text(format!("File {i}"));
    /// #         });
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Files(BTreeSet::new()));
    /// harness.click(Role::Label, "File 1");
    /// harness.hold_shift(true);
    /// harness.click(Role::Label, "File 3");
    /// harness.hold_shift(false);
    /// assert_eq!(harness.app.0, BTreeSet::from([1, 2, 3]));
    /// ```
    pub fn hold_shift(&mut self, held: bool) {
        self.ctx.input.shift = held;
    }

    /// Holds the command key down for what follows, or lets it go: Command on Apple platforms
    /// and Control elsewhere. A click with it adds a row to a selection or takes it out. No frame
    /// is drawn.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # use std::collections::BTreeSet;
    /// # struct Files(BTreeSet<usize>);
    /// # impl fui::App for Files {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         let columns = [fui::TableColumn::new("Name")];
    /// #         ui.table(&columns, 5).selection(&mut self.0).show(|row, i| {
    /// #             row.text(format!("File {i}"));
    /// #         });
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Files(BTreeSet::new()));
    /// harness.click(Role::Label, "File 1");
    /// harness.hold_command(true);
    /// harness.click(Role::Label, "File 3");
    /// harness.hold_command(false);
    /// assert_eq!(harness.app.0, BTreeSet::from([1, 3]));
    /// ```
    pub fn hold_command(&mut self, held: bool) {
        self.ctx.input.command = held;
    }

    /// Shows `preedit` as the text an input method is composing in the widget that has the
    /// keyboard: what is typed before a candidate is chosen. [`type_text`](Harness::type_text)
    /// commits text and ends the composition; an empty `preedit` cancels it. The caret is at the
    /// end of `preedit`: one placed inside it is set in `ctx.input.preedit_cursor`.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Form(String);
    /// # impl fui::App for Form {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.field("Name").children(|ui| {
    /// #             ui.text_input(&mut self.0);
    /// #         });
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Form(String::new()));
    /// harness.click(Role::TextInput, "Name");
    /// harness.compose("nihao");
    /// assert_eq!(harness.app.0, "", "not text of the app's yet");
    /// harness.type_text("你好");
    /// assert_eq!(harness.app.0, "你好");
    /// ```
    pub fn compose(&mut self, preedit: &str) -> FrameOutput {
        let input = &mut self.ctx.input;
        input.preedit.clear();
        input.preedit.push_str(preedit);
        input.preedit_cursor = None;
        self.frame()
    }

    /// Enters text into the widget that has the keyboard, as typed or as an input method
    /// commits it, which ends a composition. No key presses come with it: a single character
    /// that is a shortcut is pressed with [`shortcut`](Harness::shortcut).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Key;
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Form(String);
    /// # impl fui::App for Form {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.field("Name").children(|ui| {
    /// #             ui.text_input(&mut self.0);
    /// #         });
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Form(String::new()));
    /// harness.click(Role::TextInput, "Name");
    /// harness.type_text("Adaa");
    /// harness.key(Key::Backspace);
    /// assert_eq!(harness.app.0, "Ada");
    /// ```
    pub fn type_text(&mut self, text: &str) -> FrameOutput {
        let input = &mut self.ctx.input;
        input.preedit.clear();
        input.preedit_cursor = None;
        input.text.push_str(text);
        self.frame()
    }
}
