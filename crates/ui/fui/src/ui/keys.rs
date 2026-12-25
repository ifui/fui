//! 键盘、输入法、触摸手势与提示层。

use super::*;

impl<'a> Ui<'a> {
    /// Returns whether `key` was pressed while the widget of `response` had focus. For a
    /// [canvas](Self::canvas) that takes [`keys`](Canvas::keys), and for any widget with keys
    /// it does not handle itself.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Key, Rect};
    /// # let mut angle = 0_i32;
    /// # fui::doctest::show(move |ui| {
    /// let dial = ui.canvas(40, 40).keys(&[Key::Left, Key::Right]).rounded(20).paint(|p| {
    ///     let color = p.theme().muted;
    ///     p.rounded(Rect::new(0.0, 0.0, 40.0, 40.0), 20.0, color);
    /// });
    /// if ui.key_pressed_on(&dial, Key::Right) {
    ///     angle += 15;
    /// }
    /// # });
    /// ```
    pub fn key_pressed_on(&self, response: &Response, key: Key) -> bool {
        response.focused
            && self.ctx.has_focus(response.id)
            && self.ctx.input.widget_keys().contains(&key)
    }

    /// Whether the Back button of a mouse or a keyboard was pressed, for going back in a history.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.back_pressed() {
    ///     // Navigate back.
    /// }
    /// # });
    /// ```
    pub fn back_pressed(&self) -> bool {
        self.ctx.input.back
    }

    /// Whether the Forward button of a mouse or a keyboard was pressed, for going forward in a
    /// history.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.forward_pressed() {
    ///     // Navigate forward.
    /// }
    /// # });
    /// ```
    pub fn forward_pressed(&self) -> bool {
        self.ctx.input.forward
    }

