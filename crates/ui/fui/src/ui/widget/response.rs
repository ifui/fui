//! `Response` 的查询方法：焦点、悬停、按下、点击、变更等交互结果。

use super::*;

impl Response {
    /// The widget's id.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let a = ui.button("A").response();
    /// let b = ui.button("B").response();
    /// assert_ne!(a.id(), b.id());
    /// # });
    /// ```
    pub fn id(&self) -> Id {
        self.id
    }

    /// The widget's rectangle from last frame's layout, empty in the first frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Place;
    /// # fui::doctest::show(move |ui| {
    /// let help = ui.button("Help").response();
    /// ui.overlay(Place::Below(help.rect())).children(|ui| {
    ///     ui.text("Shown below the button");
    /// });
    /// # });
    /// ```
    pub fn rect(&self) -> Rect {
        self.last_rect
    }

    /// The widget, or a part of it, as the input of a combobox, has keyboard focus.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut name = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let input = ui.text_input(&mut name).response();
    /// if input.focused() {
    ///     ui.text("Press Enter to save").muted();
    /// }
    /// # });
    /// ```
    pub fn focused(&self) -> bool {
        self.focused
    }

    /// How strongly a [focusable canvas](crate::Canvas::focusable) shows its focus ring, from 0
    /// to 1: above 0 only while it has focus from the keyboard, fading in. Built-in widgets draw
    /// their own ring and report 0. For a ring inside the drawing, or with
    /// [`Style::focus_ring`](crate::Style::focus_ring) on a box around it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let dial = ui.canvas(40, 40).focusable().paint(|_| {});
    /// assert!((0.0..=1.0).contains(&dial.focus_ring()));
    /// # });
    /// ```
    pub fn focus_ring(&self) -> f32 {
        self.ring
    }

    /// The mouse pointer is over the widget. A touch does not hover; see
    /// [`pressed`](Response::pressed).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::CursorIcon;
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Open").hovered() {
    ///     ui.set_cursor(CursorIcon::Pointer);
    /// }
    /// # });
    /// ```
    pub fn hovered(&self) -> bool {
        self.hovered
    }

    /// The keyboard has left the widget this frame, by Tab, a press elsewhere or the app: the
    /// moment to check or keep what was typed. Moving between the parts of a built-in widget,
    /// into its own popup, as the calendar of a date picker, or into its edit menu does not
    /// count.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut name = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let field = ui.text_input(&mut name).response();
    /// if field.submitted() || field.lost_focus() {
    ///     // Rename the file.
    /// }
    /// # });
    /// ```
    pub fn lost_focus(&self) -> bool {
        self.lost_focus
    }

    /// A press on the widget has ended this frame, wherever the pointer was by then, or was
    /// cancelled: the end of a drag, as of a [slider](crate::Ui::slider), whose
    /// [`changed`](Self::changed) is true all the way.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut quality = 80.0;
    /// # fui::doctest::show(move |ui| {
    /// let slider = ui.slider(&mut quality, 0.0..=100.0).response();
    /// // Dragged, once let go; changed with the keyboard, at once.
    /// if slider.released() || (slider.changed() && !slider.pressed()) {
    ///     // Encode the image anew.
    /// }
    /// # });
    /// ```
    pub fn released(&self) -> bool {
        self.released
    }

    /// The primary button is held after a press on the widget, or a finger rests on it without
    /// scrolling or tapped it a moment ago.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let held = ui.button("Hold").response().pressed();
    /// ui.text(if held { "Held" } else { "Released" });
    /// # });
    /// ```
    pub fn pressed(&self) -> bool {
        self.pressed
    }

    /// A click completed this frame.
    ///
    /// Space or Enter on a focused button or menu item also counts.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut count = 0;
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Add").response().clicked() {
    ///     count += 1;
    /// }
    /// # });
    /// ```
    pub fn clicked(&self) -> bool {
        self.clicked
    }

