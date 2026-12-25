//! `Element` 的通用选项：创建、作用域、禁用、Tab 焦点、最大化按钮与提示。

use super::*;

impl<'u, 'a, W: Widget> Element<'u, 'a, W> {
    pub(crate) fn new(ui: &'u mut Ui<'a>, widget: W) -> Element<'u, 'a, W> {
        Element {
            ui,
            widget: Some(widget),
            disabled: false,
            skip_tab: false,
            maximize: false,
            tooltip: None,
            tooltip_key: None,
            label: None,
            aria_description: None,
            role: None,
            value: None,
            range: None,
            scoped: false,
            align_self: None,
            justify_self: None,
            layout_priority: None,
            col_span: None,
            offset: None,
            margin: Edges::default(),
            absolute: false,
            inset: Inset::default(),
        }
    }

    pub(crate) fn scoped(ui: &'u mut Ui<'a>, widget: W) -> Element<'u, 'a, W> {
        let mut element = Element::new(ui, widget);
        element.scoped = true;
        element
    }

    pub(crate) fn spec(&mut self) -> &mut W {
        self.widget.as_mut().expect("an element is placed once")
    }

    /// Changes the widget being declared. This is how a widget defined outside FUI gets settings
    /// that chain like the built-in ones, through a trait on its element.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Element, Response, Ui, Widget};
    ///
    /// struct Stars {
    ///     count: u32,
    /// }
    ///
    /// impl Widget for Stars {
    ///     fn show(self, ui: &mut Ui<'_>) -> Response {
    ///         ui.text("★".repeat(self.count as usize)).response()
    ///     }
    /// }
    ///
    /// trait StarsExt {
    ///     fn count(self, count: u32) -> Self;
    /// }
    ///
    /// impl StarsExt for Element<'_, '_, Stars> {
    ///     fn count(self, count: u32) -> Self {
    ///         self.with(|stars| stars.count = count)
    ///     }
    /// }
    ///
    /// # fui::doctest::show(|ui| {
    /// ui.add(Stars { count: 3 }).count(5);
    /// # });
    /// ```
    pub fn with(mut self, f: impl FnOnce(&mut W)) -> Self {
        f(self.spec());
        self
    }

    /// Disables the widget when `disabled` is true.
    ///
    /// It is dimmed, ignores activation, and Tab skips it unless a button explicitly
    /// [stays focusable while disabled](Element::focusable_when_disabled).
    ///
    /// # Examples
    ///
    /// ```
    /// # let name = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.button("Submit").primary().disabled(name.is_empty());
    /// # });
    /// ```
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled |= disabled;
        self
    }

    /// Sets whether Tab stops at the widget (`true` by default). One it passes over still takes
    /// focus when pressed or [focused by the app](Ui::focus), and Tab goes on from it to its
    /// neighbors. For the window buttons of a title bar of the app's own, which keyboard users
    /// reach through the window's shortcuts instead.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # fui::doctest::show(move |ui| {
    /// let close = ui.button("Close").icon(IconName::Close).icon_only().tooltip("Close");
    /// if close.tab_stop(false).clicked() {
    ///     ui.request_close();
    /// }
    /// # });
    /// ```
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.skip_tab = !tab_stop;
        self
    }

    /// Marks the widget as the window's maximize button, in a title bar of the app's own: on
    /// Windows 11, the pointer resting on it opens Snap Layouts, as on the system's button. It
    /// still takes its clicks, so maximize or restore the window when it is clicked. Ignored
    /// elsewhere.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # fui::doctest::show(move |ui| {
    /// let maximized = ui.window_maximized();
    /// let maximize = ui.button("Maximize").icon(IconName::WindowMaximize).icon_only();
    /// if maximize.tooltip("Maximize").maximize_button().clicked() {
    ///     ui.set_window_maximized(!maximized);
    /// }
    /// # });
    /// ```
    pub fn maximize_button(mut self) -> Self {
        self.maximize = true;
        self
    }

    /// Shows `text` in a tooltip when the pointer rests on the widget, or while it has the
    /// keyboard focus. Escape closes it, before an open dialog, and so does activating the widget,
    /// until both the pointer and the focus have left it. For another side, alignment or delay,
    /// use [`Ui::tooltip_with`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # fui::doctest::show(move |ui| {
    /// ui.button("Undo").icon(IconName::Undo).tooltip("Revert the last rename");
    /// # });
    /// ```
    pub fn tooltip(mut self, text: impl Display) -> Self {
        self.tooltip = Some(self.ui.push_text(text));
        self.tooltip_key = None;
        self
    }
}
