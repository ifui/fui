//! 文本与图片剪贴板的读写。

use super::*;

impl<'a> Ui<'a> {
    /// Writes `text` to the clipboard after this frame (the X11 clipboard on Linux).
    ///
    /// # Examples
    ///
    /// ```
    /// # let path = "/var/log/app.log";
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Copy path").clicked() {
    ///     ui.copy_text(path);
    /// }
    /// # });
    /// ```
    pub fn copy_text(&mut self, text: impl Display) {
        (self.ctx.clipboard, self.ctx.clipboard_image) = (Some(text.to_string()), None);
    }

    /// Writes `image` to the clipboard after this frame, as PNG and in the form the system keeps
    /// images in, for pasting into other programs. Images are written on Windows, macOS, iOS and
    /// Linux (the X11 clipboard); Android and the web keep the clipboard as it is.
    ///
    /// # Examples
    ///
    /// ```
    /// # let chart: Vec<u8> = Vec::new();
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Copy chart").clicked()
    ///     && let Some(image) = fui::ClipboardImage::from_png(chart.clone())
    /// {
    ///     ui.copy_image(image);
    /// }
    /// # });
    /// ```
    pub fn copy_image(&mut self, image: ClipboardImage) {
        (self.ctx.clipboard, self.ctx.clipboard_image) = (None, Some(image));
        self.ctx.write_image = Some(crate::platform::set_clipboard_image);
    }

    /// Reads the clipboard's text (the X11 clipboard on Linux), `None` if it holds none. Text
    /// copied earlier in this frame is returned, though it is written only after the frame, and
    /// an image copied then leaves none.
    ///
    /// Read it when the user asks, such as from a Paste button, not every frame: the system can
    /// take a moment to answer, up to half a second on Linux, and iOS asks the user for permission
    /// when the text comes from another app. On the web, only text the application copied is
    /// returned. Newlines are `\n`.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut link = String::new();
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Paste link").clicked()
    ///     && let Some(text) = ui.clipboard_text()
    /// {
    ///     link = text.trim().to_owned();
    /// }
    /// # });
    /// ```
    pub fn clipboard_text(&self) -> Option<String> {
        match (&self.ctx.clipboard, &self.ctx.clipboard_image) {
            (Some(text), _) => Some(text.clone()),
            (None, Some(_)) => None,
            (None, None) => crate::platform::clipboard_text(),
        }
    }

    /// Reads the clipboard's image as PNG, such as a screenshot or an image copied in a browser;
    /// `None` if it holds none. An image [copied](Self::copy_image) earlier in this frame is
    /// returned, and text copied then leaves none.
    ///
    /// Read it when the user pastes, as [`Response::pasted`] reports for a text input, or asks,
    /// not every frame: the image may be converted to PNG first. Images are read on Windows,
    /// macOS, iOS and Linux (the X11 clipboard); Android and the web give `None`. iOS asks the
    /// user for permission when the image comes from another app.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut message = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let input = ui.textarea(&mut message).response();
    /// if input.pasted()
    ///     && let Some(image) = ui.clipboard_image()
    /// {
    ///     // Upload `image.png()`, then link it in the message.
    /// #   let _ = image;
    /// }
    /// # });
    /// ```
    pub fn clipboard_image(&self) -> Option<ClipboardImage> {
        match (&self.ctx.clipboard_image, &self.ctx.clipboard) {
            (Some(image), _) => Some(image.clone()),
            (None, Some(_)) => None,
            (None, None) => crate::platform::clipboard_image(),
        }
    }
}
