//! Paragraphs of styled runs: bold, italic, inline code, links and tags in one paragraph.

use std::fmt::Display;

use std::ops::Range;

use accesskit::Role;

use fui_render::{Color, Font, FontKind, FontWeight};

use super::text::InheritedFont;

use super::{Element, Kind, Response, Tone, Ui, Widget};

use crate::element::Content;

use crate::id::Id;

use crate::input::{CursorIcon, KeySet};

use crate::rich::{Look, Run, RunKind, RunWidths};

use crate::style::{Align, Length, Sizing, Style};

use crate::theme::Theme;

use crate::wrap::{LineBox, Measure};

mod builder;
mod options;
mod run;
mod widget;

/// A paragraph of runs in different styles, made by [`Ui::rich_text`] and set up through
/// [`Element`].
///
/// The runs wrap together as one text, select together and copy as plain text. Links and tags
/// report the key they were given when clicked, also with the middle button.
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// let opened = ui
///     .rich_text(|t| {
///         t.text("Read the ");
///         t.link("release notes", "notes");
///         t.text(" before you run ");
///         t.code("cargo update");
///         t.text(".");
///     })
///     .selectable()
///     .clicked_key();
/// if let Some(page) = opened {
///     // Open `page`.
/// #   let _ = page;
/// }
/// # });
/// ```
#[derive(Debug)]
pub struct RichText<K> {
    id: Id,
    text: Range<u32>,
    runs: Range<u32>,
    links: Range<u32>,
    /// The key of the link or tag clicked this frame, until taken by `clicked_key`.
    clicked: Option<K>,
    any_clicked: bool,
    /// The key of the link or tag middle-clicked this frame, until taken.
    middle_clicked: Option<K>,
    any_middle_clicked: bool,
    hovered: bool,
    size: f32,
    color: Color,
    line_height: Option<f32>,
    tabular_nums: bool,
    /// What the containers around give runs that set no font of their own.
    font: InheritedFont,
    align: Align,
    wrap: bool,
    line_clamp: Option<u32>,
    width: Sizing,
    selectable: bool,
}

/// Declares the runs of a paragraph, passed to the closure of [`Ui::rich_text`].
///
/// Runs follow one another with nothing between them: put spaces in their text.
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// ui.rich_text(|t| {
///     t.text("Assigned to ");
///     t.tag("@ada", 7);
///     t.text(", due ");
///     t.bold("Friday");
/// });
/// # });
/// ```
pub struct RichTextUi<'u, 'a, K> {
    ui: &'u mut Ui<'a>,
    id: Id,
    /// The paragraph's first link in `Context::links`.
    links: usize,
    clicked: Option<K>,
    any_clicked: bool,
    middle_clicked: Option<K>,
    any_middle_clicked: bool,
    hovered: bool,
}

impl<K> std::fmt::Debug for RichTextUi<'_, '_, K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RichTextUi").finish_non_exhaustive()
    }
}

/// A run of a paragraph, returned by the methods of [`RichTextUi`]; its settings chain and
/// combine.
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// ui.rich_text::<()>(|t| {
///     t.bold("Note:").italic();
///     t.text(" moved from ");
///     t.text("Monday").line_through().muted();
///     t.text(" to Tuesday.");
/// });
/// # });
/// ```
pub struct TextRun<'r> {
    run: &'r mut Run,
    muted: Color,
}

impl std::fmt::Debug for TextRun<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextRun").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
