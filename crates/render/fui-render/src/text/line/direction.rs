//! 段落方向，以及判断文本是否需要整形的检查。

use super::*;

/// The direction of a paragraph: the order in which its text runs.
///
/// A paragraph takes the direction of its first letter with a strong direction; text without
/// such a letter runs left to right. A wrapped paragraph passes its direction to each of its
/// lines, so that a line starting with a Latin word in an Arabic paragraph still runs right to
/// left.
///
/// # Examples
///
/// ```
/// # use fui_render::Direction;
/// assert_eq!(Direction::of("Hello"), Direction::Ltr);
/// assert_eq!(Direction::of("שלום world"), Direction::Rtl);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Left to right, as in English and Chinese.
    #[default]
    Ltr,
    /// Right to left, as in Arabic and Hebrew.
    Rtl,
}

impl Direction {
    /// The direction of the paragraph `text`: that of its first letter with a strong direction.
    pub fn of(text: &str) -> Direction {
        if !is_complex(text) {
            return Direction::Ltr;
        }
        match unicode_bidi::get_base_direction(text) {
            unicode_bidi::Direction::Rtl => Direction::Rtl,
            _ => Direction::Ltr,
        }
    }

    /// Whether the direction is right to left.
    pub fn is_rtl(self) -> bool {
        self == Direction::Rtl
    }
}

/// Returns whether `text` needs shaping.
pub(crate) fn is_complex(text: &str) -> bool {
    // Letters need kerning and ligatures. Non-ASCII UTF-8 lead bytes are at least 0xC2.
    text.bytes().any(|b| b.is_ascii_alphabetic())
        || (text.bytes().any(|b| b >= 0xC2) && text.chars().any(complex_char))
}

fn complex_char(c: char) -> bool {
    match c as u32 {
        0..0x80 => false,
        // Combining marks and variation selectors, which shaping joins to the character before:
        // accents, the tone and voicing marks among CJK, and those picking a form of a Han one.
        0x0300..0x0370 | 0x302A..0x3030 | 0x3099..0x309B | 0xE0100..0xE01F0 => true,
        // Accented Latin, Greek, Cyrillic and other alphabets.
        0x80..0x590 => c.is_alphabetic(),
        // CJK, kana, Hangul syllables, full-width forms and emoji.
        0x2E80..0xA000 | 0xAC00..0xD7B0 | 0xF900..0xFB00 | 0xFE30..0xFE50 | 0xFF00..0xFFF0 => false,
        0x1F000..0x1FB00 | 0x20000..0x40000 => false,
        // Thai and Lao: vowel and tone marks sit on their base letter.
        0x0E00..0x0F00 => true,
        0x2000..0x2070 => matches!(c as u32, 0x200E | 0x200F | 0x202A..0x202F | 0x2066..0x206A),
        _ => {
            matches!(
                unicode_bidi::bidi_class(c),
                BidiClass::R | BidiClass::AL | BidiClass::AN
            ) || unicode::is_complex(unicode::script(c))
        }
    }
}
