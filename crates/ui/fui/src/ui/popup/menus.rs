//! 上下文菜单与下拉菜单的构建器及触发逻辑。

use super::*;

impl<'a> Ui<'a> {
    /// A menu below `trigger`, toggled by pressing it: the actions behind a "More" button.
    /// [`side`](DropdownMenu::side) and [`align`](DropdownMenu::align) place it elsewhere around
    /// the trigger.
    ///
    /// With the mouse button held down since the press, letting go on an item chooses it, and
    /// letting go away from the menu closes it; a click leaves it open. A touch and the keyboard
    /// toggle it as a click does. Up and down move between items; Enter chooses. A choice, Escape or outside press closes
    /// it, and a choice or Escape returns focus to the trigger. For other content, such as a
    /// form, use [`Ui::popover`].
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let more = ui.button("More").outline().response();
    /// ui.dropdown_menu(&more).children(|ui| {
    ///     if ui.menu_item("Duplicate").clicked() {
    ///         // Duplicate the file.
    ///     }
    ///     ui.menu_separator();
    ///     ui.menu_item("Delete").danger();
    /// });
    /// # });
    /// ```
    pub fn dropdown_menu(&mut self, trigger: &Response) -> DropdownMenu<'_, 'a> {
        DropdownMenu {
            ui: self,
            trigger: *trigger,
            side: Side::Bottom,
            align: Align::Start,
        }
    }

    /// A menu opened at the pointer by a secondary (right) button press on `target`. Given to a
    /// text input or selectable text, it replaces their edit menu; a press on one inside `target`
    /// opens that edit menu instead.
    ///
    /// Up and down move between items; Enter chooses. A choice, Escape or outside press closes it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let file = ui.button("report.txt").ghost().response();
    /// ui.context_menu(&file).children(|ui| {
    ///     if ui.menu_item("Open").clicked() {
    ///         // Open the file.
    ///     }
    ///     ui.menu_item("Delete").danger();
    /// });
    /// # });
    /// ```
    pub fn context_menu(&mut self, target: &Response) -> ContextMenu<'_, 'a> {
        ContextMenu {
            ui: self,
            target: *target,
        }
    }

    /// Whether a menu's trigger toggles its menu now. The press of the mouse's primary button
    /// does, so that the button can stay down while the pointer moves to a row and lets go on it
    /// (see [`menu_released_on`](Self::menu_released_on)); the click that follows is not a second
    /// toggle. A touch, an assistive technology and the keyboard (`activated`) toggle by click.
    pub(in crate::ui) fn menu_toggle(&mut self, trigger: &Response, activated: bool) -> bool {
        if trigger.press_started {
            self.ctx.menu_held = Some(trigger.id);
            return true;
        }
        if trigger.clicked {
            return self.ctx.menu_held != Some(trigger.id);
        }
        activated
    }

    /// Whether the primary button, pressed on a menu's trigger, is let go on `row` after the
    /// pointer moved: the row is chosen, as when it is pressed and released. A release where the
    /// button was pressed, as in a click, only leaves the menu open.
    pub(in crate::ui) fn menu_released_on(&self, row: &Response) -> bool {
        let ctx = &*self.ctx;
        ctx.menu_held.is_some() && ctx.input.released && row.hovered && ctx.moved_from_press()
    }
}

/// A context menu being declared, created by [`Ui::context_menu`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// let row = ui.button("photo.png").ghost().response();
/// ui.context_menu(&row).children(|ui| {
///     ui.menu_item("Open");
/// });
/// # });
/// ```
#[must_use = "a context menu is declared by `children`"]
pub struct ContextMenu<'u, 'a> {
    ui: &'u mut Ui<'a>,
    target: Response,
}

