//! 警告提示（Alert）的声明、构建器、关闭按钮与绘制交互。

use super::*;

/// An alert made by [`Ui::alert`], set up through [`Element`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// ui.alert("3 files could not be read.").warning();
/// # });
/// ```
#[derive(Debug, Clone)]
pub struct Alert {
    text: Range<u32>,
    title: Option<Range<u32>>,
    pub(super) tone: Tone,
    pub(super) icon: Option<IconSource>,
    closable: bool,
}

impl<'a> Ui<'a> {
    /// A full-width message in a tinted box. The icon follows the tone unless set.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.alert("Renamed 12 files.").success();
    /// ui.alert("Two names conflict.").danger().title("Cannot rename");
    /// # });
    /// ```
    pub fn alert(&mut self, text: impl Display) -> Element<'_, 'a, Alert> {
        let text = self.push_text(text);
        let alert = Alert {
            text,
            title: None,
            tone: Tone::Neutral,
            icon: None,
            closable: false,
        };
        Element::new(self, alert)
    }
}

impl Element<'_, '_, Alert> {
    /// A bold line above the text.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.alert("Check your connection and try again.").title("Upload failed").danger();
    /// # });
    /// ```
    pub fn title(mut self, title: impl Display) -> Self {
        let range = self.ui.push_text(title);
        self.spec().title = Some(range);
        self
    }

    /// Adds a button that closes the alert. The application owns whether it shows: stop showing
    /// it once [`closed`](Self::closed) reports the button pressed.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut finished = true;
    /// # fui::doctest::show(move |ui| {
    /// if finished && ui.alert("The upload finished.").success().closable().closed() {
    ///     finished = false;
    /// }
    /// # });
    /// ```
    pub fn closable(self) -> Self {
        self.with(|alert| alert.closable = true)
    }

    /// Shows the alert and returns whether its [close button](Self::closable) was pressed.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let closed = ui.alert("The disk is almost full.").warning().closable().closed();
    /// # });
    /// ```
    pub fn closed(self) -> bool {
        self.response().closed()
    }
}

impl Widget for Alert {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.next_id(Kind::Badge);
        let mut response = ui.respond(id);
        let t = ui.ctx.theme;
        let (bg, fg) = self.tone.colors(&t);
        let style = Style::row()
            .w_fill()
            .items_start()
            .px(12)
            .py(10)
            .gap(10)
            .bg(bg)
            .rounded(t.radius);
        let node = ui.open(style, Content::Box);
        ui.ctx.widgets.push((id, node));
        let icon = self.icon.unwrap_or(self.tone.icon().into());
        // Beside the first line of the text, in the middle of that line.
        let line = ui.glyph_height(t.font_size);
        ui.open(Style::row().h(line).items_center(), Content::Box);
        ui.icon_slot(&icon, t.font_size + 2.0, fg);
        ui.ctx.tree.close();
        // The column may be narrower than a word too long for the line, as in a path, and text
        // that fills it then breaks that word instead of pushing past the alert.
        let column = ui.ctx.tree.nodes.len();
        ui.nested(id, |ui| {
            ui.column().w_fill().gap(2).text_color(fg).children(|ui| {
                if let Some(title) = self.title.clone() {
                    ui.text_from(title).font_bold().w_fill();
                }
                ui.text_from(self.text.clone()).w_fill();
            });
        });
        ui.ctx.tree.nodes[column].yields = true;
        if self.closable {
            // On the first line, taking no more height than it, with its icon against the padding.
            let overhang = (t.control_height_sm - line) / 2.0;
            let slot = Style::row().my(-overhang).mr(-t.spacing / 2.0);
            ui.open(slot, Content::Box);
            let close = ui.ctx.locale().close;
            response.closed = ui.nested(id.with("close"), |ui| {
                let button = ui.button(close).icon(IconName::Close).icon_only();
                button.ghost().small().tooltip(close).clicked()
            });
            ui.ctx.tree.close();
        }
        ui.ctx.tree.close();
        let access = ui.describe(id, node, accesskit::Role::Alert);
        access.value = self.text;
        if let Some(title) = self.title {
            access.label = title;
        }
        response
    }
}
