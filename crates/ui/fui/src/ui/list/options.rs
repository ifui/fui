//! `List` 构建器的外观与行为选项：行高、宽度、填充、边框、圆角、贴底、滚动条、对齐吸附与平滑滚动。

use super::*;

impl<'u, 'a> List<'u, 'a> {
    /// The row height in logical pixels. The default is the theme's row height. Rows hold text,
    /// so the height grows with the window's text size as the theme's heights do. It replaces
    /// [`estimated_row_height`](List::estimated_row_height): the last one set counts.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.list(100).row_height(20).h(200).show(|ui, row| {
    ///     ui.text(row).text_sm();
    /// });
    /// # });
    /// ```
    pub fn row_height(mut self, height: impl Length) -> Self {
        self.height = RowHeight::Fixed(self.ui.ctx.theme.taller(height.px().max(1.0)));
        self
    }

    /// Lets each row be as tall as its content, with text that wraps, as in a chat or a feed.
    /// `height` is what a row is expected to take: rows are measured as they come into view and
    /// count as that tall before, so the scrollbar adjusts a little as it goes.
    ///
    /// The rows in view stay where they are as the heights above them change. To keep them there
    /// when rows are added or removed above, too, give them a [`row_key`](List::row_key). It
    /// replaces [`row_height`](List::row_height), and grows with the text size as that does.
    ///
    /// Scroll offsets count a row not measured yet at the estimate, so one kept from an earlier
    /// run only comes close to the place it was read at; keep that with
    /// [`Ui::top_row`](crate::Ui::top_row) instead.
    ///
    /// # Examples
    ///
    /// ```
    /// # let messages = ["Hi", "The build finished with two warnings and one skipped test."];
    /// # fui::doctest::show(move |ui| {
    /// ui.list(messages.len()).estimated_row_height(48).h(240).stick_to_end().show(|ui, row| {
    ///     ui.text(messages[row]);
    /// });
    /// # });
    /// ```
    pub fn estimated_row_height(mut self, height: impl Length) -> Self {
        self.height = RowHeight::Estimated(self.ui.ctx.theme.taller(height.px().max(1.0)));
        self
    }