impl<'a> ContextMenu<'_, 'a> {
    /// Declares the items with `f` while open.
    ///
    /// Returns the result of `f`, or `None` when closed. Once closed, it fades out: `f` still
    /// runs for those frames to draw it, but nothing in it takes input.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let file = ui.button("report.txt").ghost().response();
    /// let chosen = ui.context_menu(&file).children(|ui| {
    ///     if ui.menu_item("Open").clicked() {
    ///         return Some("open");
    ///     }
    ///     ui.menu_item("Delete").danger().clicked().then_some("delete")
    /// });
    /// if let Some(Some(action)) = chosen {
    ///     // Perform the action.
    /// }
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
        let ui = self.ui;
        let target = self.target;
        ui.ctx.context_menu_targets.insert(target.id);
        let frame = ui.ctx.frames;
        // Text inside that the click was on opens its own edit menu instead.
        let ctx = &*ui.ctx;
        let text = ctx.text_menu.is_some_and(|m| ctx.secondary == Some(m.target));
        let opening = target.secondary_clicked && !(text && ctx.secondary != Some(target.id));
        if opening && let Some(at) = ui.ctx.input.pointer {
            ui.ctx.menus.insert(target.id, (at, frame));
        }
        let key = target.id.with("context menu");
        // Kept while it fades out, where it was.
        let mut open = false;
        if let Some(entry) = ui.ctx.menus.get_mut(&target.id) {
            entry.1 = frame;
            open = true;
            let at = entry.0;
            ui.local_mut(key, || at, |kept| *kept = at);
        }
        let panel = ui.peek_id(Kind::Overlay);
        let outside = Rect::new(0.0, 0.0, 0.0, 0.0);
        if open && !opening && (ui.ctx.input.secondary || ui.dismissed(panel, outside)) {
            ui.ctx.menus.remove(&target.id);
            open = false;
        }
        let shown = ui.float_shown(key, open);
        if shown <= 0.0 {
            return None;
        }
        if open {
            (ui.ctx).claim_keys(KeySet::of(&[Key::Up, Key::Down]));
        }
        let at = ui.local(key, || (0.0, 0.0));
        let place = Place::At(at.0, at.1).at_pointer();
        let style = |s: Style| s.min_w(MENU_MIN_WIDTH).opacity(shown);
        let (result, outcome) = ui.inert_unless(open, |ui| {
            ui.menu_panel(place, style, accesskit::Role::Menu, f)
        });
        if !open {
            return None;
        }
        if outcome.chosen {
            ui.ctx.menus.remove(&target.id);
            ui.ctx.focus = None;
        }
        Some(result)
    }
}

/// A dropdown menu being declared, created by [`Ui::dropdown_menu`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// let more = ui.button("More").response();
/// ui.dropdown_menu(&more).children(|ui| {
///     ui.menu_item("Rename");
/// });
/// # });
/// ```
#[must_use = "a dropdown menu is declared by `children`"]
pub struct DropdownMenu<'u, 'a> {
    ui: &'u mut Ui<'a>,
    trigger: Response,
    side: Side,
    align: Align,
}

impl<'a> DropdownMenu<'_, 'a> {
    /// The side of the trigger to appear on, below it by default. Without room there, it
    /// appears on the opposite side.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Side;
    /// # fui::doctest::show(move |ui| {
    /// let more = ui.button("More").response();
    /// ui.dropdown_menu(&more).side(Side::Top).children(|ui| {
    ///     ui.menu_item("Rename");
    /// });
    /// # });
    /// ```
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Where along that side: [`Align::Start`] lines it up with the start of the trigger, the
    /// default, [`Align::Center`] centers it on the trigger and [`Align::End`] lines up the ends.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Align;
    /// # fui::doctest::show(move |ui| {
    /// let more = ui.button("More").response();
    /// ui.dropdown_menu(&more).align(Align::End).children(|ui| {
    ///     ui.menu_item("Rename");
    /// });
    /// # });
    /// ```
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Declares the items with `f` while open.
    ///
    /// Returns the result of `f`, or `None` when closed. Once closed, it fades out: `f` still
    /// runs for those frames to draw it, but nothing in it takes input.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let more = ui.button("More").response();
    /// let renamed = ui.dropdown_menu(&more).children(|ui| ui.menu_item("Rename").clicked());
    /// if renamed == Some(true) {
    ///     // Rename the file.
    /// }
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
        let ui = self.ui;
        let (id, anchor) = (self.trigger.id, self.trigger.last_rect);
        let toggle = ui.menu_toggle(&self.trigger, false);
        let mut open = ui.popup_toggle(id, toggle).0;
        if open {
            (ui.ctx).claim_keys(KeySet::of(&[Key::Up, Key::Down]));
            open = toggle || !ui.popup_dismissed(id, anchor);
        }
        let shown = ui.float_shown(id.with("dropdown menu"), open);
        if shown <= 0.0 {
            return None;
        }
        let place = Place::Anchored {
            anchor,
            side: self.side,
            align: self.align,
        }
        .following(id);
        let style = |s: Style| s.min_w(MENU_MIN_WIDTH).opacity(shown);
        let (result, outcome) = ui.inert_unless(open, |ui| {
            ui.menu_panel(place, style, accesskit::Role::Menu, f)
        });
        if !open {
            return None;
        }
        if outcome.chosen {
            ui.ctx.popups.remove(&id);
            ui.ctx.focus = Some(id);
        }
        Some(result)
    }
}
