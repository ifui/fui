//! 虚拟列表的规划与构建：根据高度模型和滚动状态确定要构建的行范围，再打开容器、嵌套各行并放置滚动条。

use super::*;

impl<'a> Ui<'a> {
    /// Settles which rows of the next list to build, and reads their keys, so that what `key`
    /// borrows is free again when the rows are declared.
    pub(super) fn plan_rows(&mut self, rows: Rows<'_>, setup: ScrollSetup) -> Planned {
        let Rows {
            count,
            height,
            key,
            stick_to_end,
            sideways,
        } = rows;
        let id = match sideways {
            Some((id, _)) => id,
            None => self.next_id(Kind::List),
        };
        if let Some(snap) = setup.snap {
            self.ctx.snaps.push((id, snap));
        }
        let fallback = self.renderer.logical_size().1;
        if stick_to_end {
            self.ctx.sticky.push(id);
        }
        let fixed = matches!(height, RowHeight::Fixed(_));
        // The height of every row, or the one expected of a row not measured.
        let (RowHeight::Fixed(each) | RowHeight::Estimated(each)) = height;
        // Dropped if the list no longer needs it.
        let previous = self.ctx.lists.remove(&id);
        let mut kept = (!fixed || key.is_some()).then(|| previous.unwrap_or_default());
        if let Some(list) = &mut kept {
            // At its start, a list stays there and shows what is added before; one that sticks to
            // its end takes that for history and keeps its place.
            let at_start = (self.ctx.scroll.get(&id)).is_none_or(|state| state.offset <= 0.5);
            let follow = key.filter(|_| stick_to_end || !at_start);
            let moved = list.update(count, height, follow.map(|key| (id, key)));
            if let Some(state) = self.ctx.scroll.get_mut(&id) {
                state.shift(moved);
            }
        }
        let even = Places::Even {
            height: each,
            count,
        };
        let places = kept.as_ref().map_or(even, ListRows::places);

        let smooth = setup.smooth && self.ctx.theme.motion_enabled(MotionEffect::Scroll);
        let resumed = self.resume_goal(id, smooth);
        let mut target = None;
        if let Some(at) = self.ctx.rows.row_requests.iter().position(|r| r.list == id) {
            let RowRequest { row, aim, .. } = self.ctx.rows.row_requests[at];
            let index = row.min(count.saturating_sub(1));
            let state = self.ctx.scroll.entry(id).or_default();
            let viewport = if state.viewport > 0.0 {
                state.viewport
            } else {
                fallback
            };
            let (top, tall) = places.span(index);
            let offset = match aim {
                Aim::Reveal(side) => {
                    let from = side.unwrap_or(state.offset);
                    let offset = reveal(from, viewport, top, tall);
                    if offset != from {
                        let side = f32::INFINITY.copysign(from - offset);
                        self.ctx.rows.row_requests[at].aim = Aim::Reveal(Some(side));
                    }
                    offset
                }
                Aim::Top(within) => {
                    let offset = top + within.min(tall);
                    // With the rows from it to the end measured, it stops at the end here, or
                    // each pass would move it past and the layout back.
                    if places.measured_from(index) {
                        offset.min((places.total() - state.viewport).max(0.0))
                    } else {
                        offset
                    }
                }
            };
            let request = self.ctx.rows.row_requests[at];
            // Rows not measured are only estimated, so those lists look again each pass.
            if fixed {
                self.ctx.rows.row_requests.swap_remove(at);
            }
            // A glide goes there instead of jumping, and the row is held only once it is there.
            if !smooth || self.glide_to_row(request, offset, resumed) {
                let state = self.ctx.scroll.entry(id).or_default();
                // A fling or wheel glide would carry it off.
                if offset != state.offset {
                    state.offset = offset;
                    self.ctx.stop_scrolling(id);
                }
                target = (count > 0).then_some(index);
            }
        }
        self.ctx.scroll.entry(id).or_default().row = if fixed { each } else { 0.0 };
        let state = self.scroll_state(id, self.has_corner(id));
        let (offset, viewport) = (state.offset, state.viewport);
        let viewport = if viewport > 0.0 { viewport } else { fallback };
        let (built, above, below) = match places {
            Places::Own(heights) => {
                // What stays put: the row asked for, else the end if there, else the top row.
                let rest = target.unwrap_or_else(|| {
                    if offset > 0.0 && offset >= heights.total() - viewport - 1.0 {
                        count
                    } else {
                        kept.as_ref().map_or(0, |list| list.top)
                    }
                });
                let built = heights.window(offset, viewport, rest);
                let above = heights.offset_of(built.start);
                let below = heights.total() - heights.offset_of(built.end);
                (built, above, below.max(0.0))
            }
            Places::Even { .. } => {
                // Negative values and NaN become 0.
                let first = ((offset / each).floor() as usize).min(count);
                let last = (((offset + viewport) / each).ceil() as usize + 1).min(count);
                (
                    first..last,
                    first as f32 * each,
                    (count - last) as f32 * each,
                )
            }
        };
        let top = places.row_at(offset);
        if let Some(mut list) = kept {
            list.held = match target {
                Some(row) => row,
                None if built.contains(&list.top) && list.places().known(list.top).is_some() => {
                    list.top
                }
                None => top,
            };
            list.top = top;
            list.key = (key.filter(|_| count > 0)).map(|key| key(id, top));
            list.built = built.clone();
            list.seen = self.ctx.frames;
            self.ctx.lists.insert(id, list);
        }
        let scopes = key.map(|key| {
            let first = self.ctx.row_scopes.len();
            for index in built.clone() {
                let scope = key(id, index);
                self.ctx.check_key(scope);
                self.ctx.row_scopes.push(scope);
            }
            first
        });
        Planned {
            id,
            state,
            offset,
            built,
            above,
            below,
            fixed: fixed.then_some(each),
            scopes,
            width: sideways.map(|(_, width)| width),
        }
    }

