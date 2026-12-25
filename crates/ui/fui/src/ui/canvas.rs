//! `Ui::canvas`, recorded draw commands, and `Ui::custom_area`, drawn by `App::paint`.

mod builder;
mod custom_area;
mod ime;
mod paint;

pub use custom_area::CustomArea;
pub use ime::Ime;

use std::fmt::Display;
use std::ops::Range;

use fui_render::Rect;

use super::{Element, Kind, Painter, Response, Ui, Widget};
use crate::context::ImeTarget;
use crate::element::Content;
use crate::input::{Input, Key, KeySet};
use crate::style::{Length, Sizing, Style};

impl<'a> Ui<'a> {
    /// A canvas `width` by `height`, drawn with [`Canvas::paint`]. A plain length is a fixed size,
    /// as in `ui.canvas(Sizing::FILL, 40)`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Rect, Sizing};
    /// # let fraction = 0.6;
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(Sizing::FILL, 8).paint(|p| {
    ///     let (w, h) = p.size();
    ///     let accent = p.theme().accent;
    ///     p.rounded(Rect::new(0.0, 0.0, w * fraction, h), 4.0, accent);
    /// });
    /// # });
    /// ```
    pub fn canvas(
        &mut self,
        width: impl Into<Sizing>,
        height: impl Into<Sizing>,
    ) -> Canvas<'_, 'a> {
        Canvas {
            ui: self,
            width: width.into(),
            height: height.into(),
            focusable: false,
            keys: KeySet::of(&[]),
            ime: false,
            radius: 0.0,
            passive: false,
            track_pointer: false,
            decoration: false,
            role: None,
            label: None,
            aria_description: None,
            value: None,
            range: None,
        }
    }

    /// An area that [`crate::App::paint`] draws directly with a [`fui_render::Frame`]. Use it
    /// when an area needs the full drawing API or has a lot of content. `tag` is passed back
    /// when painting to tell the areas apart.
    ///
    /// It is redrawn every frame by default. With a [revision](Element::revision) it is redrawn
    /// only when the revision or its position changes, or something else redraws part of it. Like
    /// a canvas, it can also take keyboard focus, keys and text: an editor that needs the full
    /// drawing API takes its text here.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{App, Color, Frame, Rect, Sizing, Ui};
    ///
    /// struct Chart {
    ///     version: u64,
    /// }
    ///
    /// impl App for Chart {
    ///     fn ui(&mut self, ui: &mut Ui<'_>) {
    ///         ui.custom_area(0, Sizing::FILL, 120).revision(self.version);
    ///     }
    ///
    ///     fn paint(&mut self, _tag: u32, frame: &mut Frame<'_>, rect: Rect) {
    ///         frame.rounded(rect, 6.0, Color::hex(0x2563eb));
    ///     }
    /// }
    /// # fui::doctest::run(Chart { version: 1 });
    /// ```
    pub fn custom_area(
        &mut self,
        tag: u32,
        width: impl Into<Sizing>,
        height: impl Into<Sizing>,
    ) -> Element<'_, 'a, CustomArea> {
        Element::new(self, CustomArea::new(tag, width.into(), height.into()))
    }
}

/// A canvas being declared; created by [`Ui::canvas`].
///
/// # Examples
///
/// ```
/// # use fui::Rect;
/// # fui::doctest::show(move |ui| {
/// ui.canvas(16, 16).paint(|p| {
///     let accent = p.theme().accent;
///     p.rounded(Rect::new(0.0, 0.0, 16.0, 16.0), 8.0, accent);
/// });
/// # });
/// ```
#[must_use = "a canvas is placed by `paint`"]
pub struct Canvas<'u, 'a> {
    ui: &'u mut Ui<'a>,
    width: Sizing,
    height: Sizing,
    focusable: bool,
    /// Taken from the rest of the window while it has focus.
    keys: KeySet,
    /// Takes text through the keyboard and the input method while it has focus.
    ime: bool,
    radius: f32,
    passive: bool,
    /// Asks for a frame on every move of the pointer in it; see [`Canvas::track_pointer`].
    track_pointer: bool,
    /// Only shows something; see [`Canvas::decoration`].
    decoration: bool,
    /// How it is described to assistive technology; not at all unless one of these is set.
    role: Option<accesskit::Role>,
    label: Option<Range<u32>>,
    aria_description: Option<Range<u32>>,
    value: Option<Range<u32>>,
    range: Option<(f64, f64, f64)>,
}
