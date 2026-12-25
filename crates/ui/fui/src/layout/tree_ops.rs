//! 树结构操作：节点开启/关闭、变换、网格权重与基线。

use super::*;

impl Tree {
    pub(crate) fn clear(&mut self) {
        self.nodes.clear();
        self.open.clear();
        self.child_transforms.clear();
        self.transforms.clear();
        self.grid_weights.clear();
    }

    /// Stores sanitized grid track weights and returns their `(start, len)` range.
    pub(crate) fn push_grid_weights(&mut self, weights: &[f32]) -> (u32, u32) {
        if weights.is_empty() {
            return (0, 0);
        }
        let start = self.grid_weights.len() as u32;
        self.grid_weights.extend(weights.iter().map(|&w| sanitize_weight(w)));
        (start, weights.len() as u32)
    }

    /// Attaches column and row stretch weight ranges to `index`.
    pub(crate) fn set_grid_weights(&mut self, index: u32, cols: (u32, u32), rows: (u32, u32)) {
        let node = &mut self.nodes[index as usize];
        node.col_weights = cols;
        node.row_weights = rows;
    }

    pub(super) fn grid_weight(&self, (start, len): (u32, u32), index: u32) -> f32 {
        if index < len {
            self.grid_weights[(start + index) as usize]
        } else {
            1.0
        }
    }

    pub(super) fn weight_sum(&self, range: (u32, u32), indices: std::ops::Range<u32>) -> f32 {
        if range.1 == 0 {
            (indices.end - indices.start) as f32
        } else {
            indices.map(|k| self.grid_weight(range, k)).sum()
        }
    }

    /// Sets the 2D transform applied to the children of `index`.
    pub(crate) fn set_child_transform(&mut self, index: u32, transform: Transform) {
        if transform.is_identity() {
            return;
        }
        let slot = self.child_transforms.len() as u32;
        self.child_transforms.push(transform);
        self.nodes[index as usize].child_transform = slot;
    }

    /// The transform applied to the children of node `index`, if any.
    pub(crate) fn child_transform_of(&self, index: usize) -> Option<Transform> {
        let slot = self.nodes[index].child_transform;
        (slot != NONE).then(|| self.child_transforms[slot as usize])
    }

    /// The accumulated local-to-window transform of node `index`.
    pub(crate) fn transform_of(&self, index: usize) -> Transform {
        self.transforms.get(index).copied().unwrap_or(Transform::IDENTITY)
    }

    /// The rectangle of node `index` in window logical coordinates.
    pub(crate) fn window_rect(&self, index: usize) -> Rect {
        self.transform_of(index).rect(self.nodes[index].rect)
    }

    /// Maps `rect` from `parent`'s child coordinate space into `parent`'s own coordinate space.
    pub(crate) fn child_to_parent(&self, parent: usize, rect: Rect) -> Rect {
        let Some(t) = self.child_transform_of(parent) else {
            return rect;
        };
        let p = &self.nodes[parent];
        Rect::new(
            p.rect.x + p.style.padding.left + t.x + rect.x * t.scale,
            p.rect.y + p.style.padding.top + t.y + rect.y * t.scale,
            rect.w * t.scale,
            rect.h * t.scale,
        )
    }