    pub(super) fn build_rows(
        &mut self,
        plan: Planned,
        style: Style,
        setup: ScrollSetup,
        hit: bool,
        mut row: impl FnMut(&mut Ui<'a>, usize),
    ) -> (Id, usize) {
        let Planned {
            id,
            state,
            offset,
            built,
            above,
            below,
            fixed,
            scopes,
            width,
        } = plan;
        let corner = self.has_corner(id);
        let x = width.map(|_| self.scroll_state(across(id), corner));
        let node = self.open(
            Style {
                clip: true,
                gap: 0.0,
                ..setup.make_room(style, true, x.is_some_and(|x| x.overflows()))
            },
            Content::Box,
        );
        let scale = self.effective_scale();
        let scroll_x = x.map_or(0, |x| scroll_px(x.offset, scale));
        self.ctx.tree.nodes[node as usize].scroll = (scroll_x, scroll_px(offset, scale));
        self.ctx.scrollers.push((id, node, false));
        if x.is_some() {
            self.pan(node);
            self.ctx.scrollers.push((across(id), node, true));
        }
        if hit {
            self.ctx.widgets.push((id, node));
        }
        let widgets = self.ctx.widgets.len();
        // As wide as the rows, so that there is as far to scroll across with none built.
        let wide = width.map_or(Style::default(), |width| Style::default().w(width));
        self.leaf(wide.h(above), (0.0, 0.0), Content::Box);
        let single_line = std::mem::replace(&mut self.single_line, fixed.is_some());
        let row_style = Style::row().w_fill().min_w(width.unwrap_or(0.0));
        let row_style = fixed.map_or(row_style, |height| row_style.h(height));
        for (n, index) in built.enumerate() {
            self.open(row_style, Content::Box);
            let scope = match scopes {
                Some(first) => self.ctx.row_scopes[first + n],
                None => id.with(index),
            };
            self.nested(scope, |ui| row(ui, index));
            self.ctx.tree.close();
        }
        self.single_line = single_line;
        self.leaf(Style::default().h(below), (0.0, 0.0), Content::Box);
        self.scrollbar(id, state, corner, setup.show);
        if let Some(x) = x {
            self.scrollbar(across(id), x, corner, setup.show);
        }
        self.ctx.tree.close();
        (id, widgets)
    }
}
