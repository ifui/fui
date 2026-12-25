//! 快捷键类型：修饰键、键码、显示文本与解析，以及构造和匹配用的 impl。

use super::keys::Key;
use super::{Mods, apple};

/// The key of a [`Shortcut`]: a character key or a named key.
///
/// # Examples
///
/// ```
/// use fui::{Key, KeyCode, Shortcut};
///
/// assert_eq!(Shortcut::parse("f5").unwrap().key, KeyCode::Named(Key::F5));
/// assert_eq!(Shortcut::parse("mod-k").unwrap().key, KeyCode::Char('k'));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum KeyCode {
    /// A lowercase character without Shift applied (`1`, not `!`).
    Char(char),
    /// A named key.
    ///
    /// The editing actions (`WordLeft`, `WordRight`, `SelectAll`, `Copy`, `Cut`, `Undo`, `Redo`)
    /// never appear here. Bind the keys that produce them, such as `mod-a`.
    Named(Key),
}

impl From<char> for KeyCode {
    fn from(key: char) -> KeyCode {
        KeyCode::Char(key.to_ascii_lowercase())
    }
}

impl From<Key> for KeyCode {
    fn from(key: Key) -> KeyCode {
        KeyCode::Named(key)
    }
}

/// A key with modifier keys, such as Command + Shift + S or F5.
///
/// See [`Ui::shortcut_pressed`](crate::Ui::shortcut_pressed) and [`Keymap`](crate::Keymap).
///
/// # Examples
///
/// ```
/// use fui::{Key, KeyCode, Shortcut};
///
/// let save_as = Shortcut::command('S').shift();
/// assert_eq!(save_as.key, KeyCode::Char('s'));
/// assert_eq!(Shortcut::parse("mod-shift-s"), Some(save_as));
/// assert_eq!(Shortcut::new(Key::F2), Shortcut::parse("f2").unwrap());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Shortcut {
    /// Modifier keys.
    pub mods: Mods,
    /// Key.
    pub key: KeyCode,
}

/// Writes `⇧⌘S` on macOS and iOS, `Ctrl+Shift+S` elsewhere.
///
/// # Examples
///
/// ```
/// use fui::Shortcut;
///
/// let text = Shortcut::command('s').to_string();
/// assert!(text == "⌘S" || text == "Ctrl+S");
/// ```
impl std::fmt::Display for Shortcut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Mods {
            cmd,
            ctrl,
            alt,
            shift,
        } = self.mods;
        let mods = if apple() {
            [(ctrl, "⌃"), (alt, "⌥"), (shift, "⇧"), (cmd, "⌘")]
        } else {
            [
                (cmd, "Cmd+"),
                (ctrl, "Ctrl+"),
                (alt, "Alt+"),
                (shift, "Shift+"),
            ]
        };
        for (held, text) in mods {
            if held {
                f.write_str(text)?;
            }
        }
        match self.key {
            KeyCode::Char(key) => write!(f, "{}", key.to_uppercase()),
            KeyCode::Named(key) => f.write_str(key_label(key)),
        }
    }
}

fn key_label(key: Key) -> &'static str {
    let (apple, other) = match key {
        Key::Backspace => ("⌫", "Backspace"),
        Key::Delete => ("⌦", "Delete"),
        Key::Insert => ("Insert", "Insert"),
        Key::Left | Key::WordLeft => ("←", "Left"),
        Key::Right | Key::WordRight => ("→", "Right"),
        Key::Up => ("↑", "Up"),
        Key::Down => ("↓", "Down"),
        Key::Home => ("↖", "Home"),
        Key::End => ("↘", "End"),
        Key::Enter => ("↩", "Enter"),
        Key::Tab => ("⇥", "Tab"),
        Key::Space => ("Space", "Space"),
        Key::Escape => ("⎋", "Esc"),
        Key::PageUp => ("⇞", "PageUp"),
        Key::PageDown => ("⇟", "PageDown"),
        Key::SelectAll => ("A", "A"),
        Key::Copy => ("C", "C"),
        Key::Cut => ("X", "X"),
        Key::Undo | Key::Redo => ("Z", "Z"),
        Key::F1 => ("F1", "F1"),
        Key::F2 => ("F2", "F2"),
        Key::F3 => ("F3", "F3"),
        Key::F4 => ("F4", "F4"),
        Key::F5 => ("F5", "F5"),
        Key::F6 => ("F6", "F6"),
        Key::F7 => ("F7", "F7"),
        Key::F8 => ("F8", "F8"),
        Key::F9 => ("F9", "F9"),
        Key::F10 => ("F10", "F10"),
        Key::F11 => ("F11", "F11"),
        Key::F12 => ("F12", "F12"),
    };
    if self::apple() { apple } else { other }
}

