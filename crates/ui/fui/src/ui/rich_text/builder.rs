//! `Ui::rich_text` 入口与段落声明器 `RichTextUi`：追加文本、链接和标签片段，并记录本帧点击与悬停。

use super::*;

impl<'a> Ui<'a> {
    /// A paragraph made of runs that each have their own style: bold, italic, inline code,
    /// colors, links and tags, declared in order by `build`. It wraps to its container's width
    /// in the inherited color and size, as [`text`](Ui::text) does.
    ///
    /// Links and tags take a key of any type `K`. They are reached with Tab and activated with
    /// Enter or Space, like buttons; [`clicked_key`](Element::clicked_key) returns the key of the
    /// one clicked, and [`middle_clicked_key`](Element::middle_clicked_key) that of one clicked
    /// with the middle button. A paragraph without them still names `K`, such as
    /// `rich_text::<()>`.
    ///
    /// All runs share the paragraph's size, so every line is as tall as the others.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[derive(Clone, Copy, PartialEq)]
    /// # enum Target { Plan, User(u32) }
    /// # let mut shown = None;
    /// # fui::doctest::show(move |ui| {
    /// let clicked = ui
    ///     .rich_text(|t| {
    ///         t.text("Assigned to ");
    ///         t.tag("@alice", Target::User(7));
    ///         t.text(". See ");
    ///         t.link("the plan", Target::Plan);
    ///         t.text(" and run ");
    ///         t.code("cargo test");
    ///         t.text(" ");
    ///         t.bold("now").italic();
    ///     })
    ///     .clicked_key();
    /// if clicked.is_some() {
    ///     shown = clicked;
    /// }
    /// # });
    /// ```
    pub fn rich_text<K>(
        &mut self,
        build: impl FnOnce(&mut RichTextUi<'_, 'a, K>),
    ) -> Element<'_, 'a, RichText<K>> {
        let id = self.next_id(Kind::Text);
        let theme = &self.ctx.theme;
        let size = self.text_size.unwrap_or(theme.font_size);
        let color = self.text_color.unwrap_or(theme.foreground);
        let wrap = !self.single_line;
        let (text, runs) = (self.ctx.strings.len() as u32, self.ctx.runs.len() as u32);
        let links = self.ctx.links.len();
        let mut t = RichTextUi {
            ui: self,
            id,
            links,
            clicked: None,
            any_clicked: false,
            middle_clicked: None,
            any_middle_clicked: false,
            hovered: false,
        };
        build(&mut t);
        let (clicked, any_clicked, hovered) = (t.clicked, t.any_clicked, t.hovered);
        let (middle_clicked, any_middle_clicked) = (t.middle_clicked, t.any_middle_clicked);
        let rich = RichText {
            id,
            text: text..self.ctx.strings.len() as u32,
            runs: runs..self.ctx.runs.len() as u32,
            links: links as u32..self.ctx.links.len() as u32,
            clicked,
            any_clicked,
            middle_clicked,
            any_middle_clicked,
            hovered,
            size,
            color,
            line_height: self.line_height,
            tabular_nums: self.tabular_nums,
            font: self.font,
            align: Align::Start,
            wrap,
            line_clamp: None,
            width: Sizing::Fit,
            selectable: false,
        };
        Element::new(self, rich)
    }
}

impl<K> RichTextUi<'_, '_, K> {
    fn push(&mut self, text: impl Display, kind: RunKind) -> &mut Run {
        let text = self.ui.push_text(text);
        let runs = &mut self.ui.ctx.runs;
        runs.push(Run::new((text.start, text.end), kind));
        let last = runs.len() - 1;
        &mut runs[last]
    }

