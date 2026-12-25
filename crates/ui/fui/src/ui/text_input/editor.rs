//! Editing a text input: where characters are, and what the pointer, touch and keys do to the
//! text and its caret.

use std::borrow::Cow;

use std::cell::RefCell;

use std::ops::Range;

use fui_render::{Color, Direction, Font, Rect, Renderer};

use unicode_bidi::BidiClass;

use unicode_segmentation::UnicodeSegmentation as _;

use crate::context::Context;

use crate::context::EditCommand;

use crate::context::touch::move_end;

use crate::edit::{self, Affinity, Cursor, History, Join};

use crate::element::Content;

use crate::id::Id;

use crate::input::Key;

use crate::ui::{Response, Ui};

use crate::wrap::Wrapped;

mod actions;
mod element;
mod events;
mod frame;
mod geometry;
mod keys;
mod layout;
mod pointer;

pub(super) use frame::Frame;
pub(super) use layout::Layout;

pub(super) const DOT: &str = "•";

/// The room the caret takes after its position.
pub(super) const CARET: f32 = 2.0;

/// Runs `f` on one dot per character of `value`. The dots are kept between calls, so a value
/// that stays allocates nothing, unless it is longer than any password.
// Clippy asks for the `const` that is there when it builds for Android.
#[allow(clippy::missing_const_for_thread_local)]
pub(super) fn masked<R>(value: &str, f: impl FnOnce(&str) -> R) -> R {
    const KEPT: usize = 4096;
    thread_local! {
        static DOTS: RefCell<String> = const { RefCell::new(String::new()) };
    }
    let len = value.chars().count() * DOT.len();
    if len > KEPT {
        return f(&DOT.repeat(len / DOT.len()));
    }
    DOTS.with_borrow_mut(|dots| {
        while dots.len() < len {
            dots.push_str(DOT);
        }
    });
    DOTS.with_borrow(|dots| f(&dots[..len]))
}

/// Whether `text[start..end]` is drawn in bidi order: in a right-to-left paragraph, or with
/// right-to-left letters. Elsewhere visual and logical order agree.
fn bidi(text: &str, (start, end): (usize, usize)) -> bool {
    let line = &text[start..end];
    crate::wrap::paragraph_dir(text, start).is_rtl()
        || (!line.is_ascii()
            && line.chars().any(|c| {
                matches!(
                    unicode_bidi::bidi_class(c),
                    BidiClass::R | BidiClass::AL | BidiClass::RLE | BidiClass::RLO | BidiClass::RLI
                )
            }))
}

/// Returns `text` as typed or pasted into the input: line breaks become spaces in a single line.
fn flatten(text: &str, multiline: bool) -> Cow<'_, str> {
    if multiline || !text.contains(['\n', '\r']) {
        text.into()
    } else {
        text.replace(['\n', '\r'], " ").into()
    }
}

/// The text of an input being edited this frame: its caret, its lines and its limits.
/// An input method's composition in the text laid out with it, in bytes of that text.
pub(super) struct Composition {
    pub(super) range: Range<usize>,
    /// The segment being converted, empty where there is none; the caret is at its end.
    pub(super) converting: Range<usize>,
}

pub(super) struct Editor<'v, 'r> {
    pub(super) id: Id,
    pub(super) value: &'v mut String,
    pub(super) cursor: Cursor,
    /// The column a run of Up and Down keys keeps, in logical pixels; `None` until one is pressed
    /// and after any other move or edit.
    pub(super) goal: Option<f32>,
    /// Byte ranges of the lines; one without wrapping.
    pub(super) lines: Vec<(usize, usize)>,
    /// What a multiline input's `lines` were wrapped from, kept between frames.
    pub(super) wrapped: Wrapped,
    pub(super) layout: Layout<'r>,
    /// The width lines wrap at, for a multiline input.
    pub(super) wrap: Option<f32>,
    pub(super) multiline: bool,
    /// Scrolls across: a single line, or lines that are not wrapped.
    pub(super) across: bool,
    pub(super) read_only: bool,
    pub(super) max_length: Option<usize>,
}
