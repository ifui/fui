//! 甯冨眬涓绘祦绋嬶細鍏ュ彛銆佽嚜閫傚簲瀹藉害銆佹祴閲忎笌寮规€т几缂┿€?
use super::*;

impl Tree {
    #[cfg(test)]
    pub(super) fn layout(&mut self) {
        self.layout_widths();
        self.layout_heights(1.0);
    }

    /// Widths come first: the caller then wraps text and writes back its height.
    pub(crate) fn layout_widths(&mut self) {
        while !self.open.is_empty() {
            self.close();
        }
        self.fit(Axis::X);
        self.grow(Axis::X);
    }

    /// Heights come second, then positions, at `scale` for the scroll offsets.
    pub(crate) fn layout_heights(&mut self, scale: f32) {
        self.fit(Axis::Y);
        self.grow(Axis::Y);
        self.place(scale);
    }

    /// Children follow parents, so reverse order is bottom-up.
    pub(super) fn fit(&mut self, axis: Axis) {
        for i in (0..self.nodes.len()).rev() {
            let node = &self.nodes[i];
            let (pad, sizing, content) = match axis {
                Axis::X => (
                    node.style.padding.left + node.style.padding.right,
                    node.style.width,
                    node.content.0,
                ),
                Axis::Y => (
                    node.style.padding.top + node.style.padding.bottom,
                    node.style.height,
                    node.content.1,
                ),
            };
            let along = main_axis(node.style.direction) == Some(axis);
            let wraps = node.wraps();
            // Baseline row: maximum heights above and below the baseline.
            let by_baseline = axis == Axis::Y && node.style.direction == Direction::Row && !wraps;
            let (mut above, mut below) = (0.0f32, 0.0f32);
            let (mut sum, mut max, mut count) = (0.0f32, 0.0f32, 0u32);
            let (mut min_sum, mut min_max, mut shrink) = (0.0f32, 0.0f32, false);
            let (mut lines, mut line_max, mut line) = (0.0f32, 0.0f32, 0u32);
            let mut child = node.first;
            while child != NONE {
                let c = &self.nodes[child as usize];
                if c.detached() {
                    child = c.next;
                    continue;
                }
                let size = outer(c, axis);
                if c.line != line {
                    lines += line_max + node.style.gaps().1;
                    (line, line_max) = (c.line, 0.0);
                }
                line_max = line_max.max(size);
                if by_baseline && c.style.align_self.unwrap_or(node.style.cross) == Align::Baseline
                {
                    let baseline = self.baseline_of(child) + c.style.margin.top;
                    (above, below) = (above.max(baseline), below.max(size - baseline));
                }
                (sum, max, count) = (sum + size, max.max(size), count + 1);
                let min_w = c.min_w + c.style.margin.left + c.style.margin.right;
                (min_sum, min_max, shrink) =
                    (min_sum + min_w, min_max.max(min_w), shrink || c.shrink);
                child = c.next;
            }
            let gaps = node.style.main_gap() * count.saturating_sub(1) as f32;
            let (inner, min_inner) = match count {
                0 => (
                    content,
                    if node.shrink {
                        node.min_content
                    } else {
                        content
                    },
                ),
                // A clipping container scrolls and ignores content size, except up to a max size.
                _ if (along || node.both_axes)
                    && node.style.clip
                    && limits(&node.style, axis).1.is_infinite() =>
                {
                    (0.0, 0.0)
                }
                // Wrapping: as wide as the widest child, as high as all lines.
                _ if wraps && axis == Axis::X && node.style.columns > 0 => {
                    // Fixed columns: each as wide as the widest cell.
                    let n = node.style.columns as f32;
                    (max * n + node.style.main_gap() * (n - 1.0), min_max)
                }
                _ if wraps && axis == Axis::X && node.style.column_min > 0.0 => {
                    let n = count as f32;
                    (node.style.column_min * n + gaps, min_max)
                }
                _ if wraps && axis == Axis::X => (sum + gaps, min_max),
                _ if wraps => (lines + line_max, 0.0),
                _ if along => (sum + gaps, min_sum + gaps),
                _ => (max.max(above + below), min_max),
            };
            let inner = match (axis, node.pairs) {
                (Axis::X, PairLayout::List { stacked: false }) => {
                    let widths = self.pair_widths(i);
                    widths.label + widths.gap + widths.value
                }
                _ => inner,
            };
            let (min_inner, shrink) = match node.yields {
                true => (0.0, true),
                false => (min_inner, shrink),
            };
            let child_scale = self.child_transform_of(i).map_or(1.0, |t| t.scale);
            let (inner, min_inner) = (inner * child_scale, min_inner * child_scale);
            // Aspect ratio sets the content-sized side from the other.
            let ratio = node.style.aspect_ratio.filter(|r| *r > 0.0 && sizing == Sizing::Fit);
            let fixed = match (sizing, ratio, axis) {
                (Sizing::Fixed(v), ..) => Some(v),
                (_, Some(ratio), Axis::Y) => Some(node.rect.w / ratio),
                (_, Some(ratio), Axis::X) => match node.style.height {
                    Sizing::Fixed(h) => Some(h * ratio),
                    _ => None,
                },
                _ => None,
            };
            let node = &mut self.nodes[i];
            let size = clamp(&node.style, axis, fixed.unwrap_or(inner + pad));
            set(&mut node.rect, axis, size);
            if axis == Axis::X {
                node.min_w = clamp(&node.style, axis, fixed.unwrap_or(min_inner + pad));
                node.shrink = fixed.is_none()
                    && (shrink || (count == 0 && node.shrink) || (wraps && count > 0));
            }
        }
    }