    /// How many clicks in a row this frame's click completes: 1 for a single click, 2 for a double
    /// click, 3 for a triple click and so on, or 0 without a click.
    ///
    /// A run goes on while each press follows the last one soon and close by. Space or Enter on a
    /// focused button or menu item, and a click from assistive technology, count as 1.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let editor = ui.canvas(320, 120).paint(|_| {});
    /// match editor.clicks() {
    ///     1 => {}   // Place the caret.
    ///     2 => {}   // Select the word.
    ///     3.. => {} // Select the paragraph.
    ///     _ => {}
    /// }
    /// # });
    /// ```
    pub fn clicks(&self) -> u32 {
        self.clicks
    }

    /// Counts an activation as a single click, unless the pointer clicked: by keyboard, or by
    /// letting go on a menu row after the press that opened the menu.
    pub(crate) fn activate(&mut self) {
        self.clicked = true;
        self.clicks = self.clicks.max(1);
    }

    /// Takes in a click on a part of the widget, such as a table row.
    pub(crate) fn merge_clicks(&mut self, other: &Response) {
        self.clicked |= other.clicked;
        self.clicks = self.clicks.max(other.clicks);
    }

    /// This frame's click is a double click.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("report.txt").ghost().response().double_clicked() {
    ///     // Open the file.
    /// }
    /// # });
    /// ```
    pub fn double_clicked(&self) -> bool {
        self.clicks() == 2
    }

    /// The secondary (right) button was pressed on the widget this frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("photo.png").ghost().response().secondary_clicked() {
    ///     // Select the item before its context menu opens.
    /// }
    /// # });
    /// ```
    pub fn secondary_clicked(&self) -> bool {
        self.secondary_clicked
    }

    /// A middle-button click completed on the widget this frame, such as one that closes a tab.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("main.rs").ghost().response().middle_clicked() {
    ///     // Close the tab.
    /// }
    /// # });
    /// ```
    pub fn middle_clicked(&self) -> bool {
        self.middle_clicked
    }

    /// The widget's value changed this frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut query = String::new();
    /// # fui::doctest::show(move |ui| {
    /// if ui.text_input(&mut query).response().changed() {
    ///     // Search again.
    /// }
    /// # });
    /// ```
    pub fn changed(&self) -> bool {
        self.changed
    }

    /// Enter was pressed in a single-line text input.
    ///
    /// A tree item also reports it on a double click or Enter.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut message = String::new();
    /// # fui::doctest::show(move |ui| {
    /// if ui.text_input(&mut message).response().submitted() {
    ///     message.clear();
    /// }
    /// # });
    /// ```
    pub fn submitted(&self) -> bool {
        self.submitted
    }

    /// The user pasted into the text input this frame, with the keyboard or the touch menu,
    /// whether or not the clipboard held text. Read an image it held with
    /// [`Ui::clipboard_image`](crate::Ui::clipboard_image).
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut message = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let input = ui.textarea(&mut message).response();
    /// if input.pasted()
    ///     && let Some(image) = ui.clipboard_image()
    /// {
    ///     // Upload `image.png()`, then link it in the message.
    /// #   let _ = image;
    /// }
    /// # });
    /// ```
    pub fn pasted(&self) -> bool {
        self.pasted
    }

    /// Whether the [close button](Element::closable) of an alert or a badge was pressed, which is
    /// not a [click](Self::clicked) on it.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut open = true;
    /// # fui::doctest::show(move |ui| {
    /// let alert = ui.alert("3 files were skipped.").closable().response();
    /// if alert.clicked() {
    ///     // Show which ones.
    /// }
    /// open = !alert.closed();
    /// # });
    /// ```
    pub fn closed(&self) -> bool {
        self.closed
    }

    /// Marks the value as changed. For custom widgets.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut on = false;
    /// # fui::doctest::show(move |ui| {
    /// let mut response = ui.canvas(20, 20).paint(|_| {});
    /// if response.clicked() {
    ///     on = !on;
    ///     response.mark_changed();
    /// }
    /// # });
    /// ```
    pub fn mark_changed(&mut self) {
        self.changed = true;
    }
}
