//! `Element<RichText<K>>` 的段落选项与结果读取：字号、行高、颜色、对齐、选择、截断、换行钳制、宽度以及点击键查询。

use super::*;

impl<K> Element<'_, '_, RichText<K>> {
    /// The font size of every run, in logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.bold("Large");
    ///     t.text(" text");
    /// })
    /// .text_size(20);
    /// # });
    /// ```
    pub fn text_size(self, size: impl Length) -> Self {
        let size = self.ui.ctx.theme.text_size(size);
        self.with(|r| r.size = size)
    }

    /// The theme's small font size.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("PNG and JPG, up to ");
    ///     t.bold("5 MB");
    /// })
    /// .text_sm()
    /// .muted();
    /// # });
    /// ```
    pub fn text_sm(self) -> Self {
        let small = self.ui.ctx.theme.font_size_sm;
        self.with(|r| r.size = small)
    }

    /// The height of each line in logical pixels, with the glyphs centered in it. One line is
    /// this tall, and wrapped text this many times its number of lines.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Run ");
    ///     t.code("cargo test");
    ///     t.text(" before sending the change.");
    /// })
    /// .line_height(22);
    /// # });
    /// ```
    pub fn line_height(self, height: impl Length) -> Self {
        // Grows with the text, so that lines do not overlap.
        let height = height.px() * self.ui.ctx.theme.text_scale;
        self.with(|r| r.line_height = Some(height))
    }

    /// Whether the digits of runs without a setting of their own have one width, so that numbers
    /// line up in columns and keep their place as they change. Fonts without tabular figures
    /// keep their digits.
    /// `false` keeps the font's own digits, also where a container around it gives them one
    /// width.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.bold("3 ");
    ///     t.text("of 12 uploaded");
    /// })
    /// .tabular_nums(true);
    /// # });
    /// ```
    pub fn tabular_nums(self, tabular: bool) -> Self {
        self.with(|r| r.tabular_nums = tabular)
    }

    /// The color of runs without their own.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let danger = ui.theme().danger;
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Could not reach ");
    ///     t.code("api.example.com");
    /// })
    /// .text_color(danger);
    /// # });
    /// ```
    pub fn text_color(self, color: Color) -> Self {
        self.with(|r| r.color = color)
    }

    /// The secondary text color ([`Theme::muted_foreground`](crate::Theme::muted_foreground)) for
    /// runs without their own.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Edited by ");
    ///     t.bold("Ada");
    /// })
    /// .muted();
    /// # });
    /// ```
    pub fn muted(self) -> Self {
        let muted = self.ui.ctx.theme.muted_foreground;
        self.text_color(muted)
    }

    /// The horizontal alignment of each line: start (default), center or end.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Align;
    /// # fui::doctest::show(move |ui| {
    /// ui.column().w(240).children(|ui| {
    ///     ui.rich_text::<()>(|t| {
    ///         t.bold("Centered");
    ///         t.text(" line by line, even when it wraps");
    ///     })
    ///     .w_fill()
    ///     .text_align(Align::Center);
    /// });
    /// # });
    /// ```
    pub fn text_align(self, align: Align) -> Self {
        self.with(|r| r.align = align)
    }

    /// Lets the user select across the runs and copy them as plain text.
    ///
    /// Dragging selects, a double click selects a word and a triple click everything, as in
    /// selectable [text](Ui::text). A press on a link or tag clicks it instead.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Order ");
    ///     t.code("20261118-0042");
    /// })
    /// .selectable();
    /// # });
    /// ```
    pub fn selectable(self) -> Self {
        self.with(|r| r.selectable = true)
    }

    /// One line, shortened with an ellipsis when it does not fit.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().w(160).children(|ui| {
    ///     ui.rich_text::<()>(|t| {
    ///         t.bold("Ada: ");
    ///         t.text("the build is green again, merging now");
    ///     })
    ///     .truncate();
    /// });
    /// # });
    /// ```
    pub fn truncate(self) -> Self {
        self.with(|r| r.wrap = false)
    }

