//! 快捷键的文本化、平台可用性与编辑动作匹配。

use super::keys::{KEY_NAMES, Key};
use super::shortcut::{KeyCode, Shortcut};
use super::{Mods, apple};

impl Shortcut {
    /// The text [`Shortcut::parse`] reads back as this shortcut, such as `mod-shift-s`, as a keymap
    /// writes it: for a library that registers system-wide shortcuts or menu accelerators, which
    /// then needs names for these keys only. Command on macOS and iOS, and Control elsewhere, is
    /// `mod`.
    ///
    /// Returns `None` for a key without a name, such as [`Key::SelectAll`] or a space character.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Key, Shortcut};
    ///
    /// let save_as = Shortcut::command('s').shift();
    /// assert_eq!(save_as.to_text().as_deref(), Some("mod-shift-s"));
    /// assert_eq!(Shortcut::parse("mod-shift-s"), Some(save_as));
    /// assert_eq!(Shortcut::new(Key::SelectAll).to_text(), None);
    /// ```
    pub fn to_text(self) -> Option<String> {
        let mut text = String::new();
        self.write_text(&mut text).then_some(text)
    }

    /// Writes [`Self::to_text`] to `out` and returns true, or returns false for a key without a
    /// name and writes nothing.
    pub(crate) fn write_text(self, out: &mut String) -> bool {
        let mut char = [0; 4];
        let key = match self.key {
            // Lowercase, as parsing makes it.
            KeyCode::Char(key) if !key.is_whitespace() => {
                &*key.to_ascii_lowercase().encode_utf8(&mut char)
            }
            KeyCode::Char(_) => return false,
            KeyCode::Named(key) => match KEY_NAMES.iter().find(|(_, k)| *k == key) {
                Some(&(name, _)) => name,
                None => return false,
            },
        };
        let Mods {
            cmd,
            ctrl,
            alt,
            shift,
        } = self.mods;
        let (cmd, ctrl) = if apple() { (false, ctrl) } else { (cmd, false) };
        let command = self.mods.command();
        for (held, name) in [
            (command, "mod"),
            (cmd, "cmd"),
            (ctrl, "ctrl"),
            (alt, "alt"),
            (shift, "shift"),
        ] {
            if held {
                out.push_str(name);
                out.push('-');
            }
        }
        out.push_str(key);
        true
    }

    /// Shortcuts with Command exist only on Apple platforms.
    pub(crate) fn available(self) -> bool {
        apple() || !self.mods.cmd
    }

    pub(crate) fn editing(self) -> Option<Key> {
        let Mods {
            cmd,
            ctrl,
            alt,
            shift,
        } = self.mods;
        let command = self.mods.command();
        let word = if apple() { alt } else { ctrl };
        match self.key {
            // Outside Apple platforms, Control + Insert copies and Shift + Delete cuts.
            KeyCode::Named(Key::Insert) if !apple() && ctrl && !shift => Some(Key::Copy),
            KeyCode::Named(Key::Delete) if !apple() && shift && !ctrl => Some(Key::Cut),
            KeyCode::Named(Key::Left) if apple() && cmd => Some(Key::Home),
            KeyCode::Named(Key::Right) if apple() && cmd => Some(Key::End),
            KeyCode::Named(Key::Left) if word => Some(Key::WordLeft),
            KeyCode::Named(Key::Right) if word => Some(Key::WordRight),
            KeyCode::Named(Key::Space) if command => None,
            KeyCode::Named(key) => Some(key),
            KeyCode::Char('a') if command => Some(Key::SelectAll),
            KeyCode::Char('c') if command => Some(Key::Copy),
            KeyCode::Char('x') if command => Some(Key::Cut),
            KeyCode::Char('z') if command && shift => Some(Key::Redo),
            KeyCode::Char('z') if command => Some(Key::Undo),
            KeyCode::Char('y') if command && !apple() => Some(Key::Redo),
            KeyCode::Char(_) => None,
        }
    }

    /// Pastes: Command or Control + V, or Shift + Insert outside Apple platforms.
    pub(crate) fn pastes(self) -> bool {
        match self.key {
            KeyCode::Char('v') => self.mods.command(),
            KeyCode::Named(Key::Insert) => !apple() && self.mods.shift && !self.mods.ctrl,
            _ => false,
        }
    }

    /// Characters without the command key or Control (Option is fine on macOS), and paste.
    pub(crate) fn types_text(self) -> bool {
        let Mods { cmd, ctrl, alt, .. } = self.mods;
        match self.key {
            _ if self.pastes() => true,
            KeyCode::Char(_) => !cmd && !ctrl && (apple() || !alt),
            KeyCode::Named(_) => false,
        }
    }
}
