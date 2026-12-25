//! 布局后的交互处理：命中测试、事件分发与焦点推进。

use super::*;

impl Context {
    pub(super) fn after_layout(&mut self) -> Option<Rect> {
        let n = self.tree.nodes.len();
        let scale = self.scale;
        self.clips.clear();
        self.clips_px.clear();
        self.layers.clear();
        self.layer_parents.clear();
        self.layer_parents.push(0);
        self.top_layer = 0;
        for i in 0..n {
            let node = &self.tree.nodes[i];
            // Overlays escape the parent's clip and get their own layer.
            let (parent, parent_px, layer) = if node.parent == NONE {
                let all = Rect::new(0.0, 0.0, f32::MAX, f32::MAX);
                (all, (0, 0, i32::MAX, i32::MAX), 0)
            } else if node.float.is_some() {
                self.top_layer += 1;
                self.layer_parents.push(self.layers[node.parent as usize]);
                let window = self.tree.nodes[0].rect;
                (window, clip_pixels(window, scale), self.top_layer)
            } else {
                let p = node.parent as usize;
                (self.clips[p], self.clips_px[p], self.layers[p])
            };
            self.layers.push(layer);
            let t = self.tree.transform_of(i);
            let (clip, clip_px) = if node.clips_x() {
                if t.is_identity() {
                    // Where the node draws, so that its clip moves with it by whole pixels.
                    let ((x, y), (dx, dy)) = self.tree.drawn[i];
                    let (left, top, right, bottom) =
                        clip_pixels(Rect::new(x, y, node.rect.w, node.rect.h), scale);
                    let mut px = (
                        parent_px.0.max(left + dx),
                        parent_px.1,
                        parent_px.2.min(right + dx),
                        parent_px.3,
                    );
                    if node.style.clip {
                        px.1 = px.1.max(top + dy);
                        px.3 = px.3.min(bottom + dy);
                    }
                    (node.clip_rect(parent), px)
                } else {
                    let win = t.rect(node.rect);
                    let (left, top, right, bottom) = clip_pixels(win, scale);
                    let mut px = (
                        parent_px.0.max(left),
                        parent_px.1,
                        parent_px.2.min(right),
                        parent_px.3,
                    );
                    if node.style.clip {
                        px.1 = px.1.max(top);
                        px.3 = px.3.min(bottom);
                    }
                    let clip = if node.style.clip {
                        parent.intersect(win)
                    } else {
                        parent.intersect(Rect::new(win.x, parent.y, win.w, parent.h))
                    };
                    (clip, px)
                }
            } else {
                (parent, parent_px)
            };
            self.clips.push(clip);
            self.clips_px.push(clip_px);
        }
        self.opacities.clear();
        for i in 0..n {
            let node = &self.tree.nodes[i];
            let parent = if node.parent == NONE {
                1.0
            } else {
                self.opacities[node.parent as usize]
            };
            self.opacities.push(parent * node.style.opacity);
        }
        let frame = self.frames;
        self.motion.transitions.retain(|_, &mut (_, seen)| seen == frame);
        self.motion.springs.retain(|_, &mut (_, seen)| seen == frame);
        self.carets.retain(|_, caret| caret.seen == frame);
        // Gone or without the focus, an input shows its caret again when it next has it.
        let held = |id: &Id| self.focus == Some(*id) && self.carets.contains_key(id);
        self.followed.input = self.followed.input.filter(held);
        self.histories.retain(|_, (_, seen)| *seen == frame);
        self.wraps.retain(|_, &mut (_, _, seen)| seen == frame);
        self.edits.retain(|_, &mut (_, seen)| seen == frame);
        self.popups.retain(|_, seen| *seen == frame);
        self.menus.retain(|_, &mut (_, seen)| seen == frame);
        // A dialog may not be declared on the frame it opens: keep it one more.
        self.dialogs.retain(|_, state| state.seen + 1 >= frame);
        // Allocates only when something goes.
        let mut gone = Vec::new();
        for (&id, &(_, seen)) in &self.toggles {
            if seen != frame && !self.inside_closed_branch(id, frame) {
                gone.push(id);
            }
        }
        for id in gone {
            self.toggles.remove(&id);
            self.inside.remove(&id);
        }
        self.forms.retain(|_, &mut (_, seen)| seen == frame);
        // `Drop` does the cleanup.
        self.locals.retain(|_, (_, seen)| *seen == frame);

        // Rebuild if a container's available width differs from the one used.
        let window = self.tree.nodes.first().map_or(0.0, |root| root.rect.w);
        for &(id, node) in &self.measured {
            let n = &self.tree.nodes[node as usize];
            let inner = (n.rect.w - n.style.padding.left - n.style.padding.right).max(0.0);
            let child_scale = self.tree.child_transform_of(node as usize).map_or(1.0, |t| t.scale);
            let inner = inner / child_scale;
            let known = self.widths.insert(id, (inner, frame)).map_or(window, |(w, _)| w);
            self.relayout |= (known - inner).abs() > 0.5;
        }
        self.widths.retain(|_, &mut (_, seen)| seen == frame);

        self.hits.clear();
        self.rects.clear();
        self.local_rects.clear();
        let mut next = 0;
        while let Some(&(id, node)) = self.widgets.get(next) {
            next += 1;
            if let Some(count) = self.link_hits(next - 1, id, node) {
                // The paragraph's other links follow its first, which placed them all.
                next += count - 1;
                continue;
            }
            let local = self.tree.nodes[node as usize].rect;
            let t = self.tree.transform_of(node as usize);
            let full = t.rect(local);
            let visible = self.clips[node as usize].intersect(full);
            if !self.passive.contains(&id) {
                self.hits.push((id, visible, self.layers[node as usize]));
            }
            self.rects.insert(id, (visible, full));
            if !t.is_identity() {
                self.local_rects.insert(id, (local, t));
            }
            // Canvas commands depend on the size known at build time.
            if let Content::Drawing { size, .. } = self.elements[node as usize]
                && size != (local.w, local.h)
            {
                self.relayout = true;
            }
        }
        self.press_through_decorations();
        for &(id, node) in &self.tooltip_labels {
            let i = node as usize;
            let full = self.tree.window_rect(i);
            let visible = self.clips[i].intersect(full);
            if self.opacities[i] > 0.0 {
                self.rects.entry(id).or_insert((visible, full));
            }
        }
        for &(id, node, top, bottom) in &self.culled {
            let i = node as usize;
            let local = self.tree.nodes[i].rect;
            let t = self.tree.transform_of(i);
            let full = t.rect(local);
            let visible = self.clips[i].intersect(full);
            self.rects.insert(id, (visible, full));
            if !t.is_identity() {
                self.local_rects.insert(id, (local, t));
            }
            let local_visible = t.inverse_rect(visible);
            let (from, to) = (local_visible.y - local.y, local_visible.bottom() - local.y);
            self.relayout |= visible.h > 0.0 && (from < top - 0.5 || to > bottom + 0.5);
        }
        self.link_rects();
        self.drop_focus_from_cut_links();
        let layer_of = |id: Id| (self.hits.iter()).find(|h| h.0 == id).map(|h| h.2);
        self.escape_target = (self.closers.iter().copied())
            .filter_map(|(id, node)| {
                let layer = node.map(|node| self.layers[node as usize]).or_else(|| layer_of(id));
                Some((layer?, id))
            })
            .max_by_key(|&(layer, _)| layer)
            .map(|(_, id)| id);
        self.scroll_hits.clear();
        self.scroll_hits_x.clear();
        // The scroll area of each node, down and across, to find the one around another.
        let areas = &mut self.scroll_nodes;
        areas.clear();
        if self.scrollers.len() > 1 {
            areas.resize(self.tree.nodes.len(), [None; 2]);
            for &(id, node, horizontal) in &self.scrollers {
                areas[node as usize][usize::from(horizontal)] = Some(id);
            }
        }
        self.measure_rows();
        for &(id, node, horizontal) in &self.scrollers {
            let n = &self.tree.nodes[node as usize];
            let p = n.style.padding;
            let (viewport, extent, drawn) = if horizontal {
                (n.rect.w - p.left - p.right, n.extent.0, n.scroll.0)
            } else {
                (n.rect.h - p.top - p.bottom, n.extent.1, n.scroll.1)
            };
            let viewport = viewport.max(0.0);
            // Rounding in the layout can leave content a hair longer than its area.
            let extent = if extent < viewport + 0.01 {
                extent.min(viewport)
            } else {
                extent
            };
            let max = (extent - viewport).max(0.0);
            let layer = self.layers[node as usize];
            // The nearest area around it on its layer that scrolls the same way.
            let mut parent = None;
            let mut at = if self.scroll_nodes.is_empty() {
                NONE
            } else {
                n.parent
            };
            while at != NONE && self.layers[at as usize] == layer && parent.is_none() {
                parent = self.scroll_nodes[at as usize][usize::from(horizontal)];
                at = self.tree.nodes[at as usize].parent;
            }
            let t = self.tree.transform_of(node as usize);
            let win_rect = t.rect(n.rect);
            let mut visible = self.clips[node as usize].intersect(win_rect);
            let clip = visible.intersect(self.tree.nodes[0].rect);
            // A scroll container can anchor an overlay without becoming a pointer target.
            self.rects.entry(id).or_insert((clip, win_rect));
            if !t.is_identity() {
                self.local_rects.entry(id).or_insert((n.rect, t));
            }
            // A header and the area under it are one place to the wheel and touch.
            let head = (self.followers.iter()).find(|f| f.0 == id || across(f.0) == id);
            if let Some(&(_, head)) = head {
                let rect = self.tree.window_rect(head as usize);
                let head = self.clips[head as usize].intersect(rect);
                if head.w > 0.0 && head.h > 0.0 {
                    let bottom = visible.bottom().max(head.bottom());
                    visible = Rect::new(head.x, head.y, head.w, bottom - head.y);
                }
            }
            let scale = self.scale * t.scale;
            let state = self.scroll.entry(id).or_default();
            let find_offset = |requests: &[(Id, f32)]| {
                requests.iter().find(|&&(area, _)| area == id).map(|&(_, offset)| offset)
            };
            let focus_offset = find_offset(&self.focus_offsets);
            let asked = focus_offset.or_else(|| find_offset(&self.offset_requests));
            // Where input, or code setting the offset, took it since the last layout.
            let wanted = asked.unwrap_or(state.offset);
            let first = state.seen == 0;
            let moved_away = !first && wanted < state.laid;
            let moved_toward = !first && wanted > state.laid;
            let end_requested = focus_offset.is_none() && self.end_requests.contains(&id);
            // At the end before this layout: a sticky area stays there as its content grows,
            // unless it was moved away from the end.
            let to_end =
                end_requested || (self.sticky.contains(&id) && !moved_away && state.at_end());
            // The offset itself, not the one drawn, so that steps below a pixel add up.
            let offset = match asked {
                Some(offset) => offset.min(max),
                None if to_end => max,
                None => state.offset.clamp(0.0, max),
            };
            let detached = if to_end || offset >= max {
                false
            } else if moved_away {
                true
            } else if moved_toward && offset >= max - END_SLACK {
                false
            } else {
                state.detached
            };
            let detached_changed = detached != state.detached;
            // Clamped or set, it stops a fling.
            let stops = offset != state.offset || asked.is_some();
            // The thumb depends on the area's size. Where an outer scroll moved the area matters
            // only to a thumb being dragged, which follows the pointer from there.
            let resized = (state.viewport, state.extent, state.frame.w, state.frame.h)
                != (viewport, extent, n.rect.w, n.rect.h)
                || (self.active == Some(id.with("thumb")) && state.frame != n.rect);
            // What was built for an overflow that is gone, as its bar, goes with another pass.
            let overflowed = state.overflows();
            let viewport_reader = state.viewport_query.take();
            self.relayout |=
                viewport_reader.is_some_and(|owner| state.viewport_for(id, owner) != Some(clip));
            *state = ScrollState {
                offset,
                viewport,
                extent,
                frame: n.rect,
                transform: t,
                clip,
                viewport_reader,
                viewport_query: None,
                grab: state.grab,
                horizontal,
                row: state.row,
                parent,
                laid: offset,
                detached,
                seen: self.frames,
                moved_at: state.moved_at,
                settled_at: state.settled_at,
                wanted_at: state.wanted_at,
            };
            if stops {
                self.inertia.iter_mut().for_each(|i| i.stop(id));
            }
            let drawn = scroll_px(offset, scale) != drawn;
            self.relayout |= drawn || (resized && (max > 0.0 || overflowed)) || detached_changed;
            let hits = if horizontal {
                &mut self.scroll_hits_x
            } else {
                &mut self.scroll_hits
            };
            hits.push((id, visible, layer));
        }
        self.settle_snaps();
        self.lists.retain(|_, list| list.seen == frame);
        let inertia = &mut self.inertia;
        let relayout = &mut self.relayout;
        self.scroll.retain(|&id, state| {
            let kept = state.seen == frame;
            if !kept {
                inertia.iter_mut().for_each(|i| i.stop(id));
                // A reader may still have used the last layout of an area that is now gone.
                *relayout |= state
                    .viewport_query
                    .is_some_and(|owner| state.viewport_for(id, owner).is_some());
            }
            kept
        });
        self.relayout = self.relayout
            || self.overlay_anchors.iter().any(|&(id, visible, old)| {
                let anchor = if visible {
                    self.visible_anchor_rect(id)
                } else {
                    self.full_rect_of(id)
                };
                anchor != old
            });

        self.focus_parts();
        self.contain_modal_focus();
        let assistive_focus = self.apply_assistive_focus();
        self.apply_focus_requests();
        let entry_focus = self.apply_entry_focus();
        let tab_focus = if self.input.widget_keys().contains(&Key::Tab) {
            self.move_focus()
        } else {
            None
        };
        self.move_in_menu();
        if std::mem::take(&mut self.reveal_focus) {
            let override_scroll = tab_focus
                .or(entry_focus)
                .or(assistive_focus)
                .is_some_and(|id| self.focus == Some(id));
            self.reveal_focused(override_scroll);
        }
        if let Some(id) = self.reveal.take() {
            self.reveal_widget(id);
        }
        if let Some((id, caret)) = self.reveal_caret.take()
            && let Some(&(_, node)) = self.widgets.iter().find(|&&(widget, _)| widget == id)
        {
            self.reveal_rect(node, caret, false);
        }

        let ImeTarget { node, caret, .. } = self.ime?;
        let node_idx = node as usize;
        let node = &self.tree.nodes[node_idx];
        let (rect, padding) = (node.rect, node.style.padding);
        let (x, y) = (
            rect.x + padding.left + caret.x,
            rect.y + padding.top + caret.y,
        );
        let caret_rect = self.tree.transform_of(node_idx).rect(Rect::new(x, y, caret.w, caret.h));
        // Clip against the scroll area that contains the input, so the candidate window is not
        // placed outside the viewport when the caret is scrolled out of view.
        let visible = self.clips[node_idx].intersect(caret_rect);
        (visible.w > 0.0 && visible.h > 0.0).then_some(caret_rect)
    }
}