    /// Wraps to at most `lines` lines, the last ending with an ellipsis when the paragraph goes on.
    /// For one line that may shrink to its ellipsis, use [`truncate`](Self::truncate).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().w(200).children(|ui| {
    ///     ui.rich_text::<()>(|t| {
    ///         t.bold("Ada: ");
    ///         t.text("the build is green again, the flaky test is fixed, and I am merging now");
    ///     })
    ///     .line_clamp(2);
    /// });
    /// # });
    /// ```
    pub fn line_clamp(self, lines: u32) -> Self {
        self.with(|r| (r.wrap, r.line_clamp) = (true, Some(lines.max(1))))
    }

    /// The width; a plain length is a fixed width.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Wraps at ");
    ///     t.bold("200");
    ///     t.text(" logical pixels, whatever its container's width.");
    /// })
    /// .w(200);
    /// # });
    /// ```
    pub fn w(self, width: impl Into<Sizing>) -> Self {
        let width = width.into();
        self.with(|r| r.width = width)
    }

    /// Takes the remaining width.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().w_fill().gap(8).children(|ui| {
    ///     ui.rich_text::<()>(|t| {
    ///         t.bold("main");
    ///         t.text(" is 3 commits ahead");
    ///     })
    ///     .w_fill();
    ///     ui.button("Pull");
    /// });
    /// # });
    /// ```
    pub fn w_fill(self) -> Self {
        self.w(Sizing::FILL)
    }

    /// Places the paragraph and returns the key of the link or tag clicked this frame, or
    /// activated with Enter or Space.
    ///
    /// [`clicked`](Element::clicked) tells only whether one was.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut page = 0;
    /// # fui::doctest::show(move |ui| {
    /// let clicked = ui
    ///     .rich_text(|t| {
    ///         t.text("Pages: ");
    ///         t.link("1", 1);
    ///         t.text(", ");
    ///         t.link("2", 2);
    ///     })
    ///     .clicked_key();
    /// if let Some(clicked) = clicked {
    ///     page = clicked;
    /// }
    /// # });
    /// ```
    pub fn clicked_key(mut self) -> Option<K> {
        let key = self.spec().clicked.take();
        let response = self.response();
        key.filter(|_| response.clicked)
    }

    /// Places the paragraph and returns the key of the link or tag clicked with the middle
    /// button this frame, such as one to open in a new tab. A middle click does not take focus.
    /// A trackpad has no middle button: as browsers do, also open in a new tab on a click while
    /// [`Input::command`](crate::Input::command) is held, with [`Self::key_with_response`].
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let opened = ui
    ///     .rich_text(|t| {
    ///         t.text("See ");
    ///         t.link("the plan", "plan.md");
    ///     })
    ///     .middle_clicked_key();
    /// if let Some(path) = opened {
    ///     // Open `path` in a new tab.
    /// #   let _ = path;
    /// }
    /// # });
    /// ```
    pub fn middle_clicked_key(mut self) -> Option<K> {
        let key = self.spec().middle_clicked.take();
        let response = self.response();
        key.filter(|_| response.middle_clicked)
    }

    /// Places the paragraph and returns the key of the link or tag clicked, activated or
    /// middle-clicked this frame, with the paragraph's response. Its
    /// [`clicked`](Response::clicked) tells a click or activation, which comes first, from a
    /// [middle click](Response::middle_clicked).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let (key, response) = ui
    ///     .rich_text(|t| {
    ///         t.text("See ");
    ///         t.link("the plan", "plan.md");
    ///     })
    ///     .key_with_response();
    /// if let Some(path) = key {
    ///     if response.clicked() {
    ///         // Open `path` here.
    ///     } else {
    ///         // Open `path` in a new tab.
    ///     }
    /// #   let _ = path;
    /// }
    /// # });
    /// ```
    pub fn key_with_response(mut self) -> (Option<K>, Response) {
        let spec = self.spec();
        let (clicked, middle) = (spec.clicked.take(), spec.middle_clicked.take());
        let response = self.response();
        let middle = middle.filter(|_| response.middle_clicked);
        (clicked.filter(|_| response.clicked).or(middle), response)
    }
}