    fn run(&mut self, text: impl Display, kind: RunKind) -> TextRun<'_> {
        let muted = self.ui.ctx.theme.muted_foreground;
        let run = self.push(text, kind);
        TextRun { run, muted }
    }

    /// A link or tag: it takes focus, and reports `key` when clicked or middle-clicked.
    fn interactive(&mut self, text: impl Display, key: K, kind: RunKind) -> TextRun<'_> {
        let ui = &mut *self.ui;
        let index = ui.ctx.links.len() - self.links;
        let id = self.id.with((Kind::Button as u8, index as u32));
        let response = ui.respond(id);
        // Focus is taken, and keys claimed, once the paragraph is placed and knows whether it is
        // disabled; a paragraph disabled then reports no click.
        let focused = response.focused;
        if response.clicked || ui.activated(focused) {
            self.any_clicked = true;
            self.clicked.get_or_insert(key);
        } else if response.middle_clicked {
            self.any_middle_clicked = true;
            self.middle_clicked.get_or_insert(key);
        }
        self.hovered |= response.hovered;
        let hover = ui.ctx.animate(id, 0, if response.hovered { 1.0 } else { 0.0 });
        let run = ui.ctx.runs.len() as u32;
        ui.ctx.links.push((id, run));
        let muted = ui.ctx.theme.muted_foreground;
        let run = self.push(text, kind);
        (run.hover, run.pressed) = (hover, response.pressed);
        TextRun { run, muted }
    }

    /// Text in the paragraph's style.
    ///
    /// It may hold `\n`, which starts a new line.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text(format_args!("{} new messages\n", 3));
    ///     t.text("Last one 2 minutes ago").muted();
    /// });
    /// # });
    /// ```
    pub fn text(&mut self, text: impl Display) -> TextRun<'_> {
        self.run(text, RunKind::Text)
    }

    /// Bold text ([`FontWeight::BOLD`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.bold("Warning:");
    ///     t.text(" this cannot be undone.");
    /// });
    /// # });
    /// ```
    pub fn bold(&mut self, text: impl Display) -> TextRun<'_> {
        self.text(text).font_bold()
    }

    /// Italic text.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Saved as ");
    ///     t.italic("draft");
    /// });
    /// # });
    /// ```
    pub fn italic(&mut self, text: impl Display) -> TextRun<'_> {
        self.text(text).italic()
    }

    /// Inline code: monospaced, on the [`muted`](crate::Theme::muted) background with a little
    /// room on each side.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text::<()>(|t| {
    ///     t.text("Run ");
    ///     t.code("cargo test");
    ///     t.text(" before you push.");
    /// });
    /// # });
    /// ```
    pub fn code(&mut self, text: impl Display) -> TextRun<'_> {
        self.run(text, RunKind::Code)
    }

    /// A link in the [`accent`](crate::Theme::accent) color, underlined under the pointer,
    /// reporting `key` when clicked.
    ///
    /// It may wrap across lines. A screen reader sees it as a link named by its text.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let clicked = ui
    ///     .rich_text(|t| {
    ///         t.text("By signing up you accept the ");
    ///         t.link("terms", "/terms");
    ///         t.text(" and the ");
    ///         t.link("privacy policy", "/privacy");
    ///         t.text(".");
    ///     })
    ///     .clicked_key();
    /// if let Some(path) = clicked {
    ///     // Open `path`.
    /// #   let _ = path;
    /// }
    /// # });
    /// ```
    pub fn link(&mut self, text: impl Display, key: K) -> TextRun<'_> {
        self.interactive(text, key, RunKind::Link)
    }

    /// A tag, such as a mention or a topic: a pill in the look of a neutral
    /// [badge](Ui::badge), kept on one line, reporting `key` when clicked.
    ///
    /// A screen reader sees it as a link named by its text.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.rich_text(|t| {
    ///     t.tag("#design", 1);
    ///     t.text(" ");
    ///     t.tag("#review", 2);
    /// });
    /// # });
    /// ```
    pub fn tag(&mut self, text: impl Display, key: K) -> TextRun<'_> {
        self.interactive(text, key, RunKind::Tag)
    }
}
