//! 徽标（Badge）的声明、构建器、关闭按钮与绘制交互。

use super::*;

/// A badge made by [`Ui::badge`], set up through [`Element`].
///
/// # Examples
///
/// ```
/// # use fui::IconName;
/// # fui::doctest::show(move |ui| {
/// ui.badge("Conflict").danger().icon(IconName::Warning);
/// # });
/// ```
#[derive(Debug, Clone)]
pub struct Badge {
    text: Range<u32>,
    pub(super) tone: Tone,
    pub(super) icon: Option<IconSource>,
    closable: bool,
}

impl<'a> Ui<'a> {
    /// Short text in a pill, neutral by default.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().gap(8).children(|ui| {
    ///     ui.text("Inbox");
    ///     ui.badge("12").primary();
    /// });
    /// # });
    /// ```
    pub fn badge(&mut self, text: impl Display) -> Element<'_, 'a, Badge> {
        let text = self.push_text(text);
        let badge = Badge {
            text,
            tone: Tone::Neutral,
            icon: None,
            closable: false,
        };
        Element::new(self, badge)
    }
}

impl Element<'_, '_, Badge> {
    /// Adds a button that closes the badge, as on the tags of an item or the filters of a
    /// search. The application owns whether it shows: stop showing it once
    /// [`closed`](Self::closed) reports the button pressed.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut tags = vec!["urgent", "design"];
    /// # fui::doctest::show(move |ui| {
    /// ui.row().gap(6).children(|ui| {
    ///     tags.retain(|tag| !ui.badge(tag).closable().closed());
    /// });
    /// # });
    /// ```
    pub fn closable(self) -> Self {
        self.with(|badge| badge.closable = true)
    }

    /// Shows the badge and returns whether its [close button](Self::closable) was pressed.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let closed = ui.badge("In stock").success().closable().closed();
    /// # });
    /// ```
    pub fn closed(self) -> bool {
        self.response().closed()
    }
}

impl Widget for Badge {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.next_id(Kind::Badge);
        let mut response = ui.respond(id);
        let t = ui.ctx.theme;
        let (bg, fg) = self.tone.colors(&t);
        let style = Style::row().px(8).py(2).gap(4).bg(bg).rounded(9999);
        // The close button's circle is as far from the end as from the top and bottom.
        let style = if self.closable { style.pr(2) } else { style };
        let node = ui.open(style, Content::Box);
        ui.decoration(id, node);
        if let Some(icon) = self.icon {
            ui.icon_slot(&icon, t.font_size_sm + 1.0, fg);
        }
        ui.text_leaf_range(self.text.clone(), t.font_size_sm, fg, false);
        if self.closable {
            response.closed = ui.badge_close(id.with("close"), self.text.clone(), fg);
        }
        ui.ctx.tree.close();
        let access = ui.describe(id, node, accesskit::Role::Label);
        access.value = self.text;
        response
    }
}

impl Ui<'_> {
    /// The button `id` closing the badge showing `text` in the color `color`, a circle as tall as
    /// the text: a regular button would make the badge taller. Returns whether it was pressed.
    fn badge_close(&mut self, id: Id, text: Range<u32>, color: Color) -> bool {
        let response = self.respond(id);
        let (focused, ring) = self.take_focus(id, KeySet::ACTIVATE);
        let (t, disabled) = (self.ctx.theme, self.disabled);
        let hover = self.ctx.animate(id, 0, f32::from(response.hovered));
        let tint = if response.pressed { 0.2 } else { 0.12 * hover };
        let size = self.glyph_height(t.font_size_sm);
        let style = Style::row()
            .size(size, size)
            .center()
            .rounded(size / 2.0)
            .bg(color.alpha(tint))
            .dimmed(&t, disabled)
            .focus_ring(&t, ring);
        let button = self.open(style, Content::Box);
        self.interactive(id, button);
        self.icon_leaf(IconName::Close, t.font_size_sm - 2.0, color);
        self.ctx.tree.close();
        // Named alike on every badge, and told apart by the text of the one it closes.
        let label = self.push_text(self.ctx.locale().close);
        let access = self.describe(id, button, accesskit::Role::Button);
        (access.label, access.description, access.disabled) = (label, text, disabled);
        response.clicked || self.activated(focused)
    }
}
