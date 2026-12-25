//! Single-line and multiline text inputs with selection, clipboard, caret placement and IME.

use std::fmt::Display;

use std::ops::Range;

use fui_render::{Color, Font, Rect};

use super::scroll::{Scrollbar, thumb_id};

use super::{Element, IconName, IconSource, Kind, Response, Size, Ui, Widget};

use crate::context::{ImeTarget, across, scroll_px};

use crate::edit::{Cursor, Join};

use crate::element::Content;

use crate::id::Id;

use crate::input::CursorIcon;

use crate::input::Key;

use crate::style::{Sizing, Style};

use editor::{Editor, Layout};

mod api;
mod builder;
mod options;
mod widget;

use editor::Frame;

mod editor;

/// A text input, declared with [`Ui::text_input`].
///
/// # Examples
///
/// ```
/// # let mut notes = String::new();
/// # fui::doctest::show(move |ui| {
/// ui.text_input(&mut notes).placeholder("Notes").multiline(4).w(320);
/// # });
/// ```
#[derive(Debug)]
pub struct TextInput<'v> {
    value: &'v mut String,
    placeholder: Range<u32>,
    width: Sizing,
    height: Option<Sizing>,
    rows: Option<u32>,
    max_rows: Option<u32>,
    mono: bool,
    no_wrap: bool,
    autofocus: bool,
    /// The editable part of a combobox, which draws the frame: described as the combobox.
    bare: bool,
    /// No frame or padding, which the application draws around the input.
    unframed: bool,
    password: bool,
    revealable: bool,
    read_only: bool,
    max_length: Option<usize>,
    icon: Option<IconSource>,
    icon_end: Option<IconSource>,
    clearable: bool,
    size: Size,
    /// The narrowest the text may be, in logical pixels; see [`Element::min_text_width`].
    min_text: f32,
    /// In `Context::input_highlights`.
    highlights: Range<u32>,
}

/// A text input's caret and selection, read with [`Ui::text_selection`].
///
/// Positions count the bytes of the input's value, so they index the `String` the application
/// holds.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct TextSelection {
    /// Where the caret is.
    pub caret: usize,
    /// The other end of the selection; the caret when nothing is selected.
    pub anchor: usize,
    /// The caret's rectangle in window logical pixels, one line high, as of the last layout: to
    /// place a menu of completions under it.
    pub caret_rect: Rect,
}

impl TextSelection {
    /// The selected bytes, from the start; empty at the caret when nothing is selected.
    pub fn range(&self) -> Range<usize> {
        self.caret.min(self.anchor)..self.caret.max(self.anchor)
    }
}

/// An edit the application asked a text input for.
pub(crate) enum TextRequest {
    Replace(Range<usize>, String),
    Select(Range<usize>),
}

/// The focused input whose caret was last brought into view, and the composition it showed.
#[derive(Default)]
pub(crate) struct Followed {
    pub(crate) input: Option<Id>,
    preedit: String,
    /// Where the caret was in the text while composing.
    at: usize,
}

impl Followed {
    /// Records what `id` shows, and returns whether that calls for bringing its caret into view:
    /// the focus arrived other than by a press, or the composition changed.
    fn update(&mut self, id: Id, (preedit, at): (&str, usize), pressed: bool) -> bool {
        let arrived = self.input != Some(id) && !pressed;
        let composed = self.preedit != preedit || self.at != at;
        (self.input, self.at) = (Some(id), at);
        self.preedit.clear();
        self.preedit.push_str(preedit);
        arrived || composed
    }
}

/// Whether `key` moves the caret, which shows it even where the key leaves it in place.
fn moves_caret(key: Key) -> bool {
    matches!(
        key,
        Key::Left
            | Key::Right
            | Key::Up
            | Key::Down
            | Key::WordLeft
            | Key::WordRight
            | Key::Home
            | Key::End
    )
}
