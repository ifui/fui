//! 浣嶇疆璁＄畻锛氳鍐呮憜鏀俱€佹粴鍔ㄥ亸绉汇€佸瓙椤归棿璺濅笌鏈€缁堟斁缃€?
use super::*;

impl Tree {
    /// Moves `child` to `at`, as if nothing scrolled, and by `shift` whole physical pixels.
    pub(super) fn put(
        &mut self,
        child: u32,
        at: (f32, f32),
        shift: (i32, i32),
        scale: f32,
        transform: Transform,
    ) {
        self.drawn[child as usize] = (at, shift);
        let rect = &mut self.nodes[child as usize].rect;
        (rect.x, rect.y) = (at.0 + shift.0 as f32 / scale, at.1 + shift.1 as f32 / scale);
        if !self.transforms.is_empty() {
            self.transforms[child as usize] = transform;
        }
    }

    /// The rect of node `i` as if nothing scrolled, and the shift of its children.
    pub(super) fn unscrolled(&self, i: usize) -> (Rect, (i32, i32)) {
        let ((x, y), shift) = self.drawn[i];
        let node = &self.nodes[i];
        (Rect::new(x, y, node.rect.w, node.rect.h), shift)
    }

    /// Coordinate frame for the children of node `i`: content rect, reference rect for absolute
    /// and pinned children, inherited scroll shift, local-to-window transform and physical scale.
    pub(super) fn child_space(
        &self,
        i: usize,
        scale: f32,
    ) -> (Rect, Rect, (i32, i32), Transform, f32) {
        let parent_t = self.transform_of(i);
        let node = &self.nodes[i];
        let pad = node.style.padding;
        if let Some(local_t) = self.child_transform_of(i) {
            let inner_w = (node.rect.w - pad.left - pad.right).max(0.0) / local_t.scale;
            let inner_h = (node.rect.h - pad.top - pad.bottom).max(0.0) / local_t.scale;
            let ox = node.rect.x + pad.left + local_t.x;
            let oy = node.rect.y + pad.top + local_t.y;
            let child_t = Transform {
                scale: parent_t.scale * local_t.scale,
                x: parent_t.x + parent_t.scale * ox,
                y: parent_t.y + parent_t.scale * oy,
            };
            let local = Rect::new(0.0, 0.0, inner_w, inner_h);
            // The container's own box in the space of its children, which absolute and pinned
            // children are placed against: its size with the padding taken out of the local
            // origin, so that the box edges stay where an untransformed container puts them, and
            // `translate` moves them as it moves every other child.
            let boxed = Rect::new(
                -pad.left / local_t.scale,
                -pad.top / local_t.scale,
                node.rect.w / local_t.scale,
                node.rect.h / local_t.scale,
            );
            (local, boxed, (0, 0), child_t, scale * child_t.scale)
        } else {
            let (rect, shift) = self.unscrolled(i);
            let content = Rect::new(
                rect.x + pad.left,
                rect.y + pad.top,
                (rect.w - pad.left - pad.right).max(0.0),
                (rect.h - pad.top - pad.bottom).max(0.0),
            );
            (content, rect, shift, parent_t, scale * parent_t.scale)
        }
    }

