//! 焦点导航与滚入可视区域：菜单方向键、最小滚动揭示与焦点矩形偏移计算。

use fui_render::Rect;

use super::super::{Context, ScrollState, scroll_px};
use crate::id::Id;
use crate::input::Key;

impl Context {
    /// Up and Down: cycles through the topmost menu, starting at an end if focus is outside.
    pub(crate) fn move_in_menu(&mut self) {
        let step = (self.input.widget_keys().iter()).fold(0i32, |step, key| match key {
            Key::Down => step + 1,
            Key::Up => step - 1,
            _ => step,
        });
        let layer_of = |&(_, node): &(Id, u32)| self.layers[node as usize];
        let floor = self.modal_floor();
        let Some(top) = self
            .menu_items
            .iter()
            .map(layer_of)
            .max()
            .filter(|&layer| step != 0 && layer >= floor)
        else {
            return;
        };
        let items = || self.menu_items.iter().filter(|item| layer_of(item) == top);
        let count = items().count() as i32;
        let current = items().position(|&(id, _)| Some(id) == self.focus);
        let next = match current {
            Some(i) => (i as i32 + step).rem_euclid(count),
            None if step > 0 => 0,
            None => count - 1,
        };
        self.focus = items().nth(next as usize).map(|&(id, _)| id);
        self.focus_visible = true;
        // Scroll the item into view in a tall menu.
        self.reveal_focus = true;
    }

    /// Scrolls enclosing scroll areas minimally to show the focused widget; laid out next pass.
    pub(crate) fn reveal_focused(&mut self, override_scroll: bool) {
        let Some(focus) = self.focus else {
            return;
        };
        // Menu items are not Tab stops but arrows focus them.
        let mut candidates = self.focusables.iter().chain(&self.menu_items);
        if let Some(&(_, node)) = candidates.find(|&&(id, _)| id == focus) {
            if let Some((_, full)) = self.focus_rects(focus, node) {
                self.reveal_rect(node, full, override_scroll);
            }
        } else {
            // A row far from view is built only once it has the focus, as the next pass does.
            self.reveal_focus = self.settle;
        }
    }

    /// Scrolls enclosing scroll areas minimally to show widget `id`, if it was declared this
    /// pass; laid out next pass.
    pub(crate) fn reveal_widget(&mut self, id: Id) {
        let mut candidates = self.widgets.iter().chain(&self.focusables);
        if let Some(&(_, node)) = candidates.find(|&&(widget, _)| widget == id) {
            let full =
                self.focus_rects(id, node).map_or(self.tree.nodes[node as usize].rect, |r| r.1);
            self.reveal_rect(node, full, false);
        }
    }

    /// Scrolls the enclosing scroll areas on the widget's layer minimally to show `rect`, part of it.
    pub(crate) fn reveal_rect(&mut self, node: u32, rect: Rect, override_scroll: bool) {
        if self.scrollers.is_empty() {
            return;
        }
        let mut offsets = std::mem::take(&mut self.reveal_offsets);
        if self
            .reveal_plan(node, rect, override_scroll, |id, offset| {
                offsets.push((id, offset))
            })
            .is_some()
        {
            for &(id, offset) in &offsets {
                if override_scroll {
                    if let Some(entry) = self.focus_offsets.iter_mut().find(|entry| entry.0 == id) {
                        entry.1 = offset;
                    } else {
                        self.focus_offsets.push((id, offset));
                    }
                }
                let state = self.scroll.get_mut(&id).unwrap();
                if state.offset != offset {
                    state.offset = offset;
                    self.inertia.iter_mut().for_each(|i| i.stop(id));
                    self.relayout = true;
                }
            }
        }
        offsets.clear();
        self.reveal_offsets = offsets;
    }
}

impl ScrollState {
    pub(super) fn offset_to_reveal(&self, view: Rect, rect: Rect, drawn: i32, scale: f32) -> f32 {
        const MARGIN: f32 = 8.0;
        let (start, at, length) = if self.horizontal {
            (view.x, rect.x, rect.w)
        } else {
            (view.y, rect.y, rect.h)
        };
        // An app request may have updated the offset after this rectangle was laid out.
        let at = at - (scroll_px(self.offset, scale) - drawn) as f32 / scale;
        let before = at - (start + MARGIN);
        let after = at + length - (start + self.viewport - MARGIN);
        // Scroll minimally; align the start of a target too large for the view.
        let delta = if before < 0.0 {
            before
        } else {
            after.max(0.0).min(before)
        };
        (self.offset + delta).clamp(0.0, (self.extent - self.viewport).max(0.0))
    }
}
