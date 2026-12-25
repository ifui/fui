//! 请求用户注意：聚焦窗口、提醒与取消提醒。

use super::*;

impl Ui<'_> {
    /// Brings this window to the front and gives it the keyboard after the frame, restoring it if
    /// it is minimized: for example when the user picks a notification about it. Call it once,
    /// when that happens.
    ///
    /// Wayland lets a window take focus only from the user's own action, so there the window
    /// asks for attention instead, as with [`Attention::Informational`]. Ignored on the web and
    /// mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut picked_notification = true;
    /// # fui::doctest::show(move |ui| {
    /// if std::mem::take(&mut picked_notification) {
    ///     ui.focus_window();
    /// }
    /// # });
    /// ```
    pub fn focus_window(&mut self) {
        self.ctx.focus_window = true;
    }

    /// Asks for the user's attention without taking focus, for example while waiting for their
    /// approval. See [`Attention`] for what each system shows. The request ends when the window
    /// is focused or with [`Self::cancel_attention`].
    ///
    /// Asking again while a request is on does not restart it, so it can be asked every frame
    /// while waiting; once the window has been focused, asking again makes a new request. A
    /// focused window does not ask. Ignored on the web and mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Attention;
    /// # let waiting = true;
    /// # fui::doctest::show(move |ui| {
    /// if waiting {
    ///     ui.request_attention(Attention::Critical);
    /// }
    /// # });
    /// ```
    pub fn request_attention(&mut self, attention: Attention) {
        self.ctx.attention = Some(Some(attention));
    }

    /// Stops asking for attention, as requested with [`Self::request_attention`]. Wayland ends a
    /// request only when the window is focused.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Approve").clicked() {
    ///     ui.cancel_attention();
    /// }
    /// # });
    /// ```
    pub fn cancel_attention(&mut self) {
        self.ctx.attention = Some(None);
    }
}
