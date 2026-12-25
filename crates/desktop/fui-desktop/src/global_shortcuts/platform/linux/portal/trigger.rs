//! 把快捷键目标转换为桌面门户约定的按键描述字符串。

use fui::Key;

use crate::Error;
use crate::global_shortcuts::{Name, Target};

/// The key a shortcut would like, as the shortcuts specification writes it: modifiers, then the
/// key's name in the keyboard library, joined by `+`.
fn trigger(target: Target) -> Result<String, Error> {
    let mut parts = Vec::new();
    for (held, name) in [
        (target.mods.ctrl, "CTRL"),
        (target.mods.alt, "ALT"),
        (target.mods.shift, "SHIFT"),
    ] {
        if held {
            parts.push(name.to_owned());
        }
    }
    parts.push(match target.key {
        Name::Char(c) if c.is_ascii_alphanumeric() => c.to_string(),
        Name::Char(c) => match c {
            '`' => "grave",
            '-' => "minus",
            '=' => "equal",
            '[' => "bracketleft",
            ']' => "bracketright",
            '\\' => "backslash",
            ';' => "semicolon",
            '\'' => "apostrophe",
            ',' => "comma",
            '.' => "period",
            '/' => "slash",
            _ => return Err(Error::Unsupported),
        }
        .to_owned(),
        Name::Named(key) => match key {
            Key::Backspace => "BackSpace".to_owned(),
            Key::Tab => "Tab".to_owned(),
            Key::Enter => "Return".to_owned(),
            Key::Escape => "Escape".to_owned(),
            Key::Space => "space".to_owned(),
            Key::Home => "Home".to_owned(),
            Key::End => "End".to_owned(),
            Key::Left => "Left".to_owned(),
            Key::Up => "Up".to_owned(),
            Key::Right => "Right".to_owned(),
            Key::Down => "Down".to_owned(),
            Key::PageUp => "Page_Up".to_owned(),
            Key::PageDown => "Page_Down".to_owned(),
            Key::Insert => "Insert".to_owned(),
            Key::Delete => "Delete".to_owned(),
            Key::F1 => "F1".to_owned(),
            Key::F2 => "F2".to_owned(),
            Key::F3 => "F3".to_owned(),
            Key::F4 => "F4".to_owned(),
            Key::F5 => "F5".to_owned(),
            Key::F6 => "F6".to_owned(),
            Key::F7 => "F7".to_owned(),
            Key::F8 => "F8".to_owned(),
            Key::F9 => "F9".to_owned(),
            Key::F10 => "F10".to_owned(),
            Key::F11 => "F11".to_owned(),
            Key::F12 => "F12".to_owned(),
            _ => return Err(Error::Unsupported),
        },
    });
    Ok(parts.join("+"))
}
