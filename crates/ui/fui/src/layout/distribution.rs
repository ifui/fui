//! 绌洪棿鍒嗛厤锛氭垚瀵瑰昂瀵搞€佷唤棰濄€佹孩鍑烘敹缂┿€佹崲琛屼笌琛岄珮銆?
use super::*;

impl Tree {
    pub(super) fn pair_widths(&self, list: usize) -> PairWidths {
        let mut widths = PairWidths::default();
        for row in self.in_flow(list as u32) {
            let label = &self.nodes[row.first as usize];
            let value = &self.nodes[label.next as usize];
            widths.label = widths.label.max(label.rect.w);
            widths.value = widths.value.max(value.rect.w);
            widths.label_min = widths.label_min.max(label.min_w);
            widths.value_min = widths.value_min.max(value.min_w);
            widths.gap = widths.gap.max(row.style.gaps().0);
        }
        widths
    }

    /// Uses one label width for the whole list, giving the value its minimum before stacking.
    pub(super) fn size_pairs(&mut self, list: usize, inner: f32, stacked: bool) {
        let columns = if stacked {
            None
        } else {
            let widths = self.pair_widths(list);
            let available = inner - widths.gap;
            let label = widths.label.min(available * 0.5).min(available - widths.value_min);
            (label >= widths.label_min).then_some((label, available - label))
        };
        let (direction, align) = if columns.is_some() {
            (Direction::Row, Align::Baseline)
        } else {
            (Direction::Column, Align::Start)
        };
        let mut row = self.nodes[list].first;
        while row != NONE {
            let item = &mut self.nodes[row as usize];
            item.rect.w = inner;
            (item.style.direction, item.style.cross) = (direction, align);
            let label = item.first as usize;
            row = item.next;
            let value = self.nodes[label].next as usize;
            let (label_w, value_w) =
                columns.unwrap_or_else(|| (self.nodes[label].rect.w.min(inner), inner));
            self.nodes[label].rect.w = label_w;
            self.nodes[value].rect.w = value_w;
        }
    }

    /// Distributes `avail` by weight among node `i`'s growing children.
    ///
    /// Minimum wins over maximum. A round freezes only the children below
    /// minimum if the total violation is positive, else only those above maximum. Freezing both
    /// at once would lose the space freed by the latter.
    pub(super) fn share(&mut self, i: usize, axis: Axis, mut avail: f32, mut weight: f32) {
        let floor = |c: &Node| {
            if axis == Axis::X && c.shrink {
                c.min_w
            } else {
                get(c.rect, axis)
            }
        };
        let bounded = |c: &Node, target: f32| target.min(limits(&c.style, axis).1).max(floor(c));
        while weight > 0.0 {
            let share = avail / weight;
            let mut excess = 0.0f32;
            let mut child = self.nodes[i].first;
            while child != NONE {
                let c = &self.nodes[child as usize];
                if let Some(w) = grower(c, axis) {
                    excess += bounded(c, share * w) - share * w;
                }
                child = c.next;
            }
            // Space that is not a number can never be shared out: without this, forever.
            if excess == 0.0 || !excess.is_finite() {
                break;
            }
            let mut child = self.nodes[i].first;
            while child != NONE {
                let c = &mut self.nodes[child as usize];
                if let Some(w) = grower(c, axis) {
                    let size = bounded(c, share * w);
                    let violation = size - share * w;
                    if (excess > 0.0 && violation > 0.0) || (excess < 0.0 && violation < 0.0) {
                        c.frozen = true;
                        set(&mut c.rect, axis, size);
                        (avail, weight) = (avail - size, weight - w);
                    }
                }
                child = c.next;
            }
        }
        if weight <= 0.0 {
            return;
        }
        let share = avail.max(0.0) / weight;
        let mut child = self.nodes[i].first;
        while child != NONE {
            let c = &mut self.nodes[child as usize];
            if let Some(w) = grower(c, axis) {
                set(&mut c.rect, axis, clamp(&c.style, axis, share * w));
            }
            child = c.next;
        }
    }

