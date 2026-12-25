//! 滚动状态查询与编程式滚动：偏移、度量、视口、滚动到末尾，以及滚动条边缘判定。

use super::*;

impl<'a> Ui<'a> {
    /// Returns whether the scroll area or list of `area` shows the end of its content, or all of
    /// it, as of the last layout: for example to offer a way to the newest messages when the
    /// user has scrolled away from them. An area not laid out yet is at its end.
    ///
    /// `area` is the result of [`List::show`](crate::List::show) or, for a scroll area, of
    /// [`Container::children_with_response`](crate::Container::children_with_response).
    ///
    /// # Examples
    ///
    /// ```
    /// # let messages = vec!["Started", "Waiting for approval"];
    /// # fui::doctest::show(move |ui| {
    /// let list = ui.list(messages.len()).h(240).stick_to_end().show(|ui, row| {
    ///     ui.text(messages[row]);
    /// });
    /// if !ui.is_scrolled_to_end(&list) && ui.button("Newest").clicked() {
    ///     ui.scroll_to_end(&list);
    /// }
    /// # });
    /// ```
    ///
    /// To load more as the user reaches the end, ask this every frame rather than waiting for an
    /// event: while the end shows and nothing is on its way, start loading. A page too short to
    /// fill the area leaves the end in view, and is followed by another.
    ///
    /// ```
    /// # let mut posts = vec!["First"];
    /// # let mut loading = false;
    /// # fui::doctest::show(move |ui| {
    /// let feed = ui.list(posts.len()).h(240).show(|ui, row| {
    ///     ui.text(posts[row]);
    /// });
    /// if ui.is_scrolled_to_end(&feed) && !loading {
    ///     loading = true;
    ///     // Fetch the next page; set `loading` to false when it arrives.
    /// }
    /// # });
    /// ```
    pub fn is_scrolled_to_end(&self, area: &Response) -> bool {
        self.ctx.scroll.get(&area.id).is_none_or(ScrollState::at_end)
    }

    /// Scrolls the scroll area or list of `area` to the end of its content, including content
    /// added this frame. Takes effect this frame. An area that sticks to its end follows again
    /// from there.
    ///
    /// `area` is the result of [`List::show`](crate::List::show) or, for a scroll area, of
    /// [`Container::children_with_response`](crate::Container::children_with_response), this or
    /// the previous frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut jump = true;
    /// # fui::doctest::show(move |ui| {
    /// let (_, log) = ui.scroll().w_fill().h(160).children_with_response(|ui| {
    ///     for n in 1..=50 {
    ///         ui.text(format_args!("Line {n}"));
    ///     }
    /// });
    /// if std::mem::take(&mut jump) {
    ///     ui.scroll_to_end(&log);
    /// }
    /// # });
    /// ```
    pub fn scroll_to_end(&mut self, area: &Response) {
        self.ctx.offset_requests.retain(|&(id, _)| id != area.id);
        // The layout of this pass takes it, and lays out again only if it moves.
        if !self.ctx.end_requests.contains(&area.id) {
            self.ctx.end_requests.push(area.id);
        }
    }

    /// Returns how far the scroll area, list, table or text input of `area` is scrolled from its
    /// start, in logical pixels along its axis (down for an area scrolling
    /// [both ways](crate::Container::both_axes)), as of the last layout; 0 for an area not laid out
    /// yet. Keep it to open the area at the same place the next time with
    /// [`Self::set_scroll_offset`]; for a list, [`Self::top_row`] keeps the place by its row.
    ///
    /// `area` is the result of [`List::show`](crate::List::show), of
    /// [`Container::children_with_response`](crate::Container::children_with_response) for a
    /// scroll area, of a table or of a text input.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let feed = ui.list(500).h(240).show(|ui, row| {
    ///     ui.text(format_args!("Post {}", row + 1));
    /// });
    /// if ui.scroll_offset(&feed) > 0.0 && ui.button("Back to top").clicked() {
    ///     ui.set_scroll_offset(&feed, 0);
    /// }
    /// # });
    /// ```
    pub fn scroll_offset(&self, area: &Response) -> f32 {
        self.offset_of(area.id)
    }

