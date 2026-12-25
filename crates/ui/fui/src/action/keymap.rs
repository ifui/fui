//! 键位映射表：绑定/解绑快捷键、读写覆盖文本、按动作查询与查找按键，以及覆盖文本的解析和问题枚举。

use std::fmt;

use super::*;
use crate::input::Shortcut;

/// Key bindings from shortcuts to [actions](Action).
///
/// Set with [`Options::keymap`](crate::Options::keymap) or [`Ui::set_keymap`] and shared by all
/// windows. A shortcut triggers one action. An action may have several shortcuts.
///
/// # Examples
///
/// ```
/// use fui::{Keymap, Options, Shortcut};
///
/// fui::actions! {
///     enum Command {
///         Save = "save",
///         Rescan = "rescan",
///     }
/// }
///
/// let keymap = Keymap::new()
///     .bind("mod-s", Command::Save)
///     .bind("f5", Command::Rescan)
///     .bind("mod-r", Command::Rescan);
/// assert_eq!(keymap.keys(Command::Rescan).count(), 2);
/// let options = Options::new("Editor").keymap(keymap);
/// ```
///
/// [`Ui::set_keymap`]: crate::Ui::set_keymap
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Keymap {
    /// In binding order.
    bindings: Vec<(Shortcut, ActionKey)>,
}

impl Keymap {
    /// Creates an empty keymap.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Keymap;
    ///
    /// assert_eq!(Keymap::new(), Keymap::default());
    /// ```
    pub fn new() -> Keymap {
        Keymap::default()
    }

    /// Binds `key` (see [`Shortcut::parse`]) to `action`, taking it from any other action.
    ///
    /// # Panics
    ///
    /// In debug builds, on an unreadable or taken key. Release builds skip unreadable keys.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Keymap, Shortcut};
    ///
    /// fui::actions! {
    ///     enum Command {
    ///         Find = "find",
    ///     }
    /// }
    ///
    /// let keymap = Keymap::new().bind("mod-f", Command::Find).bind("f3", Command::Find);
    /// assert_eq!(keymap.keys(Command::Find).next(), Shortcut::parse("mod-f"));
    /// ```
    #[must_use]
    pub fn bind<A: Action>(mut self, key: &str, action: A) -> Keymap {
        let Some(shortcut) = Shortcut::parse(key) else {
            debug_assert!(false, "unknown key `{key}` bound to `{}`", action.name());
            return self;
        };
        let action = ActionKey::of(action);
        let other = self.insert(shortcut, action);
        debug_assert!(
            other.is_none(),
            "`{key}` is bound twice: {other:?}, {}",
            action.name
        );
        self
    }

