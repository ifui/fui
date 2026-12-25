//! 滚动区域整体移动检测与损坏区域声明。

use super::*;

impl Context {
    /// The one scroll area whose content alone moved since the last frame, by whole physical
    /// pixels, if copying its pixels is right and pays: nothing is drawn over it, nothing but
    /// plain backgrounds behind it, and shadows cover enough of it to cost more to draw again than
    /// to copy. Other content draws faster than its pixels are copied.
    pub(super) fn moved_area(&self, renderer: &Renderer) -> Option<Moved> {
        if self.top_layer > 0 || renderer.wallpaper().is_some() {
            return None;
        }
        let mut scrolled = self.paint.scrolled.iter().filter_map(|now| {
            let before = self.paint.scrolled_before.iter().find(|before| before.id == now.id)?;
            (now.offset != before.offset).then_some((now, before))
        });
        let (now, before) = scrolled.next()?;
        let same = |s: &Scrolled| (s.rect, s.clip, s.look);
        if scrolled.next().is_some() || same(now) != same(before) {
            return None;
        }
        let (start, end) = (now.nodes.0 as usize, now.nodes.1 as usize);
        let style = &self.tree.nodes[start].style;
        // Its own background and edges stay in place.
        let plain = matches!(self.elements[start], Content::Box)
            && style.gradient.is_none()
            && style.radius.max() == 0.0
            && style.border.is_none()
            && !style.has_outset()
            && self.opacities[start] >= 1.0;
        let (w, h) = renderer.logical_size();
        let clip = now.clip.intersect(Rect::new(0.0, 0.0, w, h));
        let by_px = (
            before.offset.0 - now.offset.0,
            before.offset.1 - now.offset.1,
        );
        if !plain || !visible(clip) || by_px == (0, 0) || self.under_rounded_clip(start) {
            return None;
        }
        if !self.tree.transforms.is_empty()
            && (start..end).any(|i| {
                !self.tree.transform_of(i).is_identity()
                    || self.tree.nodes[i].child_transform != NONE
            })
        {
            return None;
        }
        // A custom area is not moved by whole pixels, so it moves exactly only at exact scales.
        let custom = |i: usize| matches!(self.elements[i], Content::Custom { .. });
        if !exact_scale(self.scale) && (start + 1..end).any(custom) {
            return None;
        }
        let covers = |i: usize| visible(self.reach(i, self.text_pad(i)).intersect(clip));
        if (end..self.tree.nodes.len()).any(covers) {
            return None;
        }
        if !style.background.is_some_and(|c| c.a >= 1.0) {
            let behind = |k: usize| {
                let node = &self.tree.nodes[k];
                let r = node.rect;
                let around = r.x <= clip.x
                    && r.y <= clip.y
                    && r.right() >= clip.right()
                    && r.bottom() >= clip.bottom();
                around
                    && matches!(self.elements[k], Content::Box)
                    && node.style.gradient.is_none()
                    && node.style.radius.max() == 0.0
                    && node.style.border.is_none()
                    && !node.style.has_outset()
            };
            if (0..start).any(|k| covers(k) && !behind(k)) {
                return None;
            }
        }
        let area = |r: Rect| r.w * r.h;
        let shadowed: f32 = (start + 1..end)
            .filter_map(|i| {
                self.shadow_ink(i).map(|r| area(r.intersect(self.clips[i]).intersect(clip)))
            })
            .sum();
        if shadowed * SHADOW_COST < area(clip) {
            return None;
        }
        let by = (by_px.0 as f32 / self.scale, by_px.1 as f32 / self.scale);
        let before = before.nodes.0 as usize..before.nodes.1 as usize;
        Some(Moved {
            now: start..end,
            before,
            clip,
            by,
            by_px,
        })
    }

