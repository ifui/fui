//! The painter of [`Ui::canvas`](crate::Ui::canvas).

mod shapes;

use std::fmt::{Display, Write as _};

use fui_render::{
    Color, ColorStop, Corners, FillRule, Font, GradientShape, Path, PathList, Rect, Renderer,
    StrokeStyle,
};

use super::{IconName, Ime, Response};
use crate::element::{Cmd, ReplayPath};
use crate::input::Input;
use crate::theme::Theme;

/// The painter of [`Ui::canvas`](crate::Ui::canvas).
///
/// Commands are drawn after layout, in logical pixels from the canvas's top left.
///
/// # Examples
///
/// ```
/// # use fui::{Font, Rect};
/// # fui::doctest::show(move |ui| {
/// ui.canvas(160, 80).paint(|p| {
///     let (w, h) = p.size();
///     let (accent, text) = (p.theme().accent, p.theme().foreground);
///     p.rounded(Rect::new(0.0, 0.0, w, h), 6.0, accent.alpha(0.15));
///     p.line((8.0, h - 8.0), (w - 8.0, 8.0), 2.0, accent);
///     p.circle((w / 2.0, h / 2.0), 10.0, 1.5, text);
///     p.text(Font::ui(12.0), (8.0, 8.0), "Trend", text);
/// });
/// # });
/// ```
pub struct Painter<'p> {
    pub(super) cmds: &'p mut Vec<Cmd>,
    pub(super) strings: &'p mut String,
    pub(super) paths: &'p mut PathList,
    pub(super) replay_path: &'p mut Option<ReplayPath>,
    pub(super) renderer: &'p Renderer,
    pub(super) theme: &'p Theme,
    pub(super) size: (f32, f32),
    pub(super) response: Response,
    pub(super) opaque: bool,
    /// The input, while the canvas takes text and has focus.
    pub(super) ime: Option<&'p Input>,
    pub(super) caret: Option<Rect>,
}

impl<'p> Painter<'p> {
    /// Returns the canvas size from last frame's layout, zero in the first frame.
    ///
    /// The canvas is redrawn when the size changes.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Rect, Sizing};
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(Sizing::FILL, 4).paint(|p| {
    ///     let (w, h) = p.size();
    ///     let accent = p.theme().accent;
    ///     p.rect(Rect::new(0.0, 0.0, w / 2.0, h), accent);
    /// });
    /// # });
    /// ```
    pub fn size(&self) -> (f32, f32) {
        self.size
    }

    /// Returns the canvas's response this frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(24, 24).paint(|p| {
    ///     let color = if p.response().hovered() {
    ///         p.theme().accent
    ///     } else {
    ///         p.theme().muted_foreground
    ///     };
    ///     p.circle((12.0, 12.0), 8.0, 2.0, color);
    /// });
    /// # });
    /// ```
    pub fn response(&self) -> Response {
        self.response
    }

    /// Returns the current theme.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Rect;
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(120, 8).paint(|p| {
    ///     let track = p.theme().muted;
    ///     p.rounded(Rect::new(0.0, 0.0, 120.0, 8.0), 4.0, track);
    /// });
    /// # });
    /// ```
    pub fn theme(&self) -> &Theme {
        self.theme
    }

    /// Draws the icon `name` in a square at `rect` with the side `rect.w`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Font, IconName, Rect};
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(120, 32).paint(|p| {
    ///     let (accent, accent_foreground) = (p.theme().accent, p.theme().accent_foreground);
    ///     p.rounded(Rect::new(0.0, 0.0, 120.0, 32.0), 16.0, accent);
    ///     p.icon(IconName::Check, Rect::new(8.0, 8.0, 16.0, 16.0), accent_foreground);
    ///     p.text(Font::ui(14.0), (30.0, 8.0), "Done", accent_foreground);
    /// });
    /// # });
    /// ```
    pub fn icon(&mut self, name: IconName, rect: Rect, color: Color) {
        let rect = Rect::new(rect.x, rect.y, rect.w, rect.w);
        self.cmds.push(Cmd::Icon { name, rect, color });
    }

    /// Draws one line of text in `font`, with its top left at `at`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Font;
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(120, 24).paint(|p| {
    ///     let (text, muted) = (p.theme().foreground, p.theme().muted_foreground);
    ///     p.text(Font::ui(12.0).bold(), (0.0, 4.0), "Range", text);
    ///     p.text(Font::mono(12.0), (48.0, 4.0), "0 – 100", muted);
    /// });
    /// # });
    /// ```
    pub fn text(&mut self, font: Font, at: (f32, f32), text: impl Display, color: Color) {
        let start = self.strings.len() as u32;
        let _ = write!(self.strings, "{text}");
        self.cmds.push(Cmd::Text {
            at,
            text: (start, self.strings.len() as u32),
            font,
            color,
        });
    }

    /// Returns the width of `text` in `font`, in logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Font, Sizing};
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(Sizing::FILL, 20).paint(|p| {
    ///     let font = Font::ui(14.0);
    ///     let width = p.measure(font, "Title");
    ///     let x = (p.size().0 - width) / 2.0;
    ///     let text = p.theme().foreground;
    ///     p.text(font, (x, 0.0), "Title", text);
    /// });
    /// # });
    /// ```
    pub fn measure(&self, font: Font, text: &str) -> f32 {
        self.renderer.font_system().measure(font, text)
    }

    /// The text the canvas receives, while it [takes text](super::Canvas::ime) and has focus. Use
    /// it to draw the input method's composition.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Font, Sizing};
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(Sizing::FILL, 20).ime().paint(|p| {
    ///     if let Some(ime) = p.ime() {
    ///         let color = p.theme().muted_foreground;
    ///         p.text(Font::ui(14.0), (0.0, 0.0), ime.preedit(), color);
    ///     }
    /// });
    /// # });
    /// ```
    pub fn ime(&self) -> Option<Ime<'p>> {
        self.ime.map(|input| Ime { input })
    }

    /// Tells the input method where the caret is, in canvas coordinates, for a canvas that
    /// [takes text](super::Canvas::ime): its candidate window opens next to `rect` without
    /// covering it. It draws nothing. Without it, candidates open at the canvas.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Font, Rect, Sizing};
    /// # let note = String::from("Hello");
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(Sizing::FILL, 20).ime().paint(|p| {
    ///     let x = p.measure(Font::ui(14.0), &note);
    ///     p.ime_caret(Rect::new(x, 0.0, 1.0, 20.0));
    /// });
    /// # });
    /// ```
    pub fn ime_caret(&mut self, rect: Rect) {
        self.caret = Some(rect);
    }

    /// Declares that the canvas is filled opaquely, so the background fill is skipped.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Rect;
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(100, 40).paint(|p| {
    ///     let (w, h) = p.size();
    ///     let surface = p.theme().surface;
    ///     p.rect(Rect::new(0.0, 0.0, w, h), surface);
    ///     p.opaque();
    /// });
    /// # });
    /// ```
    pub fn opaque(&mut self) {
        self.opaque = true;
    }
}