    /// Returns how far a table, a multiline input whose lines are
    /// [not wrapped](crate::Element::no_wrap), or a scroll area that scrolls
    /// [both ways](crate::Container::both_axes), is scrolled from its left, in logical pixels, as
    /// of the last layout; 0 for another area or one not laid out yet. [`Self::scroll_offset`]
    /// gives how far it is scrolled down.
    ///
    /// `area` is the result of
    /// [`Container::children_with_response`](crate::Container::children_with_response) or of a
    /// table.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let (_, sheet) = ui.scroll().both_axes().w_fill().h(160).children_with_response(|ui| {
    ///     for n in 1..=50 {
    ///         ui.text(format_args!("Row {n}")).w(800);
    ///     }
    /// });
    /// let (x, y) = (ui.scroll_offset_x(&sheet), ui.scroll_offset(&sheet));
    /// if (x, y) != (0.0, 0.0) && ui.button("Back to the top left").clicked() {
    ///     ui.set_scroll_offset_x(&sheet, 0);
    ///     ui.set_scroll_offset(&sheet, 0);
    /// }
    /// # });
    /// ```
    pub fn scroll_offset_x(&self, area: &Response) -> f32 {
        self.offset_of(across(area.id))
    }

    /// Returns how far the scroll area, list, table or text input of `area` is scrolled along its
    /// axis (down for an area scrolling [both ways](crate::Container::both_axes)), how much of its
    /// content shows and how long the content is, as of the last layout; `None` before it is
    /// laid out.
    ///
    /// `area` is the result of [`List::show`](crate::List::show), of
    /// [`Container::children_with_response`](crate::Container::children_with_response) for a
    /// scroll area, of a table or of a text input.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let feed = ui.list(500).h(240).show(|ui, row| {
    ///     ui.text(format_args!("Post {}", row + 1));
    /// });
    /// // Near the end: time to load more.
    /// let near_end = ui.scroll_metrics(&feed).is_some_and(|m| m.max_offset() - m.offset < 400.0);
    /// # });
    /// ```
    pub fn scroll_metrics(&self, area: &Response) -> Option<ScrollMetrics> {
        self.metrics_of(area.id)
    }

    /// Returns the scroll area's clipped viewport in window logical pixels, as of the latest layout.
    /// Includes padding inside the clip, but does not account for overlapping widgets. Pass the
    /// response of a scroll container, list, table, or scrollable text input. Returns `None` before
    /// the first layout or for a response that does not identify a scroll area.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let (_, area) = ui.scroll().h(120).children_with_response(|ui| {
    ///     for n in 0..20 {
    ///         ui.text(format_args!("Row {n}"));
    ///     }
    /// });
    /// let _viewport = ui.scroll_viewport(&area);
    /// # });
    /// ```
    pub fn scroll_viewport(&mut self, area: &Response) -> Option<Rect> {
        self.read_scroll_viewport(area.id, area.id)
    }

    pub(super) fn read_scroll_viewport(&mut self, id: Id, owner: Id) -> Option<Rect> {
        if self.inert {
            return None;
        }
        let state = match self.ctx.scroll.get_mut(&id) {
            Some(state) => state,
            None if self.ctx.scrollers.iter().any(|&(area, _, _)| area == id) => {
                self.ctx.scroll.entry(id).or_default()
            }
            None => return None,
        };
        state.viewport_query = Some(owner);
        state.viewport_for(id, owner)
    }

    /// Returns what [`Self::scroll_metrics`] does across, for a scroll area that scrolls
    /// [both ways](crate::Container::both_axes); `None` for another area.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let (_, sheet) = ui.scroll().both_axes().w_fill().h(160).children_with_response(|ui| {
    ///     for n in 1..=50 {
    ///         ui.text(format_args!("Row {n}")).w(800);
    ///     }
    /// });
    /// let across = ui.scroll_metrics_x(&sheet).map_or(0.0, |m| m.progress());
    /// # });
    /// ```
    pub fn scroll_metrics_x(&self, area: &Response) -> Option<ScrollMetrics> {
        self.metrics_of(across(area.id))
    }