    /// Returns the keys of `action` that exist on this platform, in binding order.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Keymap, Shortcut};
    ///
    /// fui::actions! {
    ///     enum Command {
    ///         Quit = "quit",
    ///     }
    /// }
    ///
    /// let keymap = Keymap::new().bind("mod-q", Command::Quit);
    /// let keys: Vec<Shortcut> = keymap.keys(Command::Quit).collect();
    /// assert_eq!(keys, [Shortcut::command('q')]);
    /// ```
    pub fn keys<A: Action>(&self, action: A) -> impl Iterator<Item = Shortcut> + '_ {
        let action = ActionKey::of(action);
        (self.bindings.iter())
            .filter(move |(shortcut, a)| *a == action && shortcut.available())
            .map(|&(shortcut, _)| shortcut)
    }

    /// Replaces the bindings of the actions of `A` named in `text` and keeps the rest. Returns the
    /// new keymap and the unusable lines.
    ///
    /// Each line is `name = key, key`; no keys unbinds the action. Blank lines and lines starting
    /// with `#` are ignored. A key taken from another action is reported and moved.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Keymap, KeymapProblem, Shortcut};
    ///
    /// fui::actions! {
    ///     enum Command {
    ///         Save = "save",
    ///         Find = "find",
    ///     }
    /// }
    ///
    /// let defaults = Keymap::new().bind("mod-s", Command::Save).bind("mod-f", Command::Find);
    /// let text = "# my keys\nfind = mod-k\nprint = mod-p\n";
    /// let (keymap, problems) = defaults.with_overrides::<Command>(text);
    /// assert_eq!(keymap.keys(Command::Find).next(), Shortcut::parse("mod-k"));
    /// assert_eq!(keymap.keys(Command::Save).next(), Shortcut::parse("mod-s"));
    /// assert!(matches!(problems[..], [KeymapProblem::UnknownAction { line: 3, .. }]));
    /// ```
    pub fn with_overrides<A: Action>(&self, text: &str) -> (Keymap, Vec<KeymapProblem>) {
        let mut keymap = self.clone();
        let mut problems = Vec::new();
        let mut replaced: Vec<A> = Vec::new();
        // UTF-8 files from Notepad and the like may start with a BOM.
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        for (index, line) in text.lines().enumerate() {
            let line_no = index + 1;
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((name, keys)) = line.split_once('=') else {
                problems.push(KeymapProblem::Syntax { line: line_no });
                continue;
            };
            let name = name.trim();
            let Some(&action) = A::all().iter().find(|a| a.name() == name) else {
                let name = name.to_owned();
                problems.push(KeymapProblem::UnknownAction {
                    line: line_no,
                    name,
                });
                continue;
            };
            // Report each unknown key. If all are unknown keep the bindings; no keys clears them.
            let pieces = split_keys(keys);
            let mut shortcuts = Vec::with_capacity(pieces.len());
            for &text in &pieces {
                match Shortcut::parse(text) {
                    Some(shortcut) => shortcuts.push((shortcut, text)),
                    None => problems.push(KeymapProblem::UnknownKey {
                        line: line_no,
                        key: text.to_owned(),
                    }),
                }
            }
            if shortcuts.is_empty() && !pieces.is_empty() {
                continue;
            }
            let key = ActionKey::of(action);
            if !replaced.contains(&action) {
                replaced.push(action);
                keymap.bindings.retain(|&(_, a)| a != key);
            }
            for (shortcut, text) in shortcuts {
                if let Some(other) = keymap.insert(shortcut, key) {
                    let key = text.to_owned();
                    problems.push(KeymapProblem::Taken {
                        line: line_no,
                        key,
                        other,
                    });
                }
            }
        }
        (keymap, problems)
    }

    /// Writes the bindings of `A` in the format [`with_overrides`](Keymap::with_overrides) reads.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Keymap;
    ///
    /// fui::actions! {
    ///     enum Command {
    ///         Save = "save",
    ///         Rescan = "rescan",
    ///         Print = "print",
    ///     }
    /// }
    ///
    /// let keymap = Keymap::new()
    ///     .bind("mod-s", Command::Save)
    ///     .bind("f5", Command::Rescan)
    ///     .bind("mod-r", Command::Rescan);
    /// let text = keymap.to_text::<Command>();
    /// assert_eq!(text, "save = mod-s\nrescan = f5, mod-r\nprint =\n");
    /// ```
    pub fn to_text<A: Action>(&self) -> String {
        let mut text = String::new();
        for &action in A::all() {
            let key = ActionKey::of(action);
            text.push_str(action.name());
            text.push_str(" =");
            let mut first = true;
            for &(shortcut, _) in self.bindings.iter().filter(|(_, a)| *a == key) {
                text.push_str(if first { " " } else { ", " });
                // Bound from text, so its key has a name.
                shortcut.write_text(&mut text);
                first = false;
            }
            text.push('\n');
        }
        text
    }

    pub(crate) fn action(&self, shortcut: Shortcut) -> Option<ActionKey> {
        (self.bindings.iter()).rfind(|(s, _)| *s == shortcut).map(|&(_, action)| action)
    }

    /// First key available on this platform.
    pub(crate) fn first_key(&self, action: ActionKey) -> Option<Shortcut> {
        (self.bindings.iter())
            .find(|(s, a)| *a == action && s.available())
            .map(|&(shortcut, _)| shortcut)
    }

    /// Returns the name of the action that had the key.
    fn insert(&mut self, shortcut: Shortcut, action: ActionKey) -> Option<&'static str> {
        let index = self.bindings.iter().position(|&(s, _)| s == shortcut);
        let Some(index) = index else {
            self.bindings.push((shortcut, action));
            return None;
        };
        let (_, old) = self.bindings.remove(index);
        self.bindings.push((shortcut, action));
        (old != action).then_some(old.name)
    }
}

/// Splits a comma-separated list of keys.
///
/// A comma after a modifier's hyphen is the key (`mod-,`). After `-` or `mod--` it separates.
fn split_keys(text: &str) -> Vec<&str> {
    let mut keys = Vec::new();
    let mut start = 0;
    for (index, c) in text.char_indices() {
        let piece = text[start..index].trim();
        let awaits_key = piece.ends_with('-') && piece != "-" && !piece.ends_with("--");
        if c == ',' && !piece.is_empty() && !awaits_key {
            keys.push(piece);
            start = index + 1;
        }
    }
    let rest = text[start..].trim();
    if !rest.is_empty() {
        keys.push(rest);
    }
    keys
}

/// A line [`Keymap::with_overrides`] could not use. Lines count from 1.
///
/// # Examples
///
/// ```
/// use fui::{Keymap, KeymapProblem};
///
/// fui::actions! {
///     enum Command {
///         Save = "save",
///     }
/// }
///
/// let (_, problems) = Keymap::new().with_overrides::<Command>("save = mod-s, hyper-x");
/// assert_eq!(problems, [KeymapProblem::UnknownKey { line: 1, key: "hyper-x".into() }]);
/// assert_eq!(problems[0].to_string(), "line 1: unknown key `hyper-x`");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum KeymapProblem {
    /// Not `name = keys`.
    Syntax {
        /// Line number.
        line: usize,
    },
    /// Unknown action name.
    UnknownAction {
        /// Line number.
        line: usize,
        /// Written name.
        name: String,
    },
    /// Unreadable key.
    UnknownKey {
        /// Line number.
        line: usize,
        /// Written key.
        key: String,
    },
    /// The key moved away from another action.
    Taken {
        /// Line number.
        line: usize,
        /// Written key.
        key: String,
        /// Previous action.
        other: &'static str,
    },
}

impl fmt::Display for KeymapProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeymapProblem::Syntax { line } => write!(f, "line {line}: expected `name = keys`"),
            KeymapProblem::UnknownAction { line, name } => {
                write!(f, "line {line}: unknown action `{name}`")
            }
            KeymapProblem::UnknownKey { line, key } => {
                write!(f, "line {line}: unknown key `{key}`")
            }
            KeymapProblem::Taken { line, key, other } => {
                write!(f, "line {line}: `{key}` was bound to `{other}`")
            }
        }
    }
}

impl std::error::Error for KeymapProblem {}