    /// The text the canvas or custom area of `response` receives: typed, pasted and composed
    /// with an input method. `None` unless it takes text, with [`Canvas::ime`] or
    /// [`custom_area`](Self::custom_area), and has focus.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Sizing;
    /// # let mut note = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let editor = ui.canvas(Sizing::FILL, 20).ime().paint(|_| {});
    /// if let Some(ime) = ui.ime_on(&editor) {
    ///     note.push_str(ime.text());
    /// }
    /// # });
    /// ```
    pub fn ime_on(&self, response: &Response) -> Option<Ime<'_>> {
        let target = self.ctx.ime?;
        (response.focused && target.id == response.id).then_some(Ime {
            input: &self.ctx.input,
        })
    }

    /// Tells the input method where the caret of the canvas or custom area of `response` is, in
    /// its own coordinates: the candidate window opens next to `rect` without covering it.
    /// Without it, candidates open at the whole widget. Does nothing unless the widget
    /// [takes text](Self::ime_on) this frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Rect, Sizing};
    /// # fui::doctest::show(move |ui| {
    /// let editor = ui.custom_area(0, Sizing::FILL, 24).ime().response();
    /// if ui.ime_on(&editor).is_some() {
    ///     ui.set_ime_caret(&editor, Rect::new(40.0, 2.0, 1.0, 20.0));
    /// }
    /// # });
    /// ```
    pub fn set_ime_caret(&mut self, response: &Response, rect: Rect) {
        if let Some(target) = &mut self.ctx.ime
            && response.focused
            && target.id == response.id
        {
            target.caret = rect;
        }
    }

    /// The pinch zooming the widget of `response` this frame: two fingers moving apart or
    /// together over it on a touch screen or a macOS or Windows trackpad, or Command
    /// (Control outside Apple platforms) with the wheel, which then does not scroll. Linux
    /// reports no trackpad pinches to applications. Its center is from the widget's top left.
    ///
    /// Asking makes the widget take pinches from the next frame on, while it keeps asking; the
    /// topmost one under a pinch takes it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Sizing;
    /// # let (mut zoom, mut origin) = (1.0f32, (0.0f32, 0.0f32));
    /// # fui::doctest::show(move |ui| {
    /// let canvas = ui.canvas(Sizing::FILL, 240).paint(|_| {});
    /// if let Some(pinch) = ui.pinch_on(&canvas) {
    ///     let next = (zoom * pinch.factor).clamp(0.25, 8.0);
    ///     // Keep the content under the center where it is.
    ///     let (x, y) = pinch.center;
    ///     origin.0 = x - (x - origin.0) * next / zoom;
    ///     origin.1 = y - (y - origin.1) * next / zoom;
    ///     zoom = next;
    /// }
    /// # });
    /// ```
    pub fn pinch_on(&mut self, response: &Response) -> Option<crate::Pinch> {
        self.ctx.pinchers.push(response.id);
        let pinch = self.ctx.input.pinch.filter(|_| self.ctx.pinched == Some(response.id))?;
        let at = response.rect();
        let center = (pinch.center.0 - at.x, pinch.center.1 - at.y);
        Some(crate::Pinch { center, ..pinch })
    }

    /// This frame's input: the pointer, the keys pressed, whether Shift is held.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Key;
    /// # let mut step = 1;
    /// # fui::doctest::show(move |ui| {
    /// // Ten times the step with Shift.
    /// let by = if ui.input().shift { 10 * step } else { step };
    /// # let _ = by;
    /// # });
    /// ```
    pub fn input(&self) -> &crate::input::Input {
        &self.ctx.input
    }

    /// Shows the tooltip `text` once the pointer rests on the widget of `response`, as
    /// [`Element::tooltip`] does. Use it when the text depends on where the pointer is, such as
    /// the value under it in a chart. For another side, alignment or delay, use
    /// [`tooltip_with`](Ui::tooltip_with).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let bar = ui.canvas(200, 20).paint(|_| {});
    /// if let Some((x, _)) = ui.pointer().filter(|_| bar.hovered()) {
    ///     let percent = ((x - bar.rect().x) / bar.rect().w * 100.0).round();
    ///     ui.tooltip(&bar, format_args!("{percent}%"));
    /// }
    /// # });
    /// ```
    pub fn tooltip(&mut self, response: &Response, text: impl Display) {
        let text = self.push_text(text);
        self.tooltip_range(response, text, None);
    }

    /// Shows the tooltip `text` as [`tooltip`](Ui::tooltip) does, on the side of the widget, with
    /// the alignment and after the delay that the returned [`Tooltip`] is given.
    ///
    /// The tooltip shows when the returned value is dropped, so chain the settings in one
    /// statement: [`side`](Tooltip::side), [`align`](Tooltip::align) and
    /// [`delay`](Tooltip::delay).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Side;
    /// # fui::doctest::show(move |ui| {
    /// let save = ui.button("Save").response();
    /// ui.tooltip_with(&save, "Writes the file").side(Side::Top);
    /// # });
    /// ```
    pub fn tooltip_with(&mut self, response: &Response, text: impl Display) -> Tooltip<'_, 'a> {
        let text = self.push_text(text);
        Tooltip::new(self, *response, text)
    }

    /// Returns whether `key` was pressed and not handled by the focused widget or an open popup.
    ///
    /// Text editing keys, button Space/Enter and popup Escape are excluded in any call order.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Key;
    /// # let mut searching = true;
    /// # fui::doctest::show(move |ui| {
    /// if ui.key_pressed(Key::Escape) {
    ///     searching = false;
    /// }
    /// # });
    /// ```
    pub fn key_pressed(&self, key: Key) -> bool {
        self.ctx.input.keys.contains(&key) && !self.ctx.key_claimed(key)
    }

    /// Returns whether `key` was pressed, and takes it, even from the focused widget: widgets
    /// declared after this call in the pass, and [`Self::key_pressed`], no longer see it.
    /// Widgets declared before it already handled it.
    ///
    /// For a menu of completions that keeps Enter, Tab and the arrows while the text input under
    /// it keeps the focus and the typing, or an overlay that closes on Escape before what is
    /// under it does.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Key;
    /// # let (mut text, mut picked, completing) = (String::new(), 0usize, true);
    /// # fui::doctest::show(move |ui| {
    /// // Before the input: while completing, the arrows move the pick and Enter does not reach it.
    /// if completing {
    ///     if ui.take_key(Key::Down) {
    ///         picked += 1;
    ///     }
    ///     if ui.take_key(Key::Enter) {
    ///         // Accept the pick.
    ///     }
    /// }
    /// ui.textarea(&mut text);
    /// # });
    /// ```
    pub fn take_key(&mut self, key: Key) -> bool {
        let input = &mut self.ctx.input;
        let pressed = input.keys.contains(&key);
        input.keys.retain(|&k| k != key);
        input.shortcuts.retain(|s| s.key != KeyCode::Named(key));
        pressed
    }

    /// Returns whether `shortcut` was pressed and not handled by the focused widget or a popup.
    ///
    /// Excludes Command + A and plain characters in a text input and Enter on a button. Prefer
    /// [actions](crate::Action) for commands with buttons or menu items.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Shortcut;
    /// # fui::doctest::show(move |ui| {
    /// if ui.shortcut_pressed(Shortcut::command('s')) {
    ///     // Save.
    /// }
    /// # });
    /// ```
    pub fn shortcut_pressed(&self, shortcut: Shortcut) -> bool {
        self.ctx.input.shortcuts.contains(&shortcut) && !self.ctx.shortcut_claimed(shortcut)
    }
}