    /// The children of node `i` that take space in it.
    pub(crate) fn in_flow(&self, i: u32) -> impl Iterator<Item = &Node> + '_ {
        let first = Some(self.nodes[i as usize].first).filter(|&c| c != NONE);
        let next = |&c: &u32| Some(self.nodes[c as usize].next).filter(|&n| n != NONE);
        let kids = std::iter::successors(first, next).map(|c| &self.nodes[c as usize]);
        kids.filter(|n| !n.detached())
    }

    pub(crate) fn current(&self) -> u32 {
        self.open.last().copied().unwrap_or(NONE)
    }

    pub(crate) fn open(&mut self, style: Style) -> u32 {
        let index = self.nodes.len() as u32;
        let parent = self.current();
        self.nodes.push(Node {
            style,
            content: (0.0, 0.0),
            parent,
            first: NONE,
            last: NONE,
            next: NONE,
            end: NONE,
            scroll: (0, 0),
            both_axes: false,
            pans: false,
            yields: false,
            pairs: PairLayout::None,
            rect: Rect::new(0.0, 0.0, 0.0, 0.0),
            extent: (0.0, 0.0),
            frozen: false,
            shrink: false,
            min_content: 0.0,
            min_w: 0.0,
            float: None,
            at_pointer: false,
            pin: None,
            breaks: false,
            line: 0,
            baseline: -1.0,
            child_transform: NONE,
            col_weights: (0, 0),
            row_weights: (0, 0),
        });
        if parent != NONE {
            let p = &mut self.nodes[parent as usize];
            let previous = p.last;
            p.last = index;
            if previous == NONE {
                p.first = index;
            } else {
                self.nodes[previous as usize].next = index;
            }
        }
        self.open.push(index);
        index
    }

    pub(crate) fn open_float(&mut self, style: Style, place: Place) -> u32 {
        let index = self.open(style);
        self.nodes[index as usize].float = Some(place);
        index
    }

    /// A float whose `place` is a point such as the pointer rather than a position.
    pub(crate) fn open_pointer_float(&mut self, style: Style, place: Place) -> u32 {
        let index = self.open_float(style, place);
        self.nodes[index as usize].at_pointer = true;
        index
    }

    pub(crate) fn pinned(&mut self, style: Style, size: (f32, f32), pin: Pin) -> u32 {
        let index = self.leaf(style.w(size.0).h(size.1), (0.0, 0.0));
        self.nodes[index as usize].pin = Some(pin);
        index
    }

    pub(crate) fn close(&mut self) {
        if let Some(index) = self.open.pop() {
            self.nodes[index as usize].end = self.nodes.len() as u32;
        }
    }

    pub(crate) fn leaf(&mut self, style: Style, content: (f32, f32)) -> u32 {
        let index = self.open(style);
        self.nodes[index as usize].content = content;
        self.close();
        index
    }

    /// A text leaf that can narrow from `content` to `min_content`.
    pub(crate) fn wrap_leaf(&mut self, style: Style, content: (f32, f32), min_content: f32) -> u32 {
        let index = self.leaf(style, content);
        let node = &mut self.nodes[index as usize];
        (node.shrink, node.min_content) = (true, min_content);
        index
    }

    pub(crate) fn set_baseline(&mut self, index: u32, baseline: f32) {
        self.nodes[index as usize].baseline = baseline;
    }

    /// Distance from the node's top to its first baseline; valid after heights are known.
    ///
    /// Containers use the first child's. Textless, empty and wrapping nodes use the bottom.
    pub(super) fn baseline_of(&self, n: u32) -> f32 {
        let node = &self.nodes[n as usize];
        let top = node.style.padding.top;
        if node.first == NONE {
            return if node.baseline >= 0.0 {
                top + node.baseline
            } else {
                node.rect.h
            };
        }
        let mut child = node.first;
        while child != NONE && self.nodes[child as usize].detached() {
            child = self.nodes[child as usize].next;
        }
        if child == NONE || node.wraps() {
            return node.rect.h;
        }
        let c = &self.nodes[child as usize];
        let child_t = self.child_transform_of(n as usize);
        let child_scale = child_t.map_or(1.0, |t| t.scale);
        let inner = (node.rect.h - top - node.style.padding.bottom).max(0.0) / child_scale;
        let down = match node.style.direction {
            Direction::Column => {
                // A column's first child position depends on the total height.
                let (mut used, mut count) = (0.0f32, 0u32);
                let mut k = node.first;
                while k != NONE {
                    let kid = &self.nodes[k as usize];
                    if !kid.detached() {
                        (used, count) = (used + outer(kid, Axis::Y), count + 1);
                    }
                    k = kid.next;
                }
                used += node.style.main_gap() * count.saturating_sub(1) as f32;
                offset(node.style.main, (inner - used).max(0.0), count) + c.style.margin.top
            }
            Direction::Row | Direction::Stack => {
                let align = c.style.align_self.unwrap_or(node.style.cross);
                offset(align, (inner - outer(c, Axis::Y)).max(0.0), 1) + c.style.margin.top
            }
        };
        let offset_y = child_t.map_or(0.0, |t| t.y);
        top + offset_y + (down + self.baseline_of(child)) * child_scale
    }
}
