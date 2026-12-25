//! 输入法文本视图（Ime）：提交文本、粘贴标记、预编辑文本及光标位置查询。

use super::*;

/// The text a canvas or custom area that takes text receives while it has focus; returned by
/// [`Ui::ime_on`] and [`Painter::ime`].
///
/// # Examples
///
/// ```
/// # use fui::Sizing;
/// # let mut note = String::new();
/// # fui::doctest::show(move |ui| {
/// let editor = ui.canvas(Sizing::FILL, 20).ime().paint(|_| {});
/// if let Some(ime) = ui.ime_on(&editor) {
///     note.push_str(ime.text());
/// }
/// # });
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Ime<'a> {
    pub(in crate::ui) input: &'a Input,
}

impl<'a> Ime<'a> {
    /// Text typed, pasted or committed by the input method this frame: insert it at the caret,
    /// replacing the selection. Enter and Backspace arrive as keys, not as text.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Sizing;
    /// # let mut note = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let editor = ui.canvas(Sizing::FILL, 20).ime().paint(|_| {});
    /// if let Some(ime) = ui.ime_on(&editor) {
    ///     note.push_str(ime.text());
    /// }
    /// # });
    /// ```
    pub fn text(&self) -> &'a str {
        self.input.widget_text()
    }

    /// The user pasted with the keyboard this frame, whether or not the clipboard held text,
    /// which arrives in [`text`](Self::text). Read an image it held with
    /// [`Ui::clipboard_image`](crate::Ui::clipboard_image).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Sizing;
    /// # fui::doctest::show(move |ui| {
    /// let editor = ui.canvas(Sizing::FILL, 20).ime().paint(|_| {});
    /// if ui.ime_on(&editor).is_some_and(|ime| ime.pasted())
    ///     && let Some(image) = ui.clipboard_image()
    /// {
    ///     // Insert the image at the caret.
    /// #   let _ = image;
    /// }
    /// # });
    /// ```
    pub fn pasted(&self) -> bool {
        self.input.widget_pasted()
    }

    /// Text the input method is composing, not committed yet: draw it at the caret, usually
    /// underlined, without adding it to the text. Empty when not composing.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Font, Sizing};
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(Sizing::FILL, 20).ime().paint(|p| {
    ///     if let Some(ime) = p.ime() {
    ///         let font = Font::ui(14.0);
    ///         let (color, width) = (p.theme().foreground, p.measure(font, ime.preedit()));
    ///         p.text(font, (0.0, 0.0), ime.preedit(), color);
    ///         p.line((0.0, 19.0), (width, 19.0), 1.0, color);
    ///     }
    /// });
    /// # });
    /// ```
    pub fn preedit(&self) -> &'a str {
        &self.input.preedit
    }

    /// The input method's cursor in [`preedit`](Self::preedit), a byte range: empty for a caret,
    /// otherwise the segment being converted. `None` places the caret at the end.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Font, Rect, Sizing};
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(Sizing::FILL, 20).ime().paint(|p| {
    ///     if let Some(ime) = p.ime() {
    ///         let font = Font::ui(14.0);
    ///         let before = match ime.preedit_cursor() {
    ///             Some(cursor) => &ime.preedit()[..cursor.start],
    ///             None => ime.preedit(),
    ///         };
    ///         let x = p.measure(font, before);
    ///         p.ime_caret(Rect::new(x, 0.0, 1.0, 20.0));
    ///     }
    /// });
    /// # });
    /// ```
    pub fn preedit_cursor(&self) -> Option<Range<usize>> {
        let preedit = &self.input.preedit;
        let (start, end) = self.input.preedit_cursor?;
        let valid =
            start <= end && preedit.is_char_boundary(start) && preedit.is_char_boundary(end);
        valid.then_some(start..end)
    }
}
