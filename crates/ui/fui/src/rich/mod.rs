//! Paragraphs of styled runs: measuring across runs, the pieces each line draws, mapping between
//! bytes and positions, and drawing.
//!
//! A paragraph's runs lie end to end in `Context::strings` and share one size, so every line has
//! the same height and advance. Lines are broken as plain text is (see [`crate::wrap`]). Each line
//! is then cut into pieces, one per run it crosses and direction it runs in, in visual order:
//! every piece is shaped on its own in its run's font.
//!
//! 富文本段落的基础类型与测量：run 样式、片段 Piece、按 run 测量的 RunWidths，以及布局、定位和绘制子模块的装配。

use std::ops::Range;

use fui_render::{Color, Direction, Font, FontSystem, Frame, Rect, Stroke, tab_stop};

use crate::element::Content;
use crate::paint::{Ink, rule};
use crate::wrap::Measure;

mod laid;
mod layout;
mod paint;

pub(crate) use laid::Laid;
pub(crate) use layout::{Line, first_top};
pub(crate) use paint::{Paint, paint};

/// What a run is, which decides its look; links and tags take input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum RunKind {
    Text,
    /// Monospaced on a tinted background.
    Code,
    /// In the accent color.
    Link,
    /// On a pill kept on one line.
    Tag,
}

/// A run of one style.
#[derive(Debug, Clone)]
pub(crate) struct Run {
    /// Bytes in `Context::strings`.
    pub(crate) text: (u32, u32),
    pub(crate) kind: RunKind,
    /// Set by the application; `None` takes the paragraph's or the kind's.
    pub(crate) weight: Option<fui_render::FontWeight>,
    pub(crate) italic: Option<bool>,
    pub(crate) mono: bool,
    pub(crate) color: Option<Color>,
    pub(crate) background: Option<Color>,
    pub(crate) underline: bool,
    pub(crate) line_through: bool,
    /// Set by the application; `None` takes the paragraph's.
    pub(crate) tabular_nums: Option<bool>,
    /// Of a link or tag: the pointer over it (0–1), held on it, and its focus ring (0–1).
    pub(crate) hover: f32,
    pub(crate) pressed: bool,
    pub(crate) ring: f32,
    /// Resolved when the paragraph is placed: what is drawn.
    pub(crate) look: Look,
}

/// How a run is drawn, resolved from its settings, the paragraph and the theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    pub(crate) font: Font,
    pub(crate) color: Color,
    pub(crate) background: Option<Color>,
    /// Room on each side of the text, inside the background.
    pub(crate) pad: f32,
    pub(crate) radius: f32,
    /// Strength of the underline, 0–1.
    pub(crate) underline: f32,
    pub(crate) line_through: bool,
}

impl Run {
    pub(crate) fn new(text: (u32, u32), kind: RunKind) -> Run {
        Run {
            text,
            kind,
            weight: None,
            italic: None,
            mono: false,
            color: None,
            background: None,
            underline: false,
            line_through: false,
            tabular_nums: None,
            hover: 0.0,
            pressed: false,
            ring: 0.0,
            look: Look {
                font: Font::ui(0.0),
                color: Color::hex(0),
                background: None,
                pad: 0.0,
                radius: 0.0,
                underline: 0.0,
                line_through: false,
            },
        }
    }
}

/// Room between a link's text and its focus ring.
pub(crate) const RING_GAP: f32 = 2.0;

/// A run's part of a line: shaped and drawn on its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Piece {
    /// Bytes in `Context::strings`.
    pub(crate) text: (u32, u32),
    /// Index in `Context::runs`.
    pub(crate) run: u32,
    /// Line within the paragraph.
    pub(crate) row: u32,
    /// Left edge of the text from the paragraph's content left, and its width.
    pub(crate) x: f32,
    pub(crate) w: f32,
    pub(crate) rtl: bool,
    /// Room drawn left and right of the text: a run's padding where it starts or ends here.
    pub(crate) pads: (f32, f32),
    /// Whether it was shaped together with its neighbours, and so has to be drawn with them.
    pub(crate) grouped: bool,
}

impl Piece {
    fn dir(&self) -> Direction {
        if self.rtl {
            Direction::Rtl
        } else {
            Direction::Ltr
        }
    }

    /// The text with its padding, from the content left.
    pub(crate) fn span(&self) -> (f32, f32) {
        (self.x - self.pads.0, self.x + self.w + self.pads.1)
    }

