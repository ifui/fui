//! 按键枚举、按键名称表、按键位集合与触摸拖动阈值。

use super::Shortcut;

/// A named key or editing action.
///
/// # Examples
///
/// ```
/// # use fui::Key;
/// # let mut row = 0_usize;
/// # fui::doctest::show(move |ui| {
/// if ui.key_pressed(Key::Down) {
///     row += 1;
/// }
/// if ui.key_pressed(Key::Up) {
///     row = row.saturating_sub(1);
/// }
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Key {
    /// Backspace.
    Backspace,
    /// Forward delete.
    Delete,
    /// Insert.
    Insert,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// Previous word (Option / Ctrl + Left).
    WordLeft,
    /// Next word (Option / Ctrl + Right).
    WordRight,
    /// Select all (Command / Ctrl + A).
    SelectAll,
    /// Copy (Command / Ctrl + C).
    Copy,
    /// Cut (Command / Ctrl + X).
    Cut,
    /// Undo (Command / Ctrl + Z).
    Undo,
    /// Redo (Command / Ctrl + Shift + Z, or Control + Y outside Apple platforms).
    Redo,
    /// Home, or Command + Left on macOS.
    Home,
    /// End, or Command + Right on macOS.
    End,
    /// Enter.
    Enter,
    /// Tab: focuses the next widget, with Shift the previous one.
    Tab,
    /// Space: activates the focused button, checkbox or switch.
    Space,
    /// Escape.
    Escape,
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
    /// F1.
    F1,
    /// F2.
    F2,
    /// F3.
    F3,
    /// F4.
    F4,
    /// F5.
    F5,
    /// F6.
    F6,
    /// F7.
    F7,
    /// F8.
    F8,
    /// F9.
    F9,
    /// F10.
    F10,
    /// F11.
    F11,
    /// F12.
    F12,
}

pub(super) const KEY_NAMES: [(&str, Key); 29] = [
    ("backspace", Key::Backspace),
    ("delete", Key::Delete),
    ("insert", Key::Insert),
    ("left", Key::Left),
    ("right", Key::Right),
    ("up", Key::Up),
    ("down", Key::Down),
    ("home", Key::Home),
    ("end", Key::End),
    ("enter", Key::Enter),
    ("tab", Key::Tab),
    ("space", Key::Space),
    ("escape", Key::Escape),
    ("pageup", Key::PageUp),
    ("pagedown", Key::PageDown),
    ("f1", Key::F1),
    ("f2", Key::F2),
    ("f3", Key::F3),
    ("f4", Key::F4),
    ("f5", Key::F5),
    ("f6", Key::F6),
    ("f7", Key::F7),
    ("f8", Key::F8),
    ("f9", Key::F9),
    ("f10", Key::F10),
    ("f11", Key::F11),
    ("f12", Key::F12),
    ("esc", Key::Escape),
    ("return", Key::Enter),
];

/// A set of keys, with one more bit for text input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct KeySet(u64);

/// Text input: characters without command keys, and paste.
const TEXT: u64 = 1 << 63;

impl KeySet {
    pub(crate) const ACTIVATE: KeySet = KeySet::of(&[Key::Space, Key::Enter]);
    pub(crate) const EDITING: KeySet = KeySet(
        KeySet::of(&[
            Key::Backspace,
            Key::Delete,
            Key::Left,
            Key::Right,
            Key::Up,
            Key::Down,
            Key::WordLeft,
            Key::WordRight,
            Key::SelectAll,
            Key::Copy,
            Key::Cut,
            Key::Undo,
            Key::Redo,
            Key::Home,
            Key::End,
            Key::Enter,
            Key::Space,
        ])
        .0 | TEXT,
    );

    pub(crate) const fn of(keys: &[Key]) -> KeySet {
        let mut bits = 0;
        let mut index = 0;
        while index < keys.len() {
            bits |= 1 << keys[index] as u64;
            index += 1;
        }
        KeySet(bits)
    }

    pub(crate) const fn union(self, other: KeySet) -> KeySet {
        KeySet(self.0 | other.0)
    }

    pub(crate) fn contains(self, key: Key) -> bool {
        self.0 & (1 << key as u64) != 0
    }

    pub(crate) fn claims_text(self) -> bool {
        self.0 & TEXT != 0
    }

    /// The editing key is in the set, or the set has text and `shortcut` types text.
    pub(crate) fn covers(self, shortcut: Shortcut) -> bool {
        shortcut.editing().is_some_and(|key| self.contains(key))
            || (self.claims_text() && shortcut.types_text())
    }
}

impl Key {
    /// The key of a name in [`Shortcut::parse`], such as `left`, ignoring case.
    pub(crate) fn named(name: &str) -> Option<Key> {
        let mut names = KEY_NAMES.iter();
        names.find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|&(_, key)| key)
    }
}

/// How far a finger moves before its press becomes a drag, which scrolls, or after a long press
/// moves a dragged value, in logical pixels.
pub(crate) const TOUCH_SLOP: f32 = 8.0;
