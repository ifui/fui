//! `Ui` 上的列表声明与滚动定位接口：`list`、`scroll_to_row`、`top_row`、`set_top_row`，以及目标行请求与平滑滚动状态。

use super::*;

impl<'a> Ui<'a> {
    /// A virtual list of `count` rows, of one height unless
    /// [`estimated_row_height`](List::estimated_row_height) lets each take its own.
    /// [`List::show`] declares the visible rows.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.list(100_000).row_height(28).fill().show(|ui, row| {
    ///     ui.text(format_args!("Row {}", row + 1));
    /// });
    /// # });
    /// ```
    pub fn list(&mut self, count: usize) -> List<'_, 'a> {
        let height = RowHeight::Fixed(self.ctx.theme.row_height);
        List {
            ui: self,
            count,
            height,
            style: Style::column().w_fill(),
            stick_to_end: false,
            setup: ScrollSetup::default(),
        }
    }

    /// Scrolls the list of `list`, the result of [`List::show`] this or the previous frame, just
    /// enough to show row `row`: to its top if the row is above, to its bottom if below, and to
    /// its top if it is taller than the view.
    ///
    /// Takes effect this frame, and the rows far from the view are still not declared. A row past
    /// the end shows the last row. A row already shown asks for nothing, so calling this every
    /// frame to keep a selected row in view lets the window idle. A list made with
    /// [`scroll_smooth`](List::scroll_smooth) glides there instead.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut jump = Some(90_000);
    /// # fui::doctest::show(move |ui| {
    /// let list = ui.list(100_000).row_height(24).h(240).show(|ui, row| {
    ///     ui.text(format_args!("Row {row}"));
    /// });
    /// if let Some(row) = jump.take() {
    ///     ui.scroll_to_row(&list, row);
    /// }
    /// # });
    /// ```
    pub fn scroll_to_row(&mut self, list: &Response, row: usize) {
        if let Some((state, rows)) = self.laid_rows(list.id)
            && let Some((top, height)) = rows.known(row)
            && reveal(state.offset, state.viewport, top, height) == state.offset
        {
            return;
        }
        self.request_row(list.id, row, Aim::Reveal(None));
    }

    /// Returns the row at the top of the list of `list`, the result of [`List::show`], and how
    /// far that row is scrolled up out of view in logical pixels, as of the last layout;
    /// `(0, 0.0)` for an empty list or one not laid out yet.
    ///
    /// Keep the two, or the row's key and the offset, to open the list at the same place the next
    /// time with [`Self::set_top_row`]. Unlike a scroll offset, they hold in a list with
    /// [estimated heights](List::estimated_row_height).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let feed = ui.list(500).estimated_row_height(48).h(240).show(|ui, row| {
    ///     ui.text(format_args!("Post {}", row + 1));
    /// });
    /// let (row, offset) = ui.top_row(&feed);
    /// # });
    /// ```
    pub fn top_row(&self, list: &Response) -> (usize, f32) {
        let Some((state, rows)) = self.laid_rows(list.id) else {
            return (0, 0.0);
        };
        let offset = state.metrics().offset;
        // A hair past the offset, so that rounding does not name the row before.
        let row = rows.row_at(offset + 0.01);
        (row, (offset - rows.span(row).0).max(0.0))
    }

    /// Scrolls the list of `list`, the result of [`List::show`] this or the previous frame, so
    /// that row `row` is at its top with `offset` logical pixels of it above, as far as the
    /// content allows: to open it where the user left off, or to jump to a row.
    ///
    /// Takes effect this frame and stops a fling, or in a list made with
    /// [`scroll_smooth`](List::scroll_smooth) starts a glide. A row past the end is the last, and
    /// an offset past the row is its height. A list that sticks to its end follows again once
    /// scrolled back there. Asked every frame, it lets the window idle while nothing moves.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut saved = Some((120, 8.0));
    /// # fui::doctest::show(move |ui| {
    /// let feed = ui.list(500).h(240).show(|ui, row| {
    ///     ui.text(format_args!("Post {}", row + 1));
    /// });
    /// // Where the user left off last time.
    /// if let Some((row, offset)) = saved.take() {
    ///     ui.set_top_row(&feed, row, offset);
    /// }
    /// # });
    /// ```
    pub fn set_top_row(&mut self, list: &Response, row: usize, offset: impl Length) {
        let within = offset.px().max(0.0);
        self.ctx.offset_requests.retain(|&(id, _)| id != list.id);
        self.ctx.end_requests.retain(|&id| id != list.id);
        if let Some((state, rows)) = self.laid_rows(list.id)
            && let Some((top, height)) = rows.known(row)
        {
            let to = (top + within.min(height)).min(state.metrics().max_offset());
            if (to - state.offset).abs() < 0.01 {
                self.ctx.rows.row_requests.retain(|r| r.list != list.id);
                return;
            }
        }
        self.request_row(list.id, row, Aim::Top(within));
    }