    /// The width; a plain length is a fixed width.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.list(100).w(160).h(200).show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn w(mut self, width: impl Into<Sizing>) -> Self {
        self.style = self.style.w(width);
        self
    }

    /// The height; a plain length is a fixed height.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.list(100).h(240).show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn h(mut self, height: impl Into<Sizing>) -> Self {
        self.style = self.style.h(height);
        self
    }

    /// Takes the remaining height.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().fill().children(|ui| {
    ///     ui.heading("Log");
    ///     ui.list(500).h_fill().show(|ui, row| {
    ///         ui.text(row);
    ///     });
    /// });
    /// # });
    /// ```
    pub fn h_fill(mut self) -> Self {
        self.style = self.style.h_fill();
        self
    }

    /// Takes the remaining width and height.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.list(500).fill().show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn fill(mut self) -> Self {
        self.style = self.style.fill();
        self
    }

    /// A 1 logical pixel border in the theme's [`border`](crate::Theme::border) color.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.list(100).h(200).bordered().rounded_md().show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn bordered(mut self) -> Self {
        self.style = self.style.border(1, self.ui.ctx.theme.border);
        self
    }

    /// The theme's control [`radius`](crate::Theme::radius).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.list(100).h(200).bordered().rounded_md().show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn rounded_md(mut self) -> Self {
        self.style = self.style.rounded(self.ui.ctx.theme.radius);
        self
    }

    /// Replaces the list's style with `style`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Style;
    /// # fui::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// let framed = Style::column().w_fill().h(200).border(1, t.border).rounded(t.radius);
    /// ui.list(50).style(framed).show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Keeps the list at its last row while it is there. Rows added at the end stay in view, as
    /// in a chat or a log, until the user scrolls away, and follow again once they scroll back.
    /// The list starts at its end.
    ///
    /// # Examples
    ///
    /// ```
    /// # let messages = vec!["Started", "Waiting for approval"];
    /// # fui::doctest::show(move |ui| {
    /// ui.list(messages.len()).h(240).stick_to_end().show(|ui, row| {
    ///     ui.text(messages[row]);
    /// });
    /// # });
    /// ```
    pub fn stick_to_end(mut self) -> Self {
        self.stick_to_end = true;
        self
    }

    /// Sets when the list's scrollbar shows: by default while the pointer is over it and while
    /// it scrolls.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Scrollbar;
    /// # fui::doctest::show(move |ui| {
    /// ui.list(500).h(240).scrollbar(Scrollbar::Scroll).show(|ui, row| {
    ///     ui.text(format_args!("Row {}", row + 1));
    /// });
    /// # });
    /// ```
    pub fn scrollbar(mut self, show: Scrollbar) -> Self {
        self.setup.show = show;
        self
    }

    /// Keeps a strip of the list for its scrollbar, so that the bar covers no row, and showing
    /// or hiding it moves nothing: for rows with buttons at their far edge.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # fui::doctest::show(move |ui| {
    /// ui.list(50).h(240).scrollbar_gutter().show(|ui, row| {
    ///     ui.row().w_fill().justify_between().children(|ui| {
    ///         ui.text(format_args!("Process {}", row + 1));
    ///         ui.button("Remove").icon(IconName::Close).icon_only().tooltip("Remove");
    ///     });
    /// });
    /// # });
    /// ```
    pub fn scrollbar_gutter(mut self) -> Self {
        self.setup.gutter = true;
        self
    }

    /// Brings the list to rest with a row's start at its start: once the user stops
    /// scrolling it, it glides to the nearest, as a carousel or a paged list does. Scrolling from
    /// code leaves it where it puts it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.list(500).h(240).snap_start().show(|ui, row| {
    ///     ui.text(format_args!("Row {}", row + 1));
    /// });
    /// # });
    /// ```
    pub fn snap_start(mut self) -> Self {
        self.setup.snap = Some(Align::Start);
        self
    }

    /// Brings the list to rest with a row's center at its center: once the user stops
    /// scrolling it, it glides to the nearest, as a carousel or a paged list does. Scrolling from
    /// code leaves it where it puts it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.list(500).h(240).snap_center().show(|ui, row| {
    ///     ui.text(format_args!("Row {}", row + 1));
    /// });
    /// # });
    /// ```
    pub fn snap_center(mut self) -> Self {
        self.setup.snap = Some(Align::Center);
        self
    }

    /// Brings the list to rest with a row's end at its end: once the user stops
    /// scrolling it, it glides to the nearest, as a carousel or a paged list does. Scrolling from
    /// code leaves it where it puts it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.list(500).h(240).snap_end().show(|ui, row| {
    ///     ui.text(format_args!("Row {}", row + 1));
    /// });
    /// # });
    /// ```
    pub fn snap_end(mut self) -> Self {
        self.setup.snap = Some(Align::End);
        self
    }

    /// Makes the list glide to a row that code scrolls it to, with [`Ui::scroll_to_row`] or
    /// [`Ui::set_top_row`], instead of jumping, as `scroll-smooth` does. The wheel, a touch and
    /// the scrollbar still take it at once, and a window whose theme has no motion jumps.
    ///
    /// In a list with [estimated heights](List::estimated_row_height) the glide aims at where the
    /// row is expected, follows it as rows on the way are measured, and ends with the row in
    /// place.
    ///
    /// One list glides at a time, as one wheel does: a list that is scrolled while another glides
    /// jumps.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut jump = Some(90_000);
    /// # fui::doctest::show(move |ui| {
    /// let list = ui.list(100_000).row_height(24).h(240).scroll_smooth().show(|ui, row| {
    ///     ui.text(format_args!("Row {row}"));
    /// });
    /// if let Some(row) = jump.take() {
    ///     ui.scroll_to_row(&list, row);
    /// }
    /// # });
    /// ```
    pub fn scroll_smooth(mut self) -> Self {
        self.setup.smooth = true;
        self
    }

    /// Places the list and returns its interaction result. `row` is called only for the visible
    /// rows, each keyed by its index; see [`row_key`](List::row_key) for rows that move. At any
    /// scroll position only one screen of rows is built, laid out and drawn.
    ///
    /// As with containers, the pointer over a widget in a row counts as over the list. Pass the
    /// result to [`Ui::context_menu`] for a context menu on the list.
    ///
    /// # Examples
    ///
    /// ```
    /// # let names = ["Alpha", "Beta", "Gamma"];
    /// # fui::doctest::show(move |ui| {
    /// let list = ui.list(names.len()).h(120).show(|ui, row| {
    ///     ui.text(names[row]);
    /// });
    /// ui.context_menu(&list).children(|ui| {
    ///     ui.menu_item("Copy all");
    /// });
    /// # });
    /// ```
    pub fn show(self, row: impl FnMut(&mut Ui<'a>, usize)) -> Response {
        self.plan(None).show(row)
    }

    /// Names each row by something that stays with it, such as a message's number, for rows that
    /// come and go. When rows are added or removed above the view, as when older messages load,
    /// the rows in view stay where they are, and what a row holds, such as keyboard focus, stays
    /// with that row.
    ///
    /// A list at its start stays there and shows the rows added before it, as a feed with the
    /// newest first does. With [`stick_to_end`](List::stick_to_end), where those are older
    /// messages, it stays on the rows it shows.
    ///
    /// Keys differ between rows. `key` is called here, not later, so [`KeyedList::show`] may
    /// change the data it reads; for the same reason this comes after the list's other settings.
    /// It reads the keys of the rows to build, and of others only to find the top row again after
    /// it moved.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut todos = vec![(17_u64, false), (18, true)];
    /// # fui::doctest::show(move |ui| {
    /// ui.list(todos.len()).h(240).row_key(|row| todos[row].0).show(|ui, row| {
    ///     ui.checkbox(&mut todos[row].1, "Done");
    /// });
    /// # });
    /// ```
    pub fn row_key<K: Hash>(self, key: impl Fn(usize) -> K) -> KeyedList<'u, 'a> {
        let scope = |list: Id, index| list.with(("key", key(index)));
        self.plan(Some(&scope))
    }

    fn plan(self, key: Option<RowScope<'_>>) -> KeyedList<'u, 'a> {
        let rows = Rows {
            count: self.count,
            height: self.height,
            key,
            stick_to_end: self.stick_to_end,
            sideways: None,
        };
        let plan = self.ui.plan_rows(rows, self.setup);
        KeyedList {
            ui: self.ui,
            plan,
            style: self.style,
            setup: self.setup,
        }
    }
}