    pub(super) fn place_lines(&mut self, i: usize, scale: f32) {
        let style = self.nodes[i].style;
        let (content, rect, shift, child_t, child_scale) = self.child_space(i, scale);
        // Scrolled as the children of a row or column are; see `place`.
        let ((bx, by), scrolled) = self.scrolled(i, shift);
        let (bx, by) = (bx as f32 / child_scale, by as f32 / child_scale);
        let x0 = content.x - bx;
        let inner = content.w;
        let window = self.nodes[0].rect;
        let (gap_x, gap_y) = style.gaps();
        let top = content.y - by;
        let mut y = top;
        let mut widest = 0.0f32;
        let unit = self.row_unit(i, content.h);
        let mut row = 0u32;
        let mut start = self.nodes[i].first;
        while start != NONE {
            let (end, width, mut height, count) = self.line_from(start);
            if count > 0 {
                height = self.row_height(unit, row, height);
                row += 1;
            }
            let free = (inner - width).max(0.0);
            let extra = spread(style.main, free, count);
            let mut x = x0 + offset(style.main, free, count);
            let mut child = start;
            while child != end {
                let c = &self.nodes[child as usize];
                let next = c.next;
                if let Some(place) = c.float {
                    let at = float_origin(place, c.at_pointer, c.rect, c.style.offset, window);
                    self.put(child, at, (0, 0), scale, Transform::IDENTITY);
                    child = next;
                    continue;
                }
                let (at, moved) = if let Some(pin) = c.pin {
                    (pin.origin(rect, c.rect), shift)
                } else if c.style.absolute {
                    let (x, y) = absolute_origin(c, rect);
                    ((x - bx, y - by), scrolled)
                } else {
                    let align = c.style.align_self.unwrap_or(style.cross);
                    let (top, _) = margins(&c.style, Axis::Y);
                    let down = offset(align, (height - outer(c, Axis::Y)).max(0.0), 1) + top;
                    let (left, _) = margins(&c.style, Axis::X);
                    let (dx, dy) = c.style.offset;
                    let at = (x + left + dx, y + down + dy);
                    x += outer(c, Axis::X) + gap_x + extra;
                    (at, scrolled)
                };
                self.put(child, at, moved, child_scale, child_t);
                child = next;
            }
            widest = widest.max(width);
            y += height + gap_y;
            start = end;
        }
        self.nodes[i].extent = (widest, (y - gap_y - top).max(0.0));
    }

    /// How the children of node `i` are scrolled: where they would draw scrolled by whole blocks,
    /// in physical pixels, and the rest as their shift. Their coordinates stay as small and
    /// precise as unscrolled ones, and only crossing a block changes where they draw.
    pub(super) fn scrolled(&self, i: usize, shift: (i32, i32)) -> ((i32, i32), (i32, i32)) {
        let (x, y) = self.nodes[i].scroll;
        let blocks = |px: i32| px - px.rem_euclid(SCROLL_BLOCK);
        let (bx, by) = (blocks(x), blocks(y));
        ((bx, by), (shift.0 - (x - bx), shift.1 - (y - by)))
    }

