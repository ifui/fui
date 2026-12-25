//! 指针离开与取消、悬停、点击计数、窗口拖动与最上层命中测试。

use super::*;

impl Context {
    /// Forgets the pointer as it leaves the window. A press, or the drag it began, holds it past
    /// the edge, where the system keeps sending its moves: its last point stays, so that drag
    /// selection and edge autoscroll go on until the release, and nothing out there is hovered.
    pub(crate) fn pointer_left(&mut self) {
        if self.input.down || self.input.middle_down || self.drag.is_some() || self.moves_window {
            self.pointer_outside = true;
        } else {
            self.input.pointer = None;
        }
    }

    /// Drops a press and what it began: a window that loses focus may never see the release.
    pub(crate) fn cancel_pointer(&mut self) {
        self.input.down = false;
        self.input.pressed = false;
        self.input.released = false;
        self.input.middle_down = false;
        self.input.middle_pressed = false;
        self.input.middle_released = false;
        self.active = None;
        self.middle_active = None;
        self.moves_window = false;
        self.drag_window = false;
        // A drag out to another program goes on: the focus went with it.
        if self.drag_out.is_none() {
            self.drag = None;
            self.pending_drag = None;
        }
    }

    /// Releasing on the pressed widget clicks it.
    pub(crate) fn release(&mut self) {
        self.clicked = self.active.filter(|&a| self.hot == Some(a));
        self.released = self.active.take().or(self.released);
    }

    /// The widget the mouse pointer hovers. A touch does not hover.
    pub(crate) fn hovered(&self) -> Option<Id> {
        self.hot.filter(|_| !self.input.touch)
    }

    /// The decoration the mouse pointer is on in the hovered widget.
    pub(crate) fn hovered_decoration(&self) -> Option<Id> {
        self.hot_decoration.filter(|_| !self.input.touch)
    }

    /// Extends the click count if within [`DOUBLE_CLICK_TIME`] and [`DOUBLE_CLICK_DISTANCE`].
    pub(crate) fn count_click(&mut self, now: Instant) {
        let at = self.input.pointer.unwrap_or_default();
        let near = self.last_press.is_some_and(|(t, p)| {
            now.saturating_duration_since(t) <= DOUBLE_CLICK_TIME
                && (at.0 - p.0).abs() <= DOUBLE_CLICK_DISTANCE
                && (at.1 - p.1).abs() <= DOUBLE_CLICK_DISTANCE
        });
        self.clicks = if near { self.clicks + 1 } else { 1 };
        self.last_press = Some((now, at));
    }

    /// Whether the pointer is further from where the primary button was pressed than a click
    /// moves.
    pub(crate) fn moved_from_press(&self) -> bool {
        let (Some((x, y)), Some((_, (px, py)))) = (self.input.pointer, self.last_press) else {
            return false;
        };
        (x - px).abs() > DOUBLE_CLICK_DISTANCE || (y - py).abs() > DOUBLE_CLICK_DISTANCE
    }

    /// Held and moved from the press position.
    pub(crate) fn dragged(&self) -> bool {
        let pressed_at = self.last_press.map(|(_, at)| at);
        self.input.down && self.input.pointer != pressed_at
    }

    /// Moves the window with the press that is held, once the pointer is further from where the
    /// press began than a click moves: until then the press is still a click, and from then it
    /// ends in none.
    pub(crate) fn move_window_with_press(&mut self) {
        self.moves_window = true;
        self.start_window_drag();
    }

    pub(crate) fn start_window_drag(&mut self) {
        // Asked of one press, it ends with that press.
        self.moves_window &= self.input.down && !self.input.cancel;
        if self.moves_window && self.moved_from_press() {
            (self.moves_window, self.drag_window, self.active) = (false, true, None);
        }
    }

    /// Higher layers win, then later declarations.
    pub(crate) fn topmost(&self, hits: &[(Id, Rect, u16)]) -> Option<(Id, u16)> {
        topmost_at(hits, self.input.pointer?)
    }

    /// Returns whether a widget in a [title bar](crate::Container::drag_window), such as its close
    /// button, is at `(x, y)` by the last layout. A host that resizes a window without decorations
    /// by its edges leaves the pointer to the interface there, so that the button is pressed in
    /// all of itself, its corner too.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct Bar;
    /// # impl fui::App for Bar {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.row().w_fill().drag_window().children(|ui| {
    /// #             ui.button("Close");
    /// #         });
    /// #     }
    /// # }
    /// # fn main() -> Result<(), fui::Error> {
    /// # let mut target = fui::Offscreen::new(200.0, 100.0, 1.0)?;
    /// # let mut ctx = fui::Context::new(fui::Theme::light());
    /// # let mut app = Bar;
    /// # ctx.frame(&mut target, &mut app);
    /// let (x, y) = (2.0, 2.0);
    /// if (x < 5.0 || y < 5.0) && !ctx.title_bar_widget_at(x, y) {
    ///     // Resize the window by its top left corner.
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn title_bar_widget_at(&self, x: f32, y: f32) -> bool {
        let widget = topmost_at(&self.hits, (x, y)).map(|(id, _)| id);
        let widget = widget.map(|id| self.pressed_through.get(&id).copied().unwrap_or(id));
        widget.is_some_and(|id| self.title_bar_widgets.contains(&id))
    }

    /// Returns where the widget marked as the window's
    /// [maximize button](crate::Element::maximize_button) is shown, by the last layout, in logical
    /// pixels. A host on Windows answers hit testing there as over the system's maximize button,
    /// for Snap Layouts.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct Bar;
    /// # impl fui::App for Bar {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.button("Maximize").maximize_button();
    /// #     }
    /// # }
    /// # fn main() -> Result<(), fui::Error> {
    /// # let mut target = fui::Offscreen::new(200.0, 100.0, 1.0)?;
    /// # let mut ctx = fui::Context::new(fui::Theme::light());
    /// # let mut app = Bar;
    /// ctx.frame(&mut target, &mut app);
    /// if let Some(button) = ctx.maximize_button() {
    ///     // Answer `HTMAXBUTTON` over `button`.
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn maximize_button(&self) -> Option<Rect> {
        let id = self.maximize_button?;
        self.rects.get(&id).map(|&(visible, _)| visible)
    }

    /// Returns whether the pointer is in `panel` or a popup opened from it, by the last layout.
    pub(crate) fn pointer_inside(&self, panel: Id) -> bool {
        let Some((_, mut layer)) = self.topmost(&self.hits) else {
            return false;
        };
        let Some(own) = (self.hits.iter()).find(|h| h.0 == panel).map(|h| h.2) else {
            return false;
        };
        loop {
            if layer == own {
                return true;
            }
            if layer < own {
                return false;
            }
            layer = self.layer_parents[usize::from(layer)];
        }
    }

    /// Returns `(visible, full)` rects of `id` if `(x, y)` lies inside it without being occluded
    /// by a higher overlay layer.
    pub(crate) fn pointer_in_widget(&self, id: Id, x: f32, y: f32) -> Option<(Rect, Rect)> {
        let (visible, full) = self.rects_of(id)?;
        if !visible.contains(x, y) {
            return None;
        }
        let own = self.hits.iter().find(|h| h.0 == id).map(|h| h.2)?;
        if let Some((_, top)) = self.topmost(&self.hits)
            && top > own
        {
            return None;
        }
        Some((visible, full))
    }
}