    /// Declares the move of `moved` and what changed around it and within it, and returns the
    /// declared area.
    pub(super) fn declare_moved(&self, renderer: &mut Renderer, moved: &Moved) -> f32 {
        let Moved {
            now,
            before,
            clip,
            by,
            by_px,
        } = moved;
        renderer.scroll_next_frame(*clip, by.0, by.1);
        // What comes into view.
        let mut area = by.0.abs() * clip.h + by.1.abs() * clip.w;
        let mut add = |rect: Rect| {
            if visible(rect) {
                renderer.damage_next_frame(rect);
                area += rect.w * rect.h;
            }
        };

        // Outside the area, nodes pair up by index, from the start and from the end.
        let mut outside = |a: Option<&Paint>, b: Option<&Paint>| match (a, b) {
            (Some(a), Some(b)) if a.hash == b.hash => {}
            (a, b) => a.into_iter().chain(b).for_each(|p| add(p.ink)),
        };
        for i in 0..now.start.max(before.start) {
            let a = (i < now.start).then(|| &self.paint.paints[i]);
            outside(a, (i < before.start).then(|| &self.paint.painted[i]));
        }
        let tails = (
            self.paint.paints.len() - now.end,
            self.paint.painted.len() - before.end,
        );
        for k in 0..tails.0.max(tails.1) {
            let a = (k < tails.0).then(|| &self.paint.paints[now.end + k]);
            outside(
                a,
                (k < tails.1).then(|| &self.paint.painted[before.end + k]),
            );
        }

        // Inside, a virtual list or a tree may add and drop rows at the ends, which shifts the
        // indices of all others: find the shift from a few nodes in view.
        let inner = (now.start + 1..now.end, before.start + 1..before.end);
        let pinned = |p: &Paint, area: usize| p.pinned && p.parent as usize == area;
        // Rows coming and going above a node move where it lays out by rounding error: it
        // still draws the same pixels if its edges and middle round to the same ones.
        let scale = self.scale;
        let placed = |p: &Paint, (w, h): (f32, f32)| {
            let ((x, y), _) = p.drawn;
            let middle = round_half_up((y + h / 2.0) * scale) as i32;
            (pixels(Rect::new(x, y, w, h), scale), middle)
        };
        let moved_along = |i: usize, j: usize| {
            let (a, b) = (&self.paint.paints[i], &self.paint.painted[j]);
            let size = (self.tree.nodes[i].rect.w, self.tree.nodes[i].rect.h);
            !pinned(a, now.start)
                && !pinned(b, before.start)
                && a.look == b.look
                && (b.drawn.1.0 + by_px.0, b.drawn.1.1 + by_px.1) == a.drawn.1
                && placed(a, size) == placed(b, size)
        };
        let pair =
            |i: usize, shift: isize| i.checked_add_signed(shift).filter(|j| inner.1.contains(j));
        let probes = [1, 2, 3].into_iter().filter_map(|quarter| {
            let from = inner.0.start + inner.0.len() * quarter / 4;
            (from..inner.0.end).find(|&i| {
                let p = &self.paint.paints[i];
                visible(p.ink) && !pinned(p, now.start)
            })
        });
        let same = before.start as isize - now.start as isize;
        let shift = if probes.clone().any(|i| pair(i, same).is_some_and(|j| moved_along(i, j))) {
            same
        } else {
            probes
                .clone()
                .find_map(|i| {
                    let j = inner.1.clone().find(|&j| moved_along(i, j))?;
                    Some(j as isize - i as isize)
                })
                .unwrap_or(same)
        };
        let moved_ink = |p: &Paint| {
            let r = p.ink;
            Rect::new(r.x + by.0, r.y + by.1, r.w, r.h).intersect(*clip)
        };
        for i in inner.0.clone() {
            match pair(i, shift) {
                Some(j) if moved_along(i, j) => {}
                Some(j) => {
                    add(self.paint.paints[i].ink);
                    add(moved_ink(&self.paint.painted[j]));
                }
                None => add(self.paint.paints[i].ink),
            }
        }
        for j in inner.1.clone() {
            let i = j.checked_add_signed(-shift);
            if i.is_none_or(|i| !inner.0.contains(&i)) {
                add(moved_ink(&self.paint.painted[j]));
            }
        }
        area
    }
}
