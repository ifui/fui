//! Dragging a value from one widget and dropping it on another in the same window.

mod interaction;

use std::any::Any;

use super::{Response, Ui};
use crate::context::Context;
use crate::drag_out::{DragEnd, DragOut};
use crate::id::Id;
use crate::input::{Key, TOUCH_SLOP};
use crate::layout::Place;

/// How far the mouse moves while held before a press becomes a drag, in logical pixels.
const MOUSE_SLOP: f32 = 4.0;
/// Where the preview sits from the pointer, in logical pixels.
const PREVIEW_OFFSET: (f32, f32) = (12.0, 12.0);

/// A press on a drag source that becomes a drag once the pointer moves far enough.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PendingDrag {
    pub(crate) source: Id,
    pub(crate) origin: (f32, f32),
}

/// A drag in progress, carrying the value of its source.
pub(crate) struct ActiveDrag {
    pub(crate) source: Id,
    /// The source's rect when the drag started: the scroll area it is in still scrolls once the
    /// pointer has left it, as when an item is carried past the end of its list.
    pub(crate) origin: fui_render::Rect,
    pub(crate) payload: Box<dyn Any>,
    /// Released this frame; targets have this frame to take the payload.
    pub(crate) dropped: bool,
    /// The pointer is outside the window.
    pub(crate) outside: bool,
    /// Near the edge of a scroll area, which it scrolls every frame.
    pub(crate) scrolls: bool,
}

/// A widget that takes dragged values of type `T`, returned by [`Ui::drop_target`].
///
/// # Examples
///
/// ```
/// # #[derive(Clone, Copy)]
/// # struct Tab(usize);
/// # fui::doctest::show(move |ui| {
/// let slot = ui.button("Drop here").outline().response();
/// let mut target = ui.drop_target::<Tab>(&slot);
/// if target.hovered() {
///     // Highlight the drop zone.
/// }
/// if let Some(Tab(_index)) = target.drop() {
///     // Move the tab here.
/// }
/// # });
/// ```
pub struct DropTarget<'u, T: 'static> {
    ctx: &'u mut Context,
    hovered: bool,
    relative: Option<(f32, f32)>,
    _marker: std::marker::PhantomData<T>,
}

impl<T: 'static> DropTarget<'_, T> {
    /// Whether a drag carrying a `T` is over the target, such as to highlight it.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct Card(u32);
    /// # fui::doctest::show(move |ui| {
    /// let lane = ui.button("Done").outline().response();
    /// let target = ui.drop_target::<Card>(&lane);
    /// if target.hovered() {
    ///     ui.text("Release to move here").muted();
    /// }
    /// # });
    /// ```
    pub fn hovered(&self) -> bool {
        self.hovered
    }

    /// The dragged value while a drag carrying a `T` is over the target.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct Card(&'static str);
    /// # fui::doctest::show(move |ui| {
    /// let lane = ui.button("Done").outline().response();
    /// let title = ui.drop_target::<Card>(&lane).payload().map(|c| c.0);
    /// if let Some(title) = title {
    ///     ui.text(title);
    /// }
    /// # });
    /// ```
    pub fn payload(&self) -> Option<&T> {
        self.hovered
            .then(|| self.ctx.drag.as_ref()?.payload.downcast_ref::<T>())
            .flatten()
    }

    /// Where the pointer is in the target while a drag carrying a `T` is over it, from 0 to 1
    /// across and down, such as to drop before or after an item, or at an edge of a pane.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct Tab(usize);
    /// # fui::doctest::show(move |ui| {
    /// let pane = ui.canvas(200, 120).paint(|_| {});
    /// let target = ui.drop_target::<Tab>(&pane);
    /// if let Some((rx, _ry)) = target.pointer_relative() {
    ///     let left_half = rx < 0.5;
    ///     let _ = left_half;
    /// }
    /// # });
    /// ```
    pub fn pointer_relative(&self) -> Option<(f32, f32)> {
        self.relative
    }

    /// Takes the value dropped on the target this frame. Once taken, targets declared later,
    /// such as one around this one, get `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct Tab(usize);
    /// # fui::doctest::show(move |ui| {
    /// let slot = ui.button("Tab 2").ghost().response();
    /// if let Some(Tab(_from)) = ui.drop_target::<Tab>(&slot).drop() {
    ///     // Reorder tabs.
    /// }
    /// # });
    /// ```
    pub fn drop(&mut self) -> Option<T> {
        if !self.hovered {
            return None;
        }
        let ready = self.ctx.drag.as_ref().is_some_and(|d| d.dropped && d.payload.is::<T>());
        if !ready {
            return None;
        }
        let drag = self.ctx.drag.take()?;
        self.hovered = false;
        self.relative = None;
        self.ctx.settle = true;
        drag.payload.downcast::<T>().ok().map(|b| *b)
    }
}

impl Context {
    pub(crate) fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Follows the drag at the start of a frame: Escape cancels it, a release drops it, and near
    /// the edge of a scroll area it scrolls.
    pub(crate) fn drag_begin(&mut self, window: (f32, f32)) {
        self.drag_out_over = self.input.drag_ended.is_some();
        let Some(drag) = &mut self.drag else {
            // A touch that turned into scrolling, or a release, ends a press that could drag.
            if self.input.cancel || !self.input.down {
                self.pending_drag = None;
            }
            return;
        };
        let released = self.input.released || !self.input.down;
        // Escape cancels the drag, and not also a popup or dialog around it.
        let escape = self.input.keys.contains(&Key::Escape);
        if escape {
            self.input.keys.retain(|&key| key != Key::Escape);
        }
        // A touch the system cancels ends the drag without a drop.
        if escape || self.input.cancel {
            (self.drag, self.pending_drag, self.settle) = (None, None, true);
            return;
        }
        drag.outside = is_outside(self.input.pointer, window);
        drag.dropped = released;
        if released {
            self.settle = true;
            return;
        }
        let scrolls = self.drag_scroll();
        self.repaint |= scrolls;
        if let Some(drag) = &mut self.drag {
            drag.scrolls = scrolls;
        }
    }

    pub(crate) fn drag_end_frame(&mut self) {
        // Its source reads how a drag out ended in the frame it did; a source that is gone by
        // then does not keep the next drag out from starting.
        if std::mem::take(&mut self.drag_out_over) {
            self.drag_out_source = None;
        }
        if self.drag.as_ref().is_some_and(|d| d.dropped) {
            self.drag = None;
        }
        if !self.input.down {
            self.pending_drag = None;
        }
    }
}

fn is_outside(pointer: Option<(f32, f32)>, (w, h): (f32, f32)) -> bool {
    match pointer {
        None => true,
        Some((x, y)) => x < 0.0 || y < 0.0 || x > w || y > h,
    }
}
