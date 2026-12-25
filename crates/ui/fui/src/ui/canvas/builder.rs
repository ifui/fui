//! 画布（Canvas）的构建器：焦点、按键、输入法、无障碍语义、圆角、指针事件与指针跟踪配置。

use super::*;

impl Canvas<'_, '_> {
    /// Takes keyboard focus: it is a Tab stop, a press focuses it, and while focused from the
    /// keyboard it shows the theme's focus ring around its box. [`Response::focused`] tells
    /// whether it has focus. Disabled, it takes none.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Key, Rect};
    /// # let mut level = 3_u32;
    /// # fui::doctest::show(move |ui| {
    /// let meter = ui.canvas(100, 12).focusable().keys(&[Key::Left, Key::Right]).paint(|p| {
    ///     let accent = p.theme().accent;
    ///     p.rect(Rect::new(0.0, 0.0, level as f32 * 10.0, 12.0), accent);
    /// });
    /// if ui.key_pressed_on(&meter, Key::Right) {
    ///     level = (level + 1).min(10);
    /// }
    /// # });
    /// ```
    pub fn focusable(mut self) -> Self {
        self.focusable = true;
        self
    }

    /// Keys the canvas handles while it has focus, read with [`Ui::key_pressed_on`]; the rest
    /// of the window, through [`Ui::key_pressed`], no longer sees them then. Also makes it
    /// [focusable](Self::focusable).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Key;
    /// # let mut on = false;
    /// # fui::doctest::show(move |ui| {
    /// let lamp = ui.canvas(16, 16).keys(&[Key::Space, Key::Enter]).paint(|_| {});
    /// if lamp.clicked() || ui.key_pressed_on(&lamp, Key::Space) {
    ///     on = !on;
    /// }
    /// # });
    /// ```
    pub fn keys(mut self, keys: &[Key]) -> Self {
        self.focusable = true;
        self.keys = self.keys.union(KeySet::of(keys));
        self
    }

    /// Takes text while it has focus: typed, pasted and composed with an input method, read with
    /// [`Ui::ime_on`] or, while drawing, [`Painter::ime`]. The canvas draws the text and the
    /// composition itself, and tells the input method where the caret is with
    /// [`Painter::ime_caret`], so the candidate window opens there.
    ///
    /// Also takes the editing keys of a text input, such as Backspace, Enter and the arrows, read
    /// with [`Ui::key_pressed_on`], and makes it [focusable](Self::focusable).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Font, Key, Rect, Sizing};
    /// # let mut note = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let font = Font::ui(14.0);
    /// let editor = ui.canvas(Sizing::FILL, 20).ime().paint(|p| {
    ///     let color = p.theme().foreground;
    ///     let x = p.measure(font, &note);
    ///     p.text(font, (0.0, 0.0), &note, color);
    ///     if let Some(ime) = p.ime() {
    ///         p.text(font, (x, 0.0), ime.preedit(), color);
    ///         p.ime_caret(Rect::new(x, 0.0, 1.0, 20.0));
    ///     }
    /// });
    /// if let Some(ime) = ui.ime_on(&editor) {
    ///     note.push_str(ime.text());
    /// }
    /// if ui.key_pressed_on(&editor, Key::Backspace) {
    ///     note.pop();
    /// }
    /// # });
    /// ```
    pub fn ime(mut self) -> Self {
        self.ime = true;
        self.focusable = true;
        self.keys = self.keys.union(KeySet::EDITING);
        self
    }

    /// What assistive technology is told the canvas is: a slider, a meter, a button. Without
    /// one, a canvas given a name or a value is an image.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Key;
    /// # use fui::accesskit::Role;
    /// # let stars = 3;
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(100, 20)
    ///     .keys(&[Key::Left, Key::Right])
    ///     .aria_role(Role::Slider)
    ///     .aria_label("Rating")
    ///     .aria_range(stars as f64, 0.0, 5.0)
    ///     .paint(|_| {});
    /// # });
    /// ```
    pub fn aria_role(mut self, role: accesskit::Role) -> Self {
        self.role = Some(role);
        self
    }

    /// The name assistive technology reads.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(120, 40).aria_label("Sales this week").paint(|_| {});
    /// # });
    /// ```
    pub fn aria_label(mut self, text: impl Display) -> Self {
        self.label = Some(self.ui.push_text(text));
        self
    }

    /// Tells assistive technology more than the name does, without drawing anything.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(120, 40).aria_label("Sales").aria_description("Up since Monday").paint(|_| {});
    /// # });
    /// ```
    pub fn aria_description(mut self, text: impl Display) -> Self {
        self.aria_description = Some(self.ui.push_text(text));
        self
    }

    /// The value assistive technology reads, as text: "3 of 5 stars".
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::accesskit::Role;
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(100, 20).aria_role(Role::Slider).aria_value("3 of 5 stars").paint(|_| {});
    /// # });
    /// ```
    pub fn aria_value(mut self, text: impl Display) -> Self {
        self.value = Some(self.ui.push_text(text));
        self
    }

    /// A numeric value between `min` and `max`, for a slider, meter or progress. Assistive
    /// technology steps a slider with the arrow keys, so take those with [`keys`](Self::keys).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::accesskit::Role;
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(80, 8).aria_role(Role::Meter).aria_range(0.4, 0.0, 1.0).paint(|_| {});
    /// # });
    /// ```
    pub fn aria_range(mut self, value: f64, min: f64, max: f64) -> Self {
        self.range = Some((value, min, max));
        self
    }

    /// The corner radius of the box, which its focus ring follows.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.canvas(24, 24).focusable().rounded(12).paint(|_| {});
    /// # });
    /// ```
    pub fn rounded(mut self, radius: impl Length) -> Self {
        self.radius = radius.px().max(0.0);
        self
    }

    /// Lets the pointer pass through to what is under the canvas, such as the row it is drawn
    /// in: presses and hover go there, and the canvas reports neither. For glyphs, meters and
    /// art drawn inside or behind clickable content. Keyboard focus is unchanged.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Rect;
    /// # fui::doctest::show(move |ui| {
    /// ui.row().gap(8).children(|ui| {
    ///     ui.canvas(8, 8).pointer_events_none().paint(|p| {
    ///         p.rounded(Rect::new(0.0, 0.0, 8.0, 8.0), 4.0, p.theme().accent);
    ///     });
    ///     ui.text("Online");
    /// });
    /// # });
    /// ```
    pub fn pointer_events_none(mut self) -> Self {
        self.passive = true;
        self
    }

    /// Asks for a frame on every move of the pointer over the canvas, where normally a frame
    /// follows only a change of the hovered widget, a drag or a touch. For anything drawn from
    /// the pointer's position, such as a crosshair or a readout under the pointer, read with
    /// [`Ui::pointer`] and [`Ui::set_cursor`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::CursorIcon;
    /// # fui::doctest::show(move |ui| {
    /// let chart = ui.canvas(200, 100).track_pointer().paint(|_| {});
    /// if chart.hovered() {
    ///     let x = ui.pointer().map_or(0.0, |p| p.0);
    ///     ui.set_cursor(CursorIcon::Crosshair);
    ///     ui.text(format_args!("x = {x:.0}"));
    /// }
    /// # });
    /// ```
    pub fn track_pointer(mut self) -> Self {
        self.track_pointer = true;
        self
    }

    /// Only shows something, as an icon does: in a widget that takes presses, such as a card
    /// clicked as a whole, they go to that widget, while it is still hovered for a tooltip.
    pub(in crate::ui) fn decoration(mut self) -> Self {
        self.decoration = true;
        self
    }
}