    /// Narrows shrinkable content-width children to fit `avail`, down to their minimum.
    ///
    /// Lower [`Style::layout_priority`] goes first; within a level, in proportion to slack.
    pub(super) fn shrink_overflow(&mut self, i: usize, avail: f32) {
        let shrinkable = |c: &Node| c.shrink && c.style.width == Sizing::Fit && !c.detached();
        let mut used = 0.0f32;
        let mut child = self.nodes[i].first;
        while child != NONE {
            let c = &self.nodes[child as usize];
            if !c.detached() {
                used += outer(c, Axis::X);
            }
            child = c.next;
        }
        let mut over = used - avail;
        let mut done = f32::NEG_INFINITY;
        while over > 0.0 {
            let (mut level, mut slack) = (f32::INFINITY, 0.0f32);
            let mut child = self.nodes[i].first;
            while child != NONE {
                let c = &self.nodes[child as usize];
                let priority = c.style.layout_priority;
                if shrinkable(c) && priority > done {
                    let room = (c.rect.w - c.min_w).max(0.0);
                    if priority < level {
                        (level, slack) = (priority, room);
                    } else if priority == level {
                        slack += room;
                    }
                }
                child = c.next;
            }
            if level.is_infinite() {
                return;
            }
            done = level;
            if slack <= 0.0 {
                continue;
            }
            let k = (over / slack).min(1.0);
            let mut child = self.nodes[i].first;
            while child != NONE {
                let c = &mut self.nodes[child as usize];
                if shrinkable(c) && c.style.layout_priority == level {
                    c.rect.w -= (c.rect.w - c.min_w).max(0.0) * k;
                }
                child = c.next;
            }
            over -= slack * k;
        }
    }

    /// Breaks node `i`'s children into lines and sizes widths within `inner`.
    ///
    /// Grid columns are equal, fixed in number or as many as fit. Otherwise children keep width
    /// and growing ones share each line's free space.
    pub(super) fn break_lines(&mut self, i: usize, inner: f32) {
        let style = self.nodes[i].style;
        let gap = style.gaps().0;
        if style.column_min > 0.0 || style.columns > 0 {
            let columns = match style.columns {
                0 => (((inner + gap) / (style.column_min + gap)).floor() as u32).max(1),
                fixed => fixed,
            };
            let avail = (inner - gap * (columns - 1) as f32).max(0.0);
            let col_weights = self.nodes[i].col_weights;
            let unit = avail / self.weight_sum(col_weights, 0..columns);
            // Wrap when the remaining columns are too few.
            let (mut child, mut column, mut line) = (self.nodes[i].first, 0, 0);
            while child != NONE {
                if !self.nodes[child as usize].detached() {
                    let span = self.nodes[child as usize].style.col_span.clamp(1, columns);
                    if column + span > columns {
                        (column, line) = (0, line + 1);
                    }
                    let spanned = unit * self.weight_sum(col_weights, column..column + span)
                        + gap * (span - 1) as f32;
                    let c = &mut self.nodes[child as usize];
                    let (left, right) = margins(&c.style, Axis::X);
                    (c.rect.w, c.line) = (clamp(&c.style, Axis::X, spanned - left - right), line);
                    column += span;
                }
                child = self.nodes[child as usize].next;
            }
            return;
        }
        let (mut start, mut used, mut weight, mut line) = (NONE, 0.0f32, 0.0f32, 0u32);
        let mut child = self.nodes[i].first;
        while child != NONE {
            let c = &mut self.nodes[child as usize];
            let next = c.next;
            if c.breaks {
                // The line so far is complete; where none has begun, there is nothing to end.
                self.share_line(start, child, inner - used, weight);
                (start, used, weight, line) = (NONE, 0.0, 0.0, line + 1);
                child = next;
                continue;
            }
            if c.detached() {
                child = next;
                continue;
            }
            let (left, right) = margins(&c.style, Axis::X);
            if c.shrink {
                c.rect.w = c.rect.w.min(inner - left - right).max(c.min_w);
            }
            let w = c.rect.w + left + right;
            if start != NONE && used + gap + w > inner + 0.5 {
                self.share_line(start, child, inner - used, weight);
                (start, used, weight, line) = (NONE, 0.0, 0.0, line + 1);
            }
            let c = &mut self.nodes[child as usize];
            c.line = line;
            if let Sizing::Grow(g) = c.style.width {
                weight += g;
            }
            used += if start == NONE { w } else { gap + w };
            if start == NONE {
                start = child;
            }
            child = next;
        }
        if start != NONE {
            self.share_line(start, NONE, inner - used, weight);
        }
    }

