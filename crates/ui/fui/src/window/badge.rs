//! 应用图标徽章：设置与清除徽章文本。

use super::*;

impl Ui<'_> {
    /// Shows `text`, such as a count of unread items, on the application's icon after the frame:
    /// in the Dock on macOS, and over each window's taskbar button on Windows, where it fits
    /// about two characters. The badge stays until changed or [`Self::clear_badge`]. Setting the
    /// same text again, as every frame may, costs nothing. Ignored on Linux, which has no common
    /// badge, on the web and on mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # let unread = 3;
    /// # fui::doctest::show(move |ui| {
    /// if unread > 0 {
    ///     ui.set_badge(unread);
    /// } else {
    ///     ui.clear_badge();
    /// }
    /// # });
    /// ```
    pub fn set_badge(&mut self, text: impl Display) {
        self.ctx.badge.set(text);
    }

    /// Removes the badge shown with [`Self::set_badge`].
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Mark all as read").clicked() {
    ///     ui.clear_badge();
    /// }
    /// # });
    /// ```
    pub fn clear_badge(&mut self) {
        self.ctx.badge.clear();
    }
}
