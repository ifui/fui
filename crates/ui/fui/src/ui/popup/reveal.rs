//! Reveal 过渡容器的显隐状态与动画绘制。

use super::*;

impl<'a> Ui<'a> {
    /// Fades a temporary subtree in and out, keeping it inert while it fades out.
    ///
    /// The content declared with [`Reveal::children`] is built while `open` or while it fades
    /// out. Once closed, it stays drawn for the fade, but takes no pointer input, is skipped by
    /// Tab and assistive technology, and focus inside it is cleared. It is not built once fully
    /// hidden. Reopening while it fades out resumes from the progress it shows; with motion or
    /// the `Popup` motion effect off it closes at once.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut open = true;
    /// # let mut pinned = false;
    /// # fui::doctest::show(move |ui| {
    /// let tools = ui.button("Tools").response();
    /// if tools.clicked() {
    ///     open = !open;
    /// }
    /// ui.reveal("tools", open)
    ///     .restore_focus(&tools)
    ///     .children(|ui, shown| {
    ///         ui.row().opacity(shown).children(|ui| {
    ///             if ui.button("Pin").clicked() {
    ///                 pinned = !pinned;
    ///             }
    ///         });
    ///     });
    /// # });
    /// ```
    pub fn reveal(&mut self, key: impl Hash, open: bool) -> Reveal<'_, 'a> {
        let id = self.parent.with(("reveal", key));
        Reveal {
            ui: self,
            id,
            open,
            restore: None,
        }
    }
}

/// A temporary subtree that fades out while inert after it closes, created by [`Ui::reveal`].
///
/// # Examples
///
/// ```
/// # let mut open = true;
/// # fui::doctest::show(move |ui| {
/// let tools = ui.button("Tools").response();
/// if tools.clicked() {
///     open = !open;
/// }
/// ui.reveal("tools", open).children(|ui, shown| {
///     ui.row().opacity(shown).children(|ui| {
///         ui.button("Pin");
///     });
/// });
/// # });
/// ```
#[must_use = "a reveal is declared by `children`"]
pub struct Reveal<'u, 'a> {
    ui: &'u mut Ui<'a>,
    id: Id,
    open: bool,
    restore: Option<Response>,
}

impl<'a> Reveal<'_, 'a> {
    /// Gives focus back to `trigger` when the content closes with focus inside it. Focus
    /// elsewhere stays where it is.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut open = true;
    /// # fui::doctest::show(move |ui| {
    /// let tools = ui.button("Tools").response();
    /// if tools.clicked() {
    ///     open = !open;
    /// }
    /// ui.reveal("tools", open)
    ///     .restore_focus(&tools)
    ///     .children(|ui, shown| {
    ///         ui.row().opacity(shown).children(|ui| {
    ///             ui.button("Pin");
    ///         });
    ///     });
    /// # });
    /// ```
    pub fn restore_focus(mut self, trigger: &Response) -> Self {
        self.restore = Some(*trigger);
        self
    }

    /// Declares the content with `f` while it shows, giving how far it is shown (0–1) to draw
    /// it. Returns the result of `f` while open, or `None` while closing or hidden.
    ///
    /// While closing, `f` still runs so that the content can be drawn, but nothing in it takes
    /// pointer input, is reached by Tab, or is exposed to assistive technology.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut open = true;
    /// # fui::doctest::show(move |ui| {
    /// ui.reveal("tools", open).children(|ui, shown| {
    ///     ui.column().opacity(shown).children(|ui| {
    ///         ui.button("Pin");
    ///     });
    /// });
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>, f32) -> R) -> Option<R> {
        let Reveal {
            ui,
            id,
            open,
            restore,
        } = self;
        let shown = ui.ctx.fade_effect(id, 0, open, 1.0, MotionEffect::Popup);
        if shown <= 0.0 {
            return None;
        }
        let (result, focus_cleared) = ui.inert_unless_with(open, |ui| f(ui, shown));
        if open {
            return Some(result);
        }
        if focus_cleared && let Some(trigger) = restore {
            ui.focus(&trigger);
        }
        None
    }
}
