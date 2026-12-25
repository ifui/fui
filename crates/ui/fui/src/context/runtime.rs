//! 运行时节拍：指针步进、滚动停止、定时唤醒与光标闪烁。

use super::*;

impl Context {
    pub(crate) fn now(&self) -> Instant {
        self.last_time.unwrap_or_else(Instant::now)
    }

    /// How far the pointer moved from the frame before to this one, when it was there in both.
    pub(crate) fn pointer_step(&self) -> Option<(f32, f32)> {
        let (from, to) = (self.pointer.pointer_before?, self.input.pointer?);
        Some((to.0 - from.0, to.1 - from.1))
    }

    /// When the pointer last moved to another point, and how far it moved then.
    pub(crate) fn pointer_move(&self) -> Option<(Instant, (f32, f32))> {
        self.pointer.pointer_move
    }

    /// Stops a fling or wheel glide of the scroll area `id`, which a scrollbar or code scrolls
    /// instead.
    pub(crate) fn stop_scrolling(&mut self, id: Id) {
        self.inertia.iter_mut().for_each(|i| i.stop(id));
    }

    pub(crate) fn wake_at(&mut self, at: Instant) {
        self.wake = Some(self.wake.map_or(at, |w| w.min(at)));
    }

    /// Keeps the caret of the focused input `id` blinking, showing it from the start when another
    /// input's caret blinked before.
    pub(crate) fn blink_caret(&mut self, id: Id) {
        if self.caret_blink.is_none_or(|blink| blink.id != id) {
            self.restart_caret(id);
        }
    }

    /// Shows the caret of `id` again from the start of its shown half: it moved, or the input was
    /// typed in, pressed, or composed in.
    pub(crate) fn restart_caret(&mut self, id: Id) {
        self.caret_blink = Some(Blink {
            id,
            since: self.now(),
        });
    }

    /// Stops the caret of `id` blinking: its input, or its window, lost focus.
    pub(crate) fn end_caret(&mut self, id: Id) {
        if self.caret_blink.is_some_and(|blink| blink.id == id) {
            self.caret_blink = None;
        }
    }

    /// Whether the focused input shows its caret now.
    pub(crate) fn caret_shown(&self) -> bool {
        let Some(blink) = self.caret_blink else {
            return false;
        };
        let elapsed = self.now().saturating_duration_since(blink.since);
        (elapsed.as_millis() / BLINK.as_millis()).is_multiple_of(2)
    }

    /// When the focused input's caret next shows or hides.
    pub(crate) fn caret_next(&self) -> Option<Instant> {
        let blink = self.caret_blink?;
        let elapsed = self.now().saturating_duration_since(blink.since);
        let left = BLINK - Duration::from_millis((elapsed.as_millis() % BLINK.as_millis()) as u64);
        self.now().checked_add(left)
    }
}