impl Shortcut {
    /// Creates a shortcut without modifier keys.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Key, Shortcut};
    /// # fui::doctest::show(move |ui| {
    /// if ui.shortcut_pressed(Shortcut::new(Key::F5)) {
    ///     // Refresh.
    /// }
    /// # });
    /// ```
    pub fn new(key: impl Into<KeyCode>) -> Shortcut {
        Shortcut {
            mods: Mods::default(),
            key: key.into(),
        }
    }

    /// Creates a shortcut with Command on macOS and iOS, Ctrl elsewhere.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Shortcut;
    /// # fui::doctest::show(move |ui| {
    /// if ui.shortcut_pressed(Shortcut::command('o')) {
    ///     // Open.
    /// }
    /// # });
    /// ```
    pub fn command(key: impl Into<KeyCode>) -> Shortcut {
        let mut shortcut = Shortcut::new(key);
        shortcut.mods = shortcut.mods.with_command();
        shortcut
    }

    /// Adds Shift.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Shortcut;
    /// # fui::doctest::show(move |ui| {
    /// if ui.shortcut_pressed(Shortcut::command('z').shift()) {
    ///     // Redo.
    /// }
    /// # });
    /// ```
    #[must_use]
    pub fn shift(mut self) -> Shortcut {
        self.mods.shift = true;
        self
    }

    /// Adds Alt (Option on macOS).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Shortcut;
    ///
    /// let shortcut = Shortcut::command('n').alt();
    /// assert!(shortcut.mods.alt && !shortcut.mods.shift);
    /// ```
    #[must_use]
    pub fn alt(mut self) -> Shortcut {
        self.mods.alt = true;
        self
    }

    /// Adds Control, on every platform.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Shortcut;
    ///
    /// assert_eq!(Shortcut::new('`').ctrl(), Shortcut::parse("ctrl-`").unwrap());
    /// ```
    #[must_use]
    pub fn ctrl(mut self) -> Shortcut {
        self.mods.ctrl = true;
        self
    }

    /// Parses modifier keys and a key joined by `-`, such as `mod-shift-s`, ignoring case.
    ///
    /// `mod` is Command on macOS and iOS and Control elsewhere. `cmd` only exists on macOS and iOS.
    /// The others are `ctrl`, `alt` and `shift`. Keys are characters, `f1` to `f12`, `enter`,
    /// `escape`, `tab`, `space`, `backspace`, `delete`, `insert`, `up`, `down`, `left`, `right`,
    /// `home`, `end`, `pageup` and `pagedown`. Returns `None` for an unknown modifier or key.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Shortcut;
    ///
    /// assert_eq!(Shortcut::parse("Mod-Shift-S"), Some(Shortcut::command('s').shift()));
    /// assert_eq!(Shortcut::parse("hyper-s"), None);
    /// ```
    pub fn parse(text: &str) -> Option<Shortcut> {
        let text = text.trim();
        let (mods, key) = if text == "-" {
            ("", "-")
        } else if let Some(mods) = text.strip_suffix("--") {
            (mods, "-")
        } else {
            text.rsplit_once('-').unwrap_or(("", text))
        };
        let mut shortcut = Shortcut::new(parse_key(key)?);
        for name in mods.split('-').filter(|_| !mods.is_empty()) {
            let mods = &mut shortcut.mods;
            match name.to_ascii_lowercase().as_str() {
                "mod" => *mods = mods.with_command(),
                "cmd" => mods.cmd = true,
                "ctrl" => mods.ctrl = true,
                "alt" => mods.alt = true,
                "shift" => mods.shift = true,
                _ => return None,
            }
        }
        Some(shortcut)
    }
}

fn parse_key(text: &str) -> Option<KeyCode> {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(key), None) if !key.is_whitespace() => Some(KeyCode::from(key)),
        _ => Key::named(text).map(KeyCode::Named),
    }
}