    /// Shares `free` among growing children in `start..end`.
    pub(super) fn share_line(&mut self, start: u32, end: u32, free: f32, weight: f32) {
        if weight <= 0.0 || free <= 0.0 {
            return;
        }
        let mut child = start;
        while child != end && child != NONE {
            let c = &mut self.nodes[child as usize];
            if let Sizing::Grow(g) = c.style.width
                && !c.detached()
            {
                c.rect.w = clamp(&c.style, Axis::X, c.rect.w + free * g / weight);
            }
            child = c.next;
        }
    }

    /// Returns `(weights_range, height_per_unit)` when grid `i` distributes `inner` height across
    /// rows by [`Node::row_weights`], or `None` when rows stay content-sized.
    pub(super) fn row_unit(&self, i: usize, inner: f32) -> Option<((u32, u32), f32)> {
        let node = &self.nodes[i];
        let weights = node.row_weights;
        if weights.1 == 0 || (node.style.column_min <= 0.0 && node.style.columns == 0) {
            return None;
        }
        let gap_y = node.style.gaps().1;
        let (mut line_count, mut natural) = (0u32, 0.0f32);
        let mut start = node.first;
        while start != NONE {
            let (end, _, height, count) = self.line_from(start);
            if count > 0 {
                if line_count > 0 {
                    natural += gap_y;
                }
                natural += height;
                line_count += 1;
            }
            start = end;
        }
        if line_count == 0 || (node.style.height == Sizing::Fit && inner <= natural + 0.5) {
            return None;
        }
        let avail = (inner - gap_y * (line_count - 1) as f32).max(0.0);
        Some((weights, avail / self.weight_sum(weights, 0..line_count)))
    }

    pub(super) fn row_height(
        &self,
        unit: Option<((u32, u32), f32)>,
        row: u32,
        natural: f32,
    ) -> f32 {
        match unit {
            Some((weights, per_unit)) => natural.max(per_unit * self.grid_weight(weights, row)),
            None => natural,
        }
    }

    pub(super) fn stretch_lines(&mut self, i: usize, inner: f32) {
        let cross = self.nodes[i].style.cross;
        let unit = self.row_unit(i, inner);
        let default_cross = if unit.is_some() && cross == Align::Start {
            Align::Stretch
        } else {
            cross
        };
        let mut row = 0u32;
        let mut start = self.nodes[i].first;
        while start != NONE {
            let (end, _, mut height, count) = self.line_from(start);
            if count > 0 {
                height = self.row_height(unit, row, height);
                row += 1;
            }
            let mut child = start;
            while child != end {
                let c = &mut self.nodes[child as usize];
                let stretched = match c.style.height {
                    Sizing::Grow(_) => true,
                    Sizing::Fit => c.style.align_self.unwrap_or(default_cross) == Align::Stretch,
                    _ => false,
                };
                if stretched && !c.detached() {
                    let (top, bottom) = margins(&c.style, Axis::Y);
                    c.rect.h = clamp(&c.style, Axis::Y, height - top - bottom);
                }
                child = c.next;
            }
            start = end;
        }
    }

    /// Measures the line starting at `start`.
    ///
    /// Returns the next line's first child (or [`NONE`]), width with gaps, height and child count.
    pub(super) fn line_from(&self, start: u32) -> (u32, f32, f32, u32) {
        let (gap, _) = self.nodes[self.nodes[start as usize].parent as usize].style.gaps();
        let (mut width, mut height, mut line, mut count) = (0.0f32, 0.0f32, None, 0u32);
        let mut child = start;
        while child != NONE {
            let c = &self.nodes[child as usize];
            if !c.detached() {
                match line {
                    None => line = Some(c.line),
                    Some(l) if l != c.line => break,
                    Some(_) => width += gap,
                }
                (width, height) = (width + outer(c, Axis::X), height.max(outer(c, Axis::Y)));
                count += 1;
            }
            child = c.next;
        }
        (child, width, height, count)
    }
}
