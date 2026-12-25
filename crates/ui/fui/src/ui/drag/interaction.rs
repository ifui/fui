//! 拖拽的交互 API：拖拽源、拖出窗口、拖拽预览与放置目标。

use super::*;

impl<'a> Ui<'a> {
    /// Makes the widget of `response` a drag source carrying a `T`, and returns whether it is
    /// being dragged.
    ///
    /// A drag starts when the pointer moves a few pixels while pressed on the widget, which then
    /// is not clicked. On a touch screen it starts from a long press, so that a finger still
    /// scrolls from the widget; moving after the long press closes a menu it opened. `payload`
    /// is called once, as the drag starts. The widget must be one the pointer can press, such as
    /// a button or a container built with
    /// [`children_with_response`](crate::Container::children_with_response).
    ///
    /// The value can be dropped on a [`drop_target`](Self::drop_target) in the same window, or
    /// outside it ([`take_dropped_outside`](Self::take_dropped_outside)). Escape cancels the drag.
    /// Files, and on Windows and macOS text, dragged in from other applications arrive in
    /// [`dropped_files`](Self::dropped_files) and [`dropped_text`](Self::dropped_text).
    ///
    /// # Examples
    ///
    /// ```
    /// # #[derive(Clone, Copy)]
    /// # struct DragTab(usize);
    /// # fui::doctest::show(move |ui| {
    /// let tab = ui.button("main.rs").ghost().response();
    /// let dragging = ui.drag_source(&tab, || DragTab(0));
    /// let _ = dragging;
    /// # });
    /// ```
    pub fn drag_source<T: 'static>(
        &mut self,
        response: &Response,
        payload: impl FnOnce() -> T,
    ) -> bool {
        if self.disabled {
            return false;
        }
        let id = response.id;
        if let Some(drag) = &self.ctx.drag {
            return drag.source == id && !drag.dropped;
        }
        if !self.pressed_far(id) {
            return false;
        }
        let input = &self.ctx.input;
        let outside = is_outside(input.pointer, self.renderer.logical_size());
        let ctx = &mut *self.ctx;
        // The source is not clicked as the drag ends, and a menu opened by a long press closes.
        (ctx.pending_drag, ctx.active, ctx.touched) = (None, None, None);
        ctx.menus.clear();
        ctx.drag = Some(ActiveDrag {
            source: id,
            origin: response.rect(),
            payload: Box::new(payload()),
            dropped: false,
            outside,
            // The next frame checks whether it starts near an edge.
            scrolls: true,
        });
        ctx.settle = true;
        true
    }

    /// Whether a press on the widget `id` has moved far enough to be a drag: a few pixels of a
    /// mouse, or any move after the long press of a finger.
    fn pressed_far(&mut self, id: Id) -> bool {
        let ctx = &mut *self.ctx;
        let input = &ctx.input;
        let pressed =
            (input.pressed && ctx.active == Some(id)) || (input.touch && ctx.secondary == Some(id));
        if pressed && let Some(origin) = input.pointer {
            ctx.pending_drag = Some(PendingDrag { source: id, origin });
        }
        let slop = if input.touch { TOUCH_SLOP } else { MOUSE_SLOP };
        let far = |(x, y): (f32, f32), (ox, oy): (f32, f32)| (x - ox).hypot(y - oy) >= slop;
        ctx.pending_drag.is_some_and(|pending| {
            pending.source == id
                && input.down
                && input.pointer.is_some_and(|at| far(at, pending.origin))
        })
    }

    /// Makes the widget of `response` a source of text or files for other programs, and returns
    /// how a drag from it ended, on the frame after it did.
    ///
    /// A drag starts as it does for [`drag_source`](Self::drag_source), and the system takes it
    /// over until it is released: the user can drop it on another program, or on this window,
    /// where it arrives in [`dropped_text`](Self::dropped_text) or
    /// [`dropped_files`](Self::dropped_files). Programs get a copy, so the app keeps what it
    /// has. `payload` is called once, as the drag starts, and a drag of nothing does not start.
    /// On Windows and macOS only: elsewhere the drag ends as cancelled at once.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{DragEnd, DragOut};
    ///
    /// # fui::doctest::show(move |ui| {
    /// let link = ui.button("https://example.com").link().response();
    /// if ui.drag_out(&link, || DragOut::text("https://example.com")) == Some(DragEnd::Dropped) {
    ///     // Dropped on another program.
    /// }
    /// # });
    /// ```
    pub fn drag_out(
        &mut self,
        response: &Response,
        payload: impl FnOnce() -> DragOut,
    ) -> Option<DragEnd> {
        if self.disabled {
            return None;
        }
        let id = response.id;
        let ctx = &mut *self.ctx;
        if ctx.drag_out_source == Some(id)
            && let Some(end) = ctx.input.drag_ended.take()
        {
            ctx.drag_out_source = None;
            return Some(end);
        }
        if ctx.drag.is_some() || ctx.drag_out_source.is_some() || !self.pressed_far(id) {
            return None;
        }
        let ctx = &mut *self.ctx;
        // The source is not clicked as the drag ends, and a menu opened by a long press closes.
        (ctx.pending_drag, ctx.active, ctx.touched) = (None, None, None);
        ctx.menus.clear();
        let out = payload();
        if !out.is_empty() {
            (ctx.drag_out, ctx.drag_out_source) = (Some(out), Some(id));
            ctx.settle = true;
        }
        None
    }

    /// Whether a drag is in progress.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.is_dragging() {
    ///     ui.text("Dragging…").muted();
    /// }
    /// # });
    /// ```
    pub fn is_dragging(&self) -> bool {
        self.ctx.drag.as_ref().is_some_and(|d| !d.dropped)
    }

    /// The value being dragged, if it is a `T`.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct DragFile(&'static str);
    /// # fui::doctest::show(move |ui| {
    /// if let Some(file) = ui.drag_payload::<DragFile>() {
    ///     ui.text(file.0);
    /// }
    /// # });
    /// ```
    pub fn drag_payload<T: 'static>(&self) -> Option<&T> {
        self.ctx
            .drag
            .as_ref()
            .filter(|d| !d.dropped)
            .and_then(|d| d.payload.downcast_ref::<T>())
    }

    /// Whether the pointer of a drag in progress is outside the window, such as to hint that
    /// dropping there opens a window.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.drag_outside_window() {
    ///     // Show a detach-window hint.
    /// }
    /// # });
    /// ```
    pub fn drag_outside_window(&self) -> bool {
        self.ctx.drag.as_ref().is_some_and(|d| !d.dropped && d.outside)
    }

    /// Takes a `T` dropped outside the window this frame, such as a tab to open in a window of
    /// its own with [`Ui::open_window`].
    ///
    /// # Examples
    ///
    /// ```
    /// # struct DragTab(usize);
    /// # fui::doctest::show(move |ui| {
    /// if let Some(DragTab(_index)) = ui.take_dropped_outside::<DragTab>() {
    ///     // Open a detached window.
    /// }
    /// # });
    /// ```
    pub fn take_dropped_outside<T: 'static>(&mut self) -> Option<T> {
        let ready = self
            .ctx
            .drag
            .as_ref()
            .is_some_and(|d| d.dropped && d.outside && d.payload.is::<T>());
        if !ready {
            return None;
        }
        let drag = self.ctx.drag.take()?;
        self.ctx.settle = true;
        drag.payload.downcast::<T>().ok().map(|b| *b)
    }

    /// Shows `f` in a panel beside the pointer while a drag is in progress inside the window. The
    /// panel looks like a popover's and lets the pointer through to the drop targets under it.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct DragTab(&'static str);
    /// # fui::doctest::show(move |ui| {
    /// if let Some(tab) = ui.drag_payload::<DragTab>() {
    ///     let title = tab.0;
    ///     ui.drag_preview(|ui| {
    ///         ui.text(title);
    ///     });
    /// }
    /// # });
    /// ```
    pub fn drag_preview(&mut self, f: impl FnOnce(&mut Ui<'a>)) {
        let Some(drag) = &self.ctx.drag else {
            return;
        };
        if drag.dropped || drag.outside {
            return;
        }
        let Some((x, y)) = self.ctx.input.pointer else {
            return;
        };
        // A panel like a popover's, a little see-through to show what is under it.
        let style = self.panel_style(self.ctx.theme.spacing).opacity(0.9);
        let place = Place::At(x + PREVIEW_OFFSET.0, y + PREVIEW_OFFSET.1);
        self.float_layer(place, style, false, f);
    }

    /// Makes the widget of `response` take dragged values of type `T`. The part of it shown
    /// counts, not what a popup covers or a scroll area clips, and a container takes drops on
    /// its children.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct DragTab(usize);
    /// # fui::doctest::show(move |ui| {
    /// let zone = ui.canvas(200, 100).paint(|_| {});
    /// let mut target = ui.drop_target::<DragTab>(&zone);
    /// if target.hovered() {
    ///     // Draw a docking indicator.
    /// }
    /// if let Some(DragTab(_tab)) = target.drop() {
    ///     // Dock the tab here.
    /// }
    /// # });
    /// ```
    pub fn drop_target<T: 'static>(&mut self, response: &Response) -> DropTarget<'_, T> {
        let mut hovered = false;
        let mut relative = None;
        if !self.disabled
            && self.ctx.drag.as_ref().is_some_and(|d| !d.outside && d.payload.is::<T>())
            && let Some((x, y)) = self.ctx.input.pointer
            && let Some((visible, full)) = self.ctx.pointer_in_widget(response.id, x, y)
            && visible.contains(x, y)
        {
            hovered = true;
            let rx = if full.w > 0.0 {
                ((x - full.x) / full.w).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let ry = if full.h > 0.0 {
                ((y - full.y) / full.h).clamp(0.0, 1.0)
            } else {
                0.0
            };
            relative = Some((rx, ry));
        }
        DropTarget {
            ctx: self.ctx,
            hovered,
            relative,
            _marker: std::marker::PhantomData,
        }
    }
}