    pub(super) fn metrics_of(&self, id: Id) -> Option<ScrollMetrics> {
        let state = self.ctx.scroll.get(&id).filter(|s| s.laid_out())?;
        Some(state.metrics())
    }

    pub(super) fn offset_of(&self, id: Id) -> f32 {
        self.ctx.scroll.get(&id).map_or(0.0, |s| s.metrics().offset)
    }

    /// Scrolls the scroll area, list, table or text input of `area` to `offset` logical pixels
    /// from its start along its axis (down for an area scrolling
    /// [both ways](crate::Container::both_axes)), as far as its content allows. Takes effect this
    /// frame, and stops a fling. An area that sticks to its end follows again once scrolled back
    /// there. Asked every frame, as to keep two areas in step, it lets the window idle while
    /// nothing moves.
    ///
    /// `area` is the result of [`List::show`](crate::List::show), of
    /// [`Container::children_with_response`](crate::Container::children_with_response) for a
    /// scroll area, of a table or of a text input, this or the previous frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut saved = Some(480.0);
    /// # fui::doctest::show(move |ui| {
    /// let (_, notes) = ui.scroll().w_fill().h(160).children_with_response(|ui| {
    ///     for n in 1..=50 {
    ///         ui.text(format_args!("Note {n}"));
    ///     }
    /// });
    /// // Where the user left off last time.
    /// if let Some(offset) = saved.take() {
    ///     ui.set_scroll_offset(&notes, offset);
    /// }
    /// # });
    /// ```
    pub fn set_scroll_offset(&mut self, area: &Response, offset: impl Length) {
        self.request_offset(area.id, offset.px());
    }

    /// Scrolls a table, or a scroll area that scrolls
    /// [both ways](crate::Container::both_axes), to `offset` logical pixels from its left, as far
    /// as its content allows, as [`Self::set_scroll_offset`] does down. Other areas ignore it.
    ///
    /// `area` is the result of
    /// [`Container::children_with_response`](crate::Container::children_with_response) or of a
    /// table, this or the previous frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut saved = Some((320.0, 480.0));
    /// # fui::doctest::show(move |ui| {
    /// let (_, sheet) = ui.scroll().both_axes().w_fill().h(160).children_with_response(|ui| {
    ///     for n in 1..=50 {
    ///         ui.text(format_args!("Row {n}")).w(800);
    ///     }
    /// });
    /// // Where the user left off last time.
    /// if let Some((x, y)) = saved.take() {
    ///     ui.set_scroll_offset_x(&sheet, x);
    ///     ui.set_scroll_offset(&sheet, y);
    /// }
    /// # });
    /// ```
    pub fn set_scroll_offset_x(&mut self, area: &Response, offset: impl Length) {
        self.request_offset(across(area.id), offset.px());
    }

    pub(super) fn request_offset(&mut self, id: Id, offset: f32) {
        let requests = &mut self.ctx.offset_requests;
        requests.retain(|&(other, _)| other != id);
        requests.push((id, offset.max(0.0)));
        self.ctx.end_requests.retain(|&other| other != id);
    }
}

impl Context {
    /// Whether the pointer is in the strip along the edge of the scroll area `id` where its bar
    /// is, at its widest.
    pub(crate) fn on_scrollbar_edge(&self, id: Id) -> bool {
        let area = self.scroll.get(&id).filter(|state| state.overflows());
        area.zip(self.input.pointer).is_some_and(|(state, pointer)| {
            let (x, y) = state.transform.inverse_point(pointer);
            match state.horizontal {
                true => y >= state.frame.bottom() - GUTTER && x >= state.frame.x,
                // Not over a header above the area.
                false => x >= state.frame.right() - GUTTER && y >= state.frame.y,
            }
        })
    }
}
