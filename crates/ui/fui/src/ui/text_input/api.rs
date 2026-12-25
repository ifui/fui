//! `Ui` 上的文本输入构造入口（`text_input`、`textarea`）以及读取选区、替换文本、选择和请求编辑的方法。

use super::*;

impl<'a> Ui<'a> {
    /// Returns the caret and selection of the text input of `input`, as it left them this pass
    /// or the last; `None` for another widget or one not built yet.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut text = String::from("Hello :sm");
    /// # fui::doctest::show(move |ui| {
    /// let input = ui.textarea(&mut text).response();
    /// if let Some(selection) = ui.text_selection(&input) {
    ///     // The text before the caret, for a completion to match.
    ///     let typed = &text[..selection.caret];
    /// }
    /// # });
    /// ```
    pub fn text_selection(&self, input: &Response) -> Option<TextSelection> {
        let caret = self.ctx.carets.get(&input.id)?;
        Some(TextSelection {
            caret: caret.cursor.caret,
            anchor: caret.cursor.anchor,
            caret_rect: caret.rect,
        })
    }

    /// Replaces the bytes `range` of the text input of `input` with `text`, and puts the caret
    /// after it, as typing does: for a completion replacing what was typed, or a toolbar wrapping
    /// the selection. Each replacement is an undo step of its own, and does not focus the input.
    ///
    /// It takes effect this frame, also on an input already built this pass; positions inside
    /// a character move to its start.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut text = String::from("Some words");
    /// # fui::doctest::show(move |ui| {
    /// let input = ui.textarea(&mut text).response();
    /// let selection = ui.text_selection(&input);
    /// if ui.button("Bold").clicked()
    ///     && let Some(selection) = selection
    /// {
    ///     let range = selection.range();
    ///     let bold = format!("**{}**", &text[range.clone()]);
    ///     ui.replace_text(&input, range.clone(), &bold);
    ///     // Keep the words selected inside the stars.
    ///     ui.select_text(&input, range.start + 2..range.start + bold.len() - 2);
    /// }
    /// # });
    /// ```
    pub fn replace_text(&mut self, input: &Response, range: Range<usize>, text: &str) {
        self.request_text(input.id, TextRequest::Replace(range, text.to_owned()));
    }

    /// Selects the bytes `range` of the text input of `input`, with the caret at its end; an empty
    /// range puts the caret there. It does not focus the input.
    ///
    /// It takes effect this frame, also on an input already built this pass; positions inside
    /// a character move to its start.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut text = String::from("Hello");
    /// # fui::doctest::show(move |ui| {
    /// let input = ui.text_input(&mut text).response();
    /// if ui.button("Select all").clicked() {
    ///     ui.select_text(&input, 0..text.len());
    /// }
    /// # });
    /// ```
    pub fn select_text(&mut self, input: &Response, range: Range<usize>) {
        self.request_text(input.id, TextRequest::Select(range));
    }

    fn request_text(&mut self, id: Id, request: TextRequest) {
        self.ctx.text_requests.push((id, request));
        // The input may be built already: build again to apply it this frame.
        self.ctx.settle = true;
    }

    /// A text area editing `value`: three rows of wrapping text, in which Enter starts a new
    /// line. The same as [`text_input`](Self::text_input) with
    /// [`multiline(3)`](Element::multiline); call `multiline` for another number of rows.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut notes = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.textarea(&mut notes).placeholder("Notes");
    /// ui.textarea(&mut notes).multiline(6);
    /// # });
    /// ```
    pub fn textarea<'u>(&'u mut self, value: &'u mut String) -> Element<'u, 'a, TextInput<'u>> {
        self.text_input(value).multiline(3)
    }

    /// A text input editing `value`.
    ///
    /// It fills the width by default and takes focus on click, then typing, IME input and editing
    /// keys. Enter in a single line sets [`submitted`](Element::submitted). Its edits can be undone
    /// while it is shown, until the application changes `value` itself. A right click opens its
    /// edit menu, with cut, copy, paste and select all, unless the app gives it a
    /// [context menu](Ui::context_menu) of its own.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut query = String::new();
    /// # fui::doctest::show(move |ui| {
    /// if ui.text_input(&mut query).placeholder("Search").submitted() {
    ///     // Start searching after Enter.
    /// }
    /// # });
    /// ```
    pub fn text_input<'u>(&'u mut self, value: &'u mut String) -> Element<'u, 'a, TextInput<'u>> {
        let input = TextInput {
            value,
            placeholder: 0..0,
            width: Sizing::FILL,
            height: None,
            rows: None,
            max_rows: None,
            mono: false,
            no_wrap: false,
            autofocus: false,
            bare: false,
            unframed: false,
            password: false,
            revealable: false,
            read_only: false,
            max_length: None,
            icon: None,
            icon_end: None,
            clearable: false,
            highlights: {
                let at = self.ctx.input_highlights.len() as u32;
                at..at
            },
            size: Size::Medium,
            min_text: 0.0,
        };
        Element::new(self, input)
    }
}
