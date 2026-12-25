//! 侧边面板（Sheet）的构建器、布局与动画绘制。

use super::*;

/// How deep a sheet is along its edge of the window, unless set, at a text scale of 1.
const SHEET_SIZE: (f32, f32) = (384.0, 320.0);

/// Space between a sheet and the edges of the window.
const SHEET_GAP: f32 = 8.0;

/// What a sheet leaves of the window, so that the scrim can be clicked to close it.
const SHEET_MARGIN: f32 = 48.0;

impl<'a> Ui<'a> {
    /// A sheet: a modal panel beside an edge of the window, the right one by default, shown while
    /// the dialog `key` is open. It is for more than a dialog holds, such as settings or details.
    ///
    /// Open it with [`Ui::open_dialog`] and close it with [`Ui::close_dialog`]. Escape or a click
    /// on the scrim closes it too, which [`Ui::dialog_dismissed`] tells.
    ///
    /// The content is a column as tall as the sheet. [`Ui::spacer`] pushes what follows it to
    /// the bottom, where the buttons go; a long part scrolls inside [`Ui::scroll`] with `fill`.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut name = String::new();
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Edit profile").clicked() {
    ///     ui.open_dialog("profile");
    /// }
    /// ui.sheet("profile").title("Edit profile").children(|ui| {
    ///     ui.text_input(&mut name);
    ///     ui.spacer();
    ///     if ui.button("Save").primary().clicked() {
    ///         ui.close_dialog("profile");
    ///     }
    /// });
    /// # });
    /// ```
    pub fn sheet(&mut self, key: impl Hash) -> Sheet<'_, 'a> {
        Sheet {
            ui: self,
            id: dialog_id(key),
            title: None,
            description: None,
            side: Side::Right,
            size: None,
        }
    }

    /// The panel of a sheet `size` deep along `side` of the window, sliding in from that edge
    /// with `shown`.
    fn sheet_panel(&self, side: Side, size: f32, shown: f32) -> (Place, Style, Option<f32>) {
        let t = self.ctx.theme;
        let (width, height) = self.renderer.logical_size();
        let away = 1.0 - shown;
        let style = self.panel_style(t.spacing * 2.5).gap(t.spacing * 2.0);
        let style = style.shadow(40, 8, self.modal_shadow()).opacity(shown.min(1.0));
        // A card floating a little off the edges, which slides in from beyond its own.
        let gap = SHEET_GAP;
        let style = match side {
            Side::Left | Side::Right => {
                let size = size.min(width - SHEET_MARGIN).max(0.0);
                let x = gap - away * (size + gap);
                let x = if side == Side::Left { x } else { -x };
                style.w(size).h((height - 2.0 * gap).max(0.0)).offset(x, gap)
            }
            Side::Top | Side::Bottom => {
                let size = size.min(height - SHEET_MARGIN).max(0.0);
                let y = gap - away * (size + gap);
                let y = if side == Side::Top { y } else { -y };
                style.w((width - 2.0 * gap).max(0.0)).h(size).offset(gap, y)
            }
        };
        // A column of its own height, not a scrolling one: a spacer in it reaches the bottom.
        (Place::Edge(side), style.overflow_hidden(), None)
    }
}

/// A sheet being declared, created by [`Ui::sheet`].
///
/// # Examples
///
/// ```
/// # use fui::Side;
/// # fui::doctest::show(move |ui| {
/// ui.sheet("filters").title("Filters").side(Side::Left).children(|ui| {
///     ui.text("Nothing to filter yet.");
/// });
/// # });
/// ```
#[must_use = "a sheet is declared by `children`"]
pub struct Sheet<'u, 'a> {
    ui: &'u mut Ui<'a>,
    id: Id,
    title: Option<Range<u32>>,
    description: Option<Range<u32>>,
    side: Side,
    size: Option<f32>,
}

impl<'a> Sheet<'_, 'a> {
    /// The title, which also names the sheet for assistive technology.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.sheet("details").title("Details").children(|ui| {
    ///     ui.text("Created today.");
    /// });
    /// # });
    /// ```
    pub fn title(mut self, title: impl Display) -> Self {
        self.title = Some(self.ui.push_text(title));
        self
    }

    /// The text below the title.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.sheet("profile")
    ///     .title("Edit profile")
    ///     .description("Changes are saved when you press Save.")
    ///     .children(|ui| {
    ///         ui.button("Save").primary();
    ///     });
    /// # });
    /// ```
    pub fn description(mut self, text: impl Display) -> Self {
        self.description = Some(self.ui.push_text(text));
        self
    }

    /// The edge of the window the sheet is on and slides in from, the right one by default.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Side;
    /// # fui::doctest::show(move |ui| {
    /// ui.sheet("player").side(Side::Bottom).children(|ui| {
    ///     ui.text("Now playing");
    /// });
    /// # });
    /// ```
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// How far the sheet reaches into the window: its width on the left or right, by default
    /// 384, and its height at the top or bottom, by default 320. Part of the window always
    /// stays uncovered.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.sheet("log").size(520).children(|ui| {
    ///     ui.text("Nothing logged.");
    /// });
    /// # });
    /// ```
    pub fn size(mut self, size: impl crate::style::Length) -> Self {
        self.size = Some(size.px());
        self
    }

    /// Declares the content with `f` while open.
    ///
    /// Returns the result of `f`, or `None` when closed. Once closed, the sheet slides out:
    /// `f` still runs for those frames to draw it, but nothing in it takes input.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let done = ui.sheet("settings").title("Settings").children(|ui| {
    ///     ui.button("Done").primary().clicked()
    /// });
    /// if done == Some(true) {
    ///     ui.close_dialog("settings");
    /// }
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
        let ui = self.ui;
        let open = ui.dialog_open(self.id, true);
        let shown = ui.dialog_shown(self.id, open);
        if shown <= 0.0 {
            return None;
        }
        let size = self.size.unwrap_or(ui.ctx.theme.wider(match self.side {
            Side::Left | Side::Right => SHEET_SIZE.0,
            Side::Top | Side::Bottom => SHEET_SIZE.1,
        }));
        let panel = ui.sheet_panel(self.side, size, shown);
        let header = (self.title, self.description);
        let result = ui.modal(panel, header, (open, shown), f).0;
        open.then_some(result)
    }
}
