//! 指针位置、帧耗时、焦点轨迹与诊断信息。

use super::*;

impl<'a> Ui<'a> {
    /// Returns the pointer position in logical pixels.
    ///
    /// Moving the pointer asks for a frame when the hovered widget changes, while a button is
    /// held, and over a [`canvas`](Self::canvas) or [`custom_area`](Self::custom_area) that
    /// [tracks the pointer](Canvas::track_pointer); a move inside one widget otherwise leaves
    /// this position as it was.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if let Some((x, y)) = ui.pointer() {
    ///     ui.text(format_args!("Pointer at {x:.0}, {y:.0}"));
    /// }
    /// # });
    /// ```
    pub fn pointer(&self) -> Option<(f32, f32)> {
        self.ctx.input.pointer
    }

    /// Starts or stops timing frames, keeping the last 120 of them for
    /// [`frame_times`](Self::frame_times) and [`frame_trace`](Self::frame_trace). Off by default;
    /// turning it off forgets the frames kept. The clock is read only while frames are timed, so
    /// timing starts with the next frame: the one this is called in has already begun.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.profile_frames(true);
    /// # });
    /// ```
    pub fn profile_frames(&mut self, on: bool) {
        self.ctx.profile_frames(on);
    }

    /// The frames timed since [`profile_frames`](Self::profile_frames) turned it on, oldest
    /// first.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if let Some(time) = ui.frame_times().last() {
    ///     let ms = time.total.as_secs_f64() * 1000.0;
    ///     ui.text(format_args!("{ms:.1} ms"));
    /// }
    /// # });
    /// ```
    pub fn frame_times(&self) -> &[crate::FrameTiming] {
        self.ctx.frame_times()
    }

    /// The frames timed since [`profile_frames`](Self::profile_frames) turned it on, as JSON for a
    /// profiler: `{"frames":[{"input":0.012,"layout":0.345,"paint":0.210,"total":0.601}]}`, each
    /// phase in milliseconds, oldest first.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.profile_frames(true);
    /// assert!(ui.frame_trace().starts_with("{\"frames\":["));
    /// # });
    /// ```
    pub fn frame_trace(&self) -> String {
        self.ctx.frame_trace()
    }

    /// Outlines the focused widget with its id, role and bounds, and keeps the focus changes for
    /// [`focus_history`](Self::focus_history). Off by default. While it is on, the whole frame is
    /// redrawn each time it is drawn, so that the outline leaves nothing behind.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.inspect_focus(true);
    /// # });
    /// ```
    pub fn inspect_focus(&mut self, on: bool) {
        self.ctx.inspect_focus(on);
    }

    /// The focus changes since [`inspect_focus`](Self::inspect_focus) turned it on, oldest first,
    /// up to 32, each with the widget focused and what moved it there.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let changes = ui.focus_history().to_vec();
    /// for change in changes {
    ///     ui.text(format_args!("{:?} {:?}", change.id, change.via));
    /// }
    /// # });
    /// ```
    pub fn focus_history(&self) -> &[crate::FocusChange] {
        self.ctx.focus_history()
    }

    /// Makes the widget behind `response` handle touch drags instead of scrolling.
    ///
    /// Its press arrives as a finger touches down. Other widgets are pressed when the finger
    /// lifts as a tap, so that a finger scrolling from them never presses them.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Rect;
    /// # fui::doctest::show(move |ui| {
    /// let knob = ui.canvas(120, 24).paint(|p| {
    ///     let (w, h) = p.size();
    ///     let color = p.theme().muted;
    ///     p.rounded(Rect::new(0.0, 0.0, w, h), 4.0, color);
    /// });
    /// ui.grab(&knob);
    /// # });
    /// ```
    pub fn grab(&mut self, response: &Response) {
        self.ctx.grabbers.push(response.id);
    }

