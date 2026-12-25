//! 滚轮、触控板、捏合与拖拽滚动路由。

use super::*;

impl Context {
    /// The area a scroll along `axis` (down, across) moves from `hit`, the innermost under the
    /// pointer: the one its gesture started in while the gesture goes on, so that it stops at
    /// that area's edge; else the innermost of `hit` and the areas around it that can still
    /// scroll in `delta`'s direction, so that a new gesture at an edge moves the area around.
    fn gesture_target(&self, axis: usize, hit: Id, delta: f32, now: Instant) -> Id {
        let chain = || std::iter::successors(Some(hit), |id| self.scroll.get(id)?.parent);
        if self.input.touch_scroll {
            if let Some(id) = self.inertia[axis].dragging() {
                return id;
            }
        } else if let Some((id, at)) = self.scroll_gesture[axis]
            && now.saturating_duration_since(at) < GESTURE
            && chain().any(|area| area == id)
        {
            return id;
        }
        let room = |id: &Id| self.scroll.get(id).is_some_and(|s| s.room(delta) > 0.0);
        chain().find(room).unwrap_or(hit)
    }

    /// The axes (down, across) a finger drag moves `targets` along: both of an area scrolling
    /// both ways, else the one the drag started along.
    fn drag_axes(&self, targets: [Option<Id>; 2], (dy, dx): (f32, f32)) -> [bool; 2] {
        let dragging = [0, 1].map(|axis| self.inertia[axis].dragging().is_some());
        if dragging != [false, false] {
            return dragging;
        }
        if let [Some(down), Some(across)] = targets
            && across == crate::context::across(down)
        {
            return [true, true];
        }
        let sideways = targets[1].is_some() && (dx.abs() > dy.abs() || targets[0].is_none());
        [!sideways, sideways]
    }

    /// Finds the widget this frame's pinch zooms: the topmost under its center that asked for
    /// pinches in the last frame, and not covered by a higher layer. Over one, Command with the
    /// wheel pinches instead of scrolling. `top` is the topmost widget under the pointer.
    pub(crate) fn route_pinch(&mut self, top: Option<(Id, u16)>) {
        self.pinched = None;
        let input = &self.input;
        let control = input.command || input.wheel_control;
        let wheel = control && !input.touch_scroll && (input.scroll, input.scroll_x) != (0.0, 0.0);
        let Some((x, y)) = input.pinch.map(|p| p.center).or(input.pointer.filter(|_| wheel)) else {
            return;
        };
        let mut best: Option<(Id, u16)> = None;
        for &(id, rect, layer) in &self.hits {
            if self.pinchers.contains(&id)
                && rect.contains(x, y)
                && best.is_none_or(|(_, top)| layer >= top)
            {
                best = Some((id, layer));
            }
        }
        let Some((id, layer)) = best else {
            return;
        };
        if top.is_some_and(|(_, above)| layer < above) {
            return;
        }
        self.pinched = Some(id);
        if wheel && input.pinch.is_none() {
            // A wheel notch zooms by about a fifth.
            let factor = (-(input.scroll + input.scroll_x) / WHEEL_ZOOM).exp();
            self.input.pinch_by(factor, (x, y));
            (self.input.scroll, self.input.scroll_x) = (0.0, 0.0);
        }
    }

    /// Ends a phased trackpad gesture; its momentum is over.
    fn end_scroll_flow(&mut self) {
        self.scroll_flow = ScrollFlow::default();
    }

    /// The area a phased trackpad gesture owns on `axis`, while it is still shown and not covered
    /// by a higher layer than `top`.
    fn scroll_owner(&self, axis: usize, top: Option<(Id, u16)>) -> Option<Id> {
        let id = self.scroll_flow.owner[axis]?;
        let hits = [&self.scroll_hits, &self.scroll_hits_x][axis];
        let &(_, visible, layer) = hits.iter().find(|&&(area, _, _)| area == id)?;
        let reachable = visible.w > 0.0
            && visible.h > 0.0
            && top.is_none_or(|(_, above)| layer >= above)
            && self.scroll.contains_key(&id);
        reachable.then_some(id)
    }