    /// Top-down: percent children take a fraction, growing children share the rest by weight.
    pub(super) fn grow(&mut self, axis: Axis) {
        for i in 0..self.nodes.len() {
            let node = &self.nodes[i];
            if node.first == NONE {
                continue;
            }
            let pad = match axis {
                Axis::X => node.style.padding.left + node.style.padding.right,
                Axis::Y => node.style.padding.top + node.style.padding.bottom,
            };
            let child_scale = self.child_transform_of(i).map_or(1.0, |t| t.scale);
            let transformed = node.child_transform != NONE;
            let inner = (get(node.rect, axis) - pad).max(0.0) / child_scale;
            if axis == Axis::X {
                match node.pairs {
                    PairLayout::List { stacked } => {
                        self.size_pairs(i, inner, stacked);
                        continue;
                    }
                    PairLayout::Row => continue, // The list has sized both slots.
                    PairLayout::None => {}
                }
            }
            let along = main_axis(node.style.direction) == Some(axis);
            let gap = node.style.main_gap();
            let wraps = node.wraps();
            // Own alignment wins. In a stack, `main` is horizontal and `cross` vertical.
            let stacked = node.style.direction == Direction::Stack;
            let (main, cross) = (node.style.main, node.style.cross);
            let aligned = move |c: &Style| match (stacked, axis) {
                (true, Axis::X) => c.justify_self.unwrap_or(main),
                _ => c.align_self.unwrap_or(cross),
            };

            // Size the unweighted children and total their lengths and weights.
            let (mut fixed, mut weight, mut count) = (0.0f32, 0.0f32, 0u32);
            let window = get(self.nodes[0].rect, axis);
            let length = if transformed {
                inner
            } else {
                get(node.rect, axis)
            };
            let mut child = node.first;
            while child != NONE {
                let c = &mut self.nodes[child as usize];
                if c.pin.is_some() {
                    child = c.next;
                    continue;
                }
                if c.style.absolute {
                    let size = absolute_size(c, axis, length);
                    set(&mut c.rect, axis, clamp(&c.style, axis, size));
                    child = c.next;
                    continue;
                }
                if let Some(place) = c.float {
                    // Floats fit content up to the window width; filling ones take the window.
                    let size = match place {
                        Place::Fill => window,
                        _ if axis == Axis::X && c.shrink => {
                            get(c.rect, axis).min(window - 2.0 * FLOAT_GAP).max(c.min_w)
                        }
                        _ => get(c.rect, axis),
                    };
                    set(&mut c.rect, axis, clamp(&c.style, axis, size));
                    child = c.next;
                    continue;
                }
                let sizing = match axis {
                    Axis::X => c.style.width,
                    Axis::Y => c.style.height,
                };
                c.frozen = false;
                let shrinks = axis == Axis::X && c.shrink;
                // Margins take from the room across, and from the space shared along.
                let (before, after) = margins(&c.style, axis);
                let room = inner - before - after;
                match sizing {
                    Sizing::Percent(p) => set(&mut c.rect, axis, clamp(&c.style, axis, inner * p)),
                    Sizing::Grow(_) if !along && !wraps => {
                        set(&mut c.rect, axis, clamp(&c.style, axis, room));
                    }
                    Sizing::Fit if !along && !wraps && aligned(&c.style) == Align::Stretch => {
                        set(&mut c.rect, axis, clamp(&c.style, axis, room));
                    }
                    Sizing::Grow(w) if along && w > 0.0 => weight += w,
                    // Shrinkable content stays within the parent, so text wraps.
                    Sizing::Fit if !along && shrinks => {
                        let w = get(c.rect, axis).min(room).max(c.min_w);
                        set(&mut c.rect, axis, w);
                    }
                    _ => {}
                }
                fixed += before + after;
                if !matches!(sizing, Sizing::Grow(w) if along && w > 0.0) {
                    fixed += get(c.rect, axis);
                }
                count += 1;
                child = c.next;
            }
            if wraps {
                match axis {
                    Axis::X => self.break_lines(i, inner),
                    Axis::Y => self.stretch_lines(i, inner),
                }
                continue;
            }
            if !along {
                continue;
            }
            let gaps = gap * count.saturating_sub(1) as f32;
            if weight > 0.0 {
                self.share(i, axis, inner - fixed - gaps, weight);
            }
            // Horizontal scrollers let content overflow.
            if axis == Axis::X && !self.nodes[i].style.clip {
                self.shrink_overflow(i, inner - gaps);
            }
        }
    }
}