    fn range(&self) -> Range<usize> {
        self.text.0 as usize..self.text.1 as usize
    }

    /// For the piece of a tab, as wide as to its stop whatever its font says: where byte `at`
    /// of it is from its left.
    fn tab_x(&self, at: usize) -> f32 {
        if (at == 0) != self.rtl { 0.0 } else { self.w }
    }
}

/// Measures ranges of a paragraph by its runs, for [`crate::wrap`].
pub(crate) struct RunWidths<'r> {
    pub(crate) fonts: &'r FontSystem,
    /// The paragraph's runs, in order and end to end.
    pub(crate) runs: &'r [Run],
    /// Where the measured text starts in `Context::strings`.
    pub(crate) base: u32,
    /// The paragraph's own font, which sets the tab stops.
    pub(crate) font: Font,
}

impl Measure for RunWidths<'_> {
    fn width(&mut self, text: &str, range: Range<usize>) -> f32 {
        let (a, b) = (self.base + range.start as u32, self.base + range.end as u32);
        let first = self.runs.partition_point(|r| r.text.1 <= a);
        let last = self.runs.partition_point(|r| r.text.0 < b);
        let digit = match text[range].contains('\t') {
            true => self.fonts.measure(self.font, "0"),
            false => 0.0,
        };
        // A run the range cuts, one with padding, or one starting with a tab is measured on its
        // own; neighbours of one font that a letter joins across are measured as one line, as
        // [`Line::lay_out`] places and draws them.
        let tab = |at: u32| text.as_bytes().get((at - self.base) as usize) == Some(&b'\t');
        let whole = |i: usize| {
            let run = &self.runs[i];
            run.look.pad == 0.0 && !tab(run.text.0) && run.text.0 >= a && run.text.1 <= b
        };
        let mut w = 0.0;
        let mut i = first;
        while i < last {
            let run = &self.runs[i];
            let mut end = i + 1;
            if whole(i) {
                while end < last {
                    let prev = &self.runs[end - 1];
                    let next = &self.runs[end];
                    let joins = whole(end)
                        && next.look.font == run.look.font
                        && next.text.0 == prev.text.1
                        && joined(text, prev.text.1 - self.base);
                    if !joins {
                        break;
                    }
                    end += 1;
                }
            }
            if end - i > 1 {
                let lo = (run.text.0 - self.base) as usize;
                let hi = (self.runs[end - 1].text.1 - self.base) as usize;
                w += self.fonts.measure(run.look.font, &text[lo..hi]);
                i = end;
                continue;
            }
            let (lo, hi) = (a.max(run.text.0), b.min(run.text.1));
            if lo < hi {
                if lo == run.text.0 {
                    w += run.look.pad;
                }
                let piece = (lo - self.base) as usize..(hi - self.base) as usize;
                for (j, between) in text[piece].split('\t').enumerate() {
                    if j > 0 {
                        w = tab_stop(w, digit);
                    }
                    w += self.fonts.measure(run.look.font, between);
                }
                if hi == run.text.1 {
                    w += run.look.pad;
                }
            }
            i += 1;
        }
        w
    }

    fn glued(&self, at: usize) -> bool {
        let at = self.base + at as u32;
        let i = self.runs.partition_point(|r| r.text.1 <= at);
        (self.runs.get(i)).is_some_and(|r| r.kind == RunKind::Tag && r.text.0 < at)
    }
}

/// Whether the characters meeting at byte `at` of `text` are shaped as one, so that a letter
/// takes the form its neighbours give it. Only letters join, and none of them is ASCII, so a
/// seam of ASCII on either side is laid out, measured and drawn run by run as any other.
fn joined(text: &str, at: u32) -> bool {
    let (Some(before), Some(after)) = (
        text[..at as usize].chars().next_back(),
        text[at as usize..].chars().next(),
    ) else {
        return false;
    };
    !before.is_ascii() && !after.is_ascii()
}

/// Whether `text` has a character that runs right to left, or starts text that does.
fn has_rtl(text: &str) -> bool {
    use unicode_bidi::BidiClass::{AL, AN, R, RLE, RLI, RLO};
    // Every such character is outside ASCII and Latin-1.
    text.bytes().any(|b| b >= 0xD6)
        && text
            .chars()
            .any(|c| matches!(unicode_bidi::bidi_class(c), R | AL | AN | RLE | RLO | RLI))
}

#[cfg(test)]
mod tests;