    /// `top` is the topmost widget under the pointer and its layer.
    pub(crate) fn route_scroll(&mut self, top: Option<(Id, u16)>, now: Instant) {
        if self.input.scroll_began {
            self.scroll_gesture = [None; 2];
            // A finger touched the trackpad: the next scroll picks its area afresh, even while
            // the last gesture still coasts.
            self.scroll_flow = ScrollFlow {
                active: !self.input.scroll_notches,
                ..ScrollFlow::default()
            };
        } else if self
            .scroll_flow
            .ended
            .is_some_and(|at| now.saturating_duration_since(at) >= MOMENTUM_HANDOFF)
        {
            self.end_scroll_flow();
        }
        if self.input.scroll_ended {
            self.scroll_flow.ended = Some(now);
        }
        let (mut dx, mut dy) = (self.input.scroll_x, self.input.scroll);
        if dx == 0.0 && dy == 0.0 {
            return;
        }
        let touch = self.input.touch_scroll;
        // Discrete wheel steps and backends without phases route each scroll on its own.
        let continuous = !touch && self.scroll_flow.active && !self.input.scroll_notches;
        if continuous {
            // Momentum that starts as the fingers lift goes on in the same area.
            self.scroll_flow.ended = None;
        } else if !touch && self.input.scroll_notches {
            // A wheel's notches are discrete scrolls, not the rest of a trackpad gesture.
            self.end_scroll_flow();
        }
        // Areas covered by a higher layer do not scroll.
        let reachable = |hits| {
            (self.topmost(hits)).filter(|&(_, layer)| top.is_none_or(|(_, above)| layer >= above))
        };
        let hits = [&self.scroll_hits, &self.scroll_hits_x].map(|h| reachable(h).map(|(id, _)| id));
        let input = hits[1].is_some_and(|id| self.editables.contains(&id));
        let swap = if continuous {
            // Keep a horizontal area the vertical wheel scrolled for the whole gesture.
            self.scroll_flow.swapped || (hits[0].is_none() && self.scroll_flow.owner[0].is_none())
        } else {
            hits[0].is_none()
        };
        if !touch && dx == 0.0 && !input && swap {
            // Only a horizontal area: the vertical wheel scrolls it, unless it is a text input,
            // whose text a wheel does not move.
            (dx, dy) = (dy, 0.0);
            if continuous {
                self.scroll_flow.swapped = true;
            }
        }
        let deltas = [dy, dx];
        let targets = if !touch && continuous {
            [0, 1].map(|axis| {
                if deltas[axis] == 0.0 {
                    return None;
                }
                if self.scroll_flow.owner[axis].is_some() {
                    // An area that closed or is covered takes the rest of the gesture with it.
                    return self.scroll_owner(axis, top);
                }
                let id = self.gesture_target(axis, hits[axis]?, deltas[axis], now);
                self.scroll_flow.owner[axis] = Some(id);
                Some(id)
            })
        } else {
            [0, 1].map(|axis| Some(self.gesture_target(axis, hits[axis]?, deltas[axis], now)))
        };
        let moved = if touch {
            self.drag_axes(targets, (dy, dx))
        } else {
            deltas.map(|delta| delta != 0.0)
        };
        // A wheel's notches glide, unless scroll motion is off.
        let glides =
            self.input.scroll_notches && !touch && self.theme.motion_enabled(MotionEffect::Scroll);
        for axis in 0..2 {
            let (Some(id), delta) = (targets[axis], deltas[axis]) else {
                continue;
            };
            if !moved[axis] {
                continue;
            }
            let scale = self.scroll.get(&id).map_or(1.0, |s| s.transform.scale);
            let delta = delta / scale;
            if !touch {
                self.scroll_gesture[axis] = Some((id, now));
            }
            if glides {
                let at = self.input.scroll_at.unwrap_or(now);
                self.inertia[axis].notch(id, delta, at, now, self.dt);
                continue;
            }
            if let Some(state) = self.scroll.get_mut(&id) {
                state.offset += delta;
                state.moved_at = Some(now);
            }
            if touch {
                self.inertia[axis].drag(id, delta, now);
            }
        }
    }

    /// Scrolls the area under the pointer toward an edge it is near, faster nearer the edge, and
    /// the area the dragged widget came from once the pointer has left it, as when an item is
    /// carried past the end of its list. Returns whether it can go on scrolling, so that frames
    /// keep coming.
    pub(crate) fn drag_scroll(&mut self) -> bool {
        let Some((x, y)) = self.input.pointer else {
            return false;
        };
        // Areas covered by a higher layer, such as an open menu, do not scroll.
        let top = self.topmost(&self.hits).map(|(_, layer)| layer);
        let origin = self.drag.as_ref().map(|drag| drag.origin);
        let mut more = false;
        for horizontal in [false, true] {
            let hits = if horizontal {
                &self.scroll_hits_x
            } else {
                &self.scroll_hits
            };
            let Some((id, area, layer)) = aim(hits, (x, y), horizontal, origin) else {
                continue;
            };
            if top.is_some_and(|top| layer < top) {
                continue;
            }
            let (at, start, len) = match horizontal {
                true => (x, area.x, area.w),
                false => (y, area.y, area.h),
            };
            let band = edge(len);
            let toward = if at < start + band {
                ((at - start) / band - 1.0).max(-1.0)
            } else if at > start + len - band {
                (1.0 - (start + len - at) / band).min(1.0)
            } else {
                continue;
            };
            let Some(state) = self.scroll.get_mut(&id) else {
                continue;
            };
            let end = state.metrics().max_offset();
            let scale = state.transform.scale;
            state.offset = (state.offset + toward * SCROLL_SPEED * self.dt / scale).clamp(0.0, end);
            more |= if toward < 0.0 {
                state.offset > 0.0
            } else {
                state.offset < end
            };
        }
        more
    }
}

/// How near an edge of a scroll area `len` long a drag scrolls it: a sixth of it, within
/// [`SCROLL_EDGE`] and three times it, and never more than a quarter of a short area.
fn edge(len: f32) -> f32 {
    (len / 6.0).clamp(SCROLL_EDGE, SCROLL_EDGE * 3.0).min(len / 4.0)
}

/// The area one axis of a drag scrolls: the one the pointer is in, and when it is in none, the
/// nearest one the dragged widget started in, so that carrying an item past the end of its list
/// keeps the list moving.
fn aim(
    hits: &[(Id, Rect, u16)],
    at: (f32, f32),
    horizontal: bool,
    origin: Option<Rect>,
) -> Option<(Id, Rect, u16)> {
    let gap = |area: &Rect| {
        let (start, len) = match horizontal {
            true => (area.x, area.w),
            false => (area.y, area.h),
        };
        let at = match horizontal {
            true => at.0,
            false => at.1,
        };
        (start - at).max(at - start - len).max(0.0)
    };
    hits.iter()
        .rev()
        .filter(|(_, area, _)| {
            gap(area) == 0.0
                || origin.is_some_and(|origin| {
                    let shared = area.intersect(origin);
                    shared.w > 0.0 && shared.h > 0.0
                })
        })
        .min_by(|a, b| gap(&a.1).total_cmp(&gap(&b.1)).then(b.2.cmp(&a.2)))
        .map(|&(id, area, layer)| (id, area, layer))
}