    /// The scroll state of the list `id` and where its rows are, as last laid out.
    fn laid_rows(&self, id: Id) -> Option<(&ScrollState, Places<'_>)> {
        let state = self.ctx.scroll.get(&id).filter(|state| state.laid_out())?;
        let rows = match self.ctx.lists.get(&id).and_then(|list| list.heights.as_ref()) {
            Some(heights) => Places::Own(heights),
            None if state.row > 0.0 => Places::Even {
                height: state.row,
                count: (state.extent / state.row).round() as usize,
            },
            None => return None,
        };
        Some((state, rows))
    }

    /// Asks for a row; the last request for a list counts.
    fn request_row(&mut self, list: Id, row: usize, aim: Aim) {
        let request = RowRequest { list, row, aim };
        match self.ctx.rows.row_requests.iter_mut().find(|r| r.list == list) {
            // Asked again, it keeps the side it was reached from.
            Some(old)
                if old.row == row && matches!((old.aim, aim), (Aim::Reveal(_), Aim::Reveal(_))) => {
            }
            Some(old) => *old = request,
            None => self.ctx.rows.row_requests.push(request),
        }
        self.ctx.relayout = true;
    }

    /// Takes up the row that the list `id` glides to from a frame before, when nothing asked for
    /// another this frame and nothing but the glide has moved it since. Returns whether it did.
    pub(super) fn resume_goal(&mut self, id: Id, smooth: bool) -> bool {
        let asked = self.ctx.rows.row_requests.iter().any(|r| r.list == id);
        let Some(at) = self.ctx.rows.row_goals.iter().position(|g| g.list() == id) else {
            return false;
        };
        // The goal is set again while the glide goes on.
        let goal = self.ctx.rows.row_goals.swap_remove(at);
        let offset = self.ctx.scroll.get(&id).map_or(0.0, |state| state.offset);
        let here = offset + self.ctx.glide_left(id).unwrap_or(0.0);
        // Asked again, it is a new goal; moved by the wheel or a press, it is no longer one.
        if asked || !smooth || !self.ctx.same_place(here, goal.aimed) {
            return false;
        }
        self.ctx.rows.row_requests.push(goal.request);
        true
    }

    /// Glides the list of `request` toward offset `to`, and keeps the row as its goal while it
    /// does, for rows measured on the way move it. Returns whether to set the offset at once
    /// instead: when it is there already, or has glided as far as it goes, `resumed` from a frame
    /// before.
    pub(super) fn glide_to_row(&mut self, request: RowRequest, to: f32, resumed: bool) -> bool {
        let id = request.list;
        let gliding = self.ctx.glide_left(id).is_some();
        let offset = self.ctx.scroll.get(&id).map_or(0.0, |state| state.offset);
        if !gliding && (resumed || self.ctx.same_place(to, offset)) || !self.ctx.glide_to(id, to) {
            return true;
        }
        self.ctx.rows.row_goals.push(RowGoal { request, aimed: to });
        false
    }

    /// Calls `row` for visible rows only. With `hit`, the list takes the pointer below its rows.
    /// Returns the list's id and the start of the row widgets in `widgets`.
    pub(crate) fn virtual_list(
        &mut self,
        rows: Rows<'_>,
        style: Style,
        setup: ScrollSetup,
        hit: bool,
        row: impl FnMut(&mut Ui<'a>, usize),
    ) -> (Id, usize) {
        let plan = self.plan_rows(rows, setup);
        self.build_rows(plan, style, setup, hit, row)
    }
}