    /// Focuses the widget of `response` (this or the previous frame) and scrolls it into view.
    ///
    /// Takes effect this frame. Widgets that cannot take focus ignore it, including disabled
    /// buttons unless they explicitly [keep focus available](Element::focusable_when_disabled).
    /// An otherwise valid request outside an open modal waits until the widget is reachable.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Shortcut;
    /// # let mut query = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let search = ui.text_input(&mut query).placeholder("Search").response();
    /// if ui.shortcut_pressed(Shortcut::command('f')) {
    ///     ui.focus(&search);
    /// }
    /// # });
    /// ```
    pub fn focus(&mut self, response: &Response) {
        if !self.inert {
            self.ctx.request_widget_focus(response.id);
        }
    }

    /// Nominates the initial keyboard focus of the regular dialog being built.
    ///
    /// Call from [`Dialog::children`] or [`Dialog::children_with_viewport`] with a response from
    /// that dialog. The last nomination is considered once per opening, including when reopened.
    /// An unavailable, disabled, or out-of-dialog target is ignored, not retried later. Outside
    /// the first build of an opening this does nothing. Use [`Self::focus`] to move focus later.
    /// A higher modal takes precedence; an entry request does not wait behind it.
    /// A successful explicit [`Self::focus`] request takes precedence.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Review").clicked() {
    ///     ui.open_dialog("review");
    /// }
    /// ui.dialog("review").title("Review changes").children(|ui| {
    ///     let back = ui.button("Back").response();
    ///     ui.focus_on_open(&back);
    ///     ui.button("Continue");
    /// });
    /// # });
    /// ```
    pub fn focus_on_open(&mut self, response: &Response) {
        if !self.inert
            && let Some(target) = &mut self.entry_target
        {
            *target = Some(response.id);
        }
    }

    /// Takes the keyboard focus from the widget that has it, for an app that reads the keys and
    /// text itself with [`Self::input`], as for an editor drawn outside the widgets.
    ///
    /// A focus request still waiting for a modal dialog is dropped, and the input method closes.
    /// The widget keeps its text, caret and selection. An open menu, or a select's list, keeps
    /// the keyboard while one of its items has it.
    ///
    /// Widgets can still be focused: a press, `autofocus`, Tab, assistive technology or a closing
    /// dialog does so, so call it every frame while the app has the keyboard.
    ///
    /// No input method composes without a focused widget. An editor that needs composition draws
    /// on a [canvas](Self::canvas) that takes text, and is focused with [`Self::focus`].
    ///
    /// # Examples
    ///
    /// ```
    /// # let (mut query, editing, mut document) = (String::new(), true, String::new());
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut query).placeholder("Search");
    /// // While the app's own editor has the keyboard.
    /// if editing {
    ///     ui.clear_focus();
    ///     document.push_str(&ui.input().text);
    /// }
    /// # });
    /// ```
    pub fn clear_focus(&mut self) {
        if !self.inert {
            self.ctx.clear_focus();
        }
    }

    /// Scrolls the enclosing scroll areas just enough to show the widget of `response`, this or
    /// the previous frame's, without focusing it.
    ///
    /// Takes effect this frame. A row of a [list](Ui::list) far from the view is not declared;
    /// scroll to it with [`Ui::scroll_to_row`].
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut show_last = true;
    /// # fui::doctest::show(move |ui| {
    /// ui.scroll().w_fill().h(120).children(|ui| {
    ///     for n in 1..=20 {
    ///         let item = ui.button(format_args!("Item {n}")).response();
    ///         if n == 20 && std::mem::take(&mut show_last) {
    ///             ui.scroll_into_view(&item);
    ///         }
    ///     }
    /// });
    /// # });
    /// ```
    pub fn scroll_into_view(&mut self, response: &Response) {
        self.ctx.reveal = Some(response.id);
    }

    /// A modal's scrim keeps the keyboard in the dialog as well as the pointer.
    pub(crate) fn keyboard_in_scope(&self) -> bool {
        self.in_modal || !(self.ctx.modal.is_some() || self.ctx.modal_before)
    }
}
