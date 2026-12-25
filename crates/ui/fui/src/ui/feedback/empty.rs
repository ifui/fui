//! 空状态占位（Empty）：声明、构建器、图标与动作布局、自动声明及 Drop 兜底绘制。

use super::*;

/// An empty state made by [`Ui::empty`], declared on drop or by [`children`](Empty::children).
///
/// # Examples
///
/// ```
/// # use fui::IconName;
/// # fui::doctest::show(move |ui| {
/// ui.empty("No results").icon(IconName::Search).description("Try another word.");
/// # });
/// ```
pub struct Empty<'u, 'a> {
    ui: &'u mut Ui<'a>,
    title: Range<u32>,
    description: Option<Range<u32>>,
    icon: Option<IconSource>,
    shown: bool,
}

impl<'a> Ui<'a> {
    /// A placeholder for missing content: icon, title, description and actions, centered in the
    /// rest of the container.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # fui::doctest::show(move |ui| {
    /// ui.empty("No files yet")
    ///     .icon(IconName::Folder)
    ///     .description("Drop files on the window, or open a folder.")
    ///     .children(|ui| {
    ///         ui.button("Open folder").primary();
    ///     });
    /// # });
    /// ```
    pub fn empty(&mut self, title: impl Display) -> Empty<'_, 'a> {
        let title = self.push_text(title);
        Empty {
            ui: self,
            title,
            description: None,
            icon: None,
            shown: false,
        }
    }
}

impl<'a> Empty<'_, 'a> {
    /// A large muted icon above the title.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # fui::doctest::show(move |ui| {
    /// ui.empty("Inbox zero").icon(IconName::Check);
    /// # });
    /// ```
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Small centered, wrapping text below the title.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.empty("No notes").description("Notes you write appear here.");
    /// # });
    /// ```
    pub fn description(mut self, text: impl Display) -> Self {
        self.description = Some(self.ui.push_text(text));
        self
    }

    /// Declares the empty state, with the actions declared by `f` below the description.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.empty("No projects").children(|ui| {
    ///     ui.button("New project").primary();
    /// });
    /// # });
    /// ```
    pub fn children<R>(mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        self.build(f, true)
    }

    /// Without `actions`, no action area or its gap.
    fn build<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R, actions: bool) -> R {
        self.shown = true;
        let t = self.ui.ctx.theme;
        let (title, description, icon) = (
            self.title.clone(),
            self.description.clone(),
            self.icon.clone(),
        );
        let outer = Style::column().fill().center().p(t.spacing * 3.0);
        self.ui.container(outer).children(|ui| {
            let inner = Style::column().max_w(t.wider(400.0)).items_center();
            ui.container(inner).children(|ui| {
                // The icon sits in a tile, as a picture of what is missing.
                if let Some(icon) = icon {
                    let tile = Style::row().w(40).h(40).center().rounded(t.radius_lg).bg(t.muted);
                    ui.container(tile).children(|ui| {
                        ui.icon_slot(&icon, 22.0, t.foreground);
                    });
                    ui.container(Style::default().h(t.spacing * 2.0));
                }
                let title = ui.text_from(title).text_px(t.font_size_heading).font_medium();
                title.text_align(Align::Center);
                if let Some(text) = description {
                    ui.container(Style::default().h(t.spacing * 0.75));
                    ui.text_from(text).text_sm().muted().text_align(Align::Center);
                }
                if actions {
                    ui.container(Style::default().h(t.spacing * 3.0));
                    ui.row().gap(t.spacing).children(f)
                } else {
                    f(ui)
                }
            })
        })
    }
}

impl Drop for Empty<'_, '_> {
    fn drop(&mut self) {
        if !self.shown && !std::thread::panicking() {
            self.build(|_| {}, false);
        }
    }
}