    pub(super) fn place(&mut self, scale: f32) {
        self.drawn.clear();
        self.drawn.resize(self.nodes.len(), ((0.0, 0.0), (0, 0)));
        self.transforms.clear();
        if !self.child_transforms.is_empty() {
            self.transforms.resize(self.nodes.len(), Transform::IDENTITY);
        }
        if let Some(root) = self.nodes.first() {
            self.drawn[0].0 = (root.rect.x, root.rect.y);
        }
        for i in 0..self.nodes.len() {
            let node = &self.nodes[i];
            if node.first == NONE {
                continue;
            }
            if node.wraps() {
                self.place_lines(i, scale);
                continue;
            }
            let style = node.style;
            let (content, rect, shift, child_t, child_scale) = self.child_space(i, scale);
            let (inner_x, inner_y, inner_w, inner_h) = (content.x, content.y, content.w, content.h);
            let Some(main) = main_axis(style.direction) else {
                let window = self.nodes[0].rect;
                let mut child = node.first;
                while child != NONE {
                    let c = &self.nodes[child as usize];
                    let next = c.next;
                    if let Some(place) = c.float {
                        let at = float_origin(place, c.at_pointer, c.rect, c.style.offset, window);
                        self.put(child, at, (0, 0), scale, Transform::IDENTITY);
                        child = next;
                        continue;
                    }
                    let (at, moved) = if let Some(pin) = c.pin {
                        (pin.origin(rect, c.rect), shift)
                    } else if c.style.absolute {
                        (absolute_origin(c, rect), shift)
                    } else {
                        // Margins keep a stacked child from the edges it is aligned to.
                        let across = c.style.justify_self.unwrap_or(style.main);
                        let down = c.style.align_self.unwrap_or(style.cross);
                        let (left, top) = (c.style.margin.left, c.style.margin.top);
                        let free_x = (inner_w - outer(c, Axis::X)).max(0.0);
                        let free_y = (inner_h - outer(c, Axis::Y)).max(0.0);
                        let (dx, dy) = c.style.offset;
                        let at = (
                            inner_x + left + offset(across, free_x, 1) + dx,
                            inner_y + top + offset(down, free_y, 1) + dy,
                        );
                        (at, shift)
                    };
                    self.put(child, at, moved, child_scale, child_t);
                    child = next;
                }
                continue;
            };
            let cross = if main == Axis::X { Axis::Y } else { Axis::X };
            let (main_start, main_len) = if main == Axis::X {
                (inner_x, inner_w)
            } else {
                (inner_y, inner_h)
            };
            let (cross_start, cross_len) = if main == Axis::X {
                (inner_y, inner_h)
            } else {
                (inner_x, inner_w)
            };

            let (mut used, mut widest, mut count) = (0.0f32, 0.0f32, 0u32);
            let mut child = node.first;
            while child != NONE {
                let c = &self.nodes[child as usize];
                if !c.detached() {
                    (used, count) = (used + outer(c, main), count + 1);
                    widest = widest.max(outer(c, cross));
                }
                child = c.next;
            }
            used += style.main_gap() * count.saturating_sub(1) as f32;
            let free = (main_len - used).max(0.0);
            let extra = spread(style.main, free, count);
            let ((bx, by), scrolled) = self.scrolled(i, shift);
            let (main_blocks, cross_blocks) = if main == Axis::X { (bx, by) } else { (by, bx) };
            let mut cursor =
                main_start + offset(style.main, free, count) - main_blocks as f32 / child_scale;
            let cross_start = cross_start - cross_blocks as f32 / child_scale;
            // Without children in its flow, it keeps the extent its own content gave it, as a
            // text input does.
            if count > 0 {
                self.nodes[i].extent = match main {
                    Axis::X => (used, widest),
                    Axis::Y => (widest, used),
                };
            }
            // Baseline row: align to the lowest baseline.
            let mut lowest = 0.0f32;
            if main == Axis::X {
                let mut child = self.nodes[i].first;
                while child != NONE {
                    let c = &self.nodes[child as usize];
                    let aligned = c.style.align_self.unwrap_or(style.cross) == Align::Baseline;
                    if aligned && !c.detached() {
                        lowest = lowest.max(self.baseline_of(child) + c.style.margin.top);
                    }
                    child = c.next;
                }
            }

            let window = self.nodes[0].rect;
            let mut child = self.nodes[i].first;
            while child != NONE {
                let c = &self.nodes[child as usize];
                let next = c.next;
                if let Some(place) = c.float {
                    let at = float_origin(place, c.at_pointer, c.rect, c.style.offset, window);
                    self.put(child, at, (0, 0), scale, Transform::IDENTITY);
                    child = next;
                    continue;
                }
                if let Some(pin) = c.pin {
                    self.put(child, pin.origin(rect, c.rect), shift, child_scale, child_t);
                    child = next;
                    continue;
                }
                if c.style.absolute {
                    // Placed in the box as unscrolled, and scrolled with the content.
                    let (x, y) = absolute_origin(c, rect);
                    let at = (x - bx as f32 / child_scale, y - by as f32 / child_scale);
                    self.put(child, at, scrolled, child_scale, child_t);
                    child = next;
                    continue;
                }
                let (before, after) = margins(&c.style, main);
                let (above, _) = margins(&c.style, cross);
                let size = get(c.rect, main);
                let align = c.style.align_self.unwrap_or(style.cross);
                let at = if align == Align::Baseline && main == Axis::X {
                    cross_start + lowest - self.baseline_of(child)
                } else {
                    let free = (cross_len - outer(c, cross)).max(0.0);
                    cross_start + above + offset(align, free, 1)
                };
                // Offset moves only the drawing, not the space taken.
                let (dx, dy) = self.nodes[child as usize].style.offset;
                let at = match main {
                    Axis::X => (cursor + before + dx, at + dy),
                    Axis::Y => (at + dx, cursor + before + dy),
                };
                self.put(child, at, scrolled, child_scale, child_t);
                cursor += before + size + after + style.main_gap() + extra;
                child = next;
            }
        }
    }
}
