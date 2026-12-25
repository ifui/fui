//! 键帽（Kbd）：声明、构建器与绘制。

use super::*;

/// A key cap made by [`Ui::kbd`], set up through [`Element`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// ui.kbd("Esc").tooltip("Closes the dialog");
/// # });
/// ```
#[derive(Debug, Clone)]
pub struct Kbd {
    text: Range<u32>,
}

impl<'a> Ui<'a> {
    /// A key or shortcut drawn as a key cap.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Shortcut;
    /// # fui::doctest::show(move |ui| {
    /// ui.row().gap(6).text_sm().muted().children(|ui| {
    ///     ui.text("Search with");
    ///     ui.kbd(Shortcut::command('k'));
    /// });
    /// # });
    /// ```
    pub fn kbd(&mut self, key: impl Display) -> Element<'_, 'a, Kbd> {
        let text = self.push_text(key);
        Element::new(self, Kbd { text })
    }
}

impl Widget for Kbd {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.next_id(Kind::Badge);
        let response = ui.respond(id);
        let t = ui.ctx.theme;
        // A soft cap as tall as a line of small text, and at least as wide: one key is square.
        let cap = t.font_size_sm + 8.0;
        let style = Style::row().h(cap).min_w(cap).px(5).center().bg(t.muted).rounded(t.radius_sm);
        let node = ui.open(style, Content::Box);
        ui.decoration(id, node);
        ui.nested(id, |ui| {
            // The interface's face: its key symbols sit on the line with the letters.
            let text = ui.text_from(self.text.clone()).text_sm().font_medium();
            text.text_color(t.muted_foreground);
        });
        ui.ctx.tree.close();
        let access = ui.describe(id, node, accesskit::Role::Label);
        access.value = self.text;
        response
    }
}
