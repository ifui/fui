//! App 直接绘制区域（CustomArea）：声明、构建器、焦点与输入法交互以及绘制注册。

use super::*;

/// An area drawn by [`crate::App::paint`]; created by [`Ui::custom_area`].
///
/// # Examples
///
/// ```
/// # use fui::Sizing;
/// # fui::doctest::show(move |ui| {
/// ui.custom_area(0, Sizing::FILL, 80).opaque().focusable().aria_label("Map");
/// # });
/// ```
#[derive(Debug)]
pub struct CustomArea {
    tag: u32,
    width: Sizing,
    height: Sizing,
    opaque: bool,
    revision: Option<u64>,
    focusable: bool,
    /// Taken from the rest of the window while it has focus.
    keys: KeySet,
    /// Takes text through the keyboard and the input method while it has focus.
    ime: bool,
    radius: f32,
    passive: bool,
    /// Asks for a frame on every move of the pointer in it; see [`CustomArea::track_pointer`].
    track_pointer: bool,
}

impl CustomArea {
    pub(super) fn new(tag: u32, width: Sizing, height: Sizing) -> CustomArea {
        CustomArea {
            tag,
            width,
            height,
            opaque: false,
            revision: None,
            focusable: false,
            keys: KeySet::of(&[]),
            ime: false,
            radius: 0.0,
            passive: false,
            track_pointer: false,
        }
    }
}

impl Element<'_, '_, CustomArea> {
    /// Declares that painting fills the whole area opaquely, so the background fill is skipped.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.custom_area(0, 200, 100).opaque();
    /// # });
    /// ```
    pub fn opaque(mut self) -> Self {
        self.spec().opaque = true;
        self
    }

    /// The content revision: the area is redrawn only when it or the area's position changes, or
    /// something else redraws part of it. Without one, it is redrawn every frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # let version = 3_u64;
    /// # fui::doctest::show(move |ui| {
    /// ui.custom_area(0, 200, 100).revision(version);
    /// # });
    /// ```
    pub fn revision(mut self, revision: u64) -> Self {
        self.spec().revision = Some(revision);
        self
    }

    /// Takes keyboard focus: it is a Tab stop, a press focuses it, and while focused from the
    /// keyboard it shows the theme's focus ring around its box. [`Response::focused`] tells
    /// whether it has focus. Disabled, it takes none.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let map = ui.custom_area(0, 200, 120).focusable().response();
    /// if map.focused() {
    ///     // Pan with the arrow keys.
    /// }
    /// # });
    /// ```
    pub fn focusable(mut self) -> Self {
        self.spec().focusable = true;
        self
    }

    /// Keys the area handles while it has focus, read with [`Ui::key_pressed_on`]; the rest of
    /// the window, through [`Ui::key_pressed`], no longer sees them then. Also makes it
    /// [focusable](Self::focusable).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Key;
    /// # let mut x = 0_i32;
    /// # fui::doctest::show(move |ui| {
    /// let map = ui.custom_area(0, 200, 120).keys(&[Key::Left, Key::Right]).response();
    /// if ui.key_pressed_on(&map, Key::Right) {
    ///     x += 10;
    /// }
    /// # });
    /// ```
    pub fn keys(mut self, keys: &[Key]) -> Self {
        let area = self.spec();
        area.focusable = true;
        area.keys = area.keys.union(KeySet::of(keys));
        self
    }

    /// Takes text while it has focus: typed, pasted and composed with an input method, read with
    /// [`Ui::ime_on`]. The area draws the text and the composition itself, and tells the input
    /// method where the caret is with [`Ui::set_ime_caret`], so the candidate window opens there.
    ///
    /// Also takes the editing keys of a text input, such as Backspace, Enter and the arrows, read
    /// with [`Ui::key_pressed_on`], and makes it [focusable](Self::focusable). With a
    /// [revision](Self::revision), change it when the text or the composition changes.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Rect, Sizing};
    /// # let mut note = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let editor = ui.custom_area(0, Sizing::FILL, 24).ime().response();
    /// if let Some(ime) = ui.ime_on(&editor) {
    ///     note.push_str(ime.text());
    ///     ui.set_ime_caret(&editor, Rect::new(4.0, 2.0, 1.0, 20.0));
    /// }
    /// # });
    /// ```
    pub fn ime(mut self) -> Self {
        let area = self.spec();
        area.ime = true;
        area.focusable = true;
        area.keys = area.keys.union(KeySet::EDITING);
        self
    }

    /// The corner radius of the box, which its focus ring follows.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.custom_area(0, 120, 40).focusable().rounded(6);
    /// # });
    /// ```
    pub fn rounded(mut self, radius: impl Length) -> Self {
        self.spec().radius = radius.px().max(0.0);
        self
    }

    /// Lets the pointer pass through to what is under the area, such as the row or title bar
    /// it is drawn in: presses and hover go there, and the area reports neither. For art drawn
    /// behind or inside clickable content. Keyboard focus is unchanged.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.custom_area(0, fui::Sizing::FILL, 40).pointer_events_none();
    /// # });
    /// ```
    pub fn pointer_events_none(mut self) -> Self {
        self.spec().passive = true;
        self
    }

    /// Asks for a frame on every move of the pointer over the area, where normally a frame
    /// follows only a change of the hovered widget, a drag or a touch. For anything drawn from
    /// the pointer's position, such as a link that shows the hand cursor, a crosshair, or a
    /// readout under the pointer, read with [`Ui::pointer`] and [`Ui::set_cursor`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{CursorIcon, Sizing};
    /// # fui::doctest::show(move |ui| {
    /// let area = ui.custom_area(0, Sizing::FILL, 100).track_pointer().response();
    /// if area.hovered() {
    ///     let x = ui.pointer().map_or(0.0, |p| p.0 - area.rect().x);
    ///     let link = (100.0..200.0).contains(&x);
    ///     ui.set_cursor(if link { CursorIcon::Pointer } else { CursorIcon::Text });
    /// }
    /// # });
    /// ```
    pub fn track_pointer(mut self) -> Self {
        self.spec().track_pointer = true;
        self
    }
}

impl Widget for CustomArea {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.next_id(Kind::Custom);
        let mut response = ui.respond(id);
        if self.track_pointer && response.hovered {
            ui.ctx.pointer_tracked = true;
        }
        if self.focusable {
            (response.focused, response.ring) = ui.take_focus(id, self.keys);
        }
        let theme = ui.ctx.theme;
        let style = Style::default().w(self.width).h(self.height).rounded(self.radius);
        let style = style.focus_ring(&theme, response.ring);
        let content = Content::Custom {
            key: self.tag,
            revision: self.revision,
        };
        let node = ui.leaf(style, (0.0, 0.0), content);
        ui.widget(id, node, self.passive);
        if self.focusable {
            ui.focus_order(id, node);
        }
        if self.ime && response.focused {
            // Until `Ui::set_ime_caret`, candidates open at the area.
            let size = ui.ctx.local_rect_of(id).map_or((0.0, 0.0), |r| (r.w, r.h));
            let caret = Rect::new(0.0, 0.0, size.0, size.1);
            ui.ctx.ime = Some(ImeTarget { id, node, caret });
        }
        if self.opaque {
            ui.ctx.opaque.push(node);
        }
        response
    }
}
