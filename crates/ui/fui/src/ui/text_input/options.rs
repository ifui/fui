//! 文本输入的行为选项：多行与最大行数、等宽、不换行、自动聚焦、占位范围、无边框与裸输入框、密码与可显示、只读、最大长度、图标与清除按钮、高亮范围。

use super::*;

impl Element<'_, '_, TextInput<'_>> {
    /// Shows `rows` rows of wrapping text; Enter inserts a line break.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut body = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut body).placeholder("Message").multiline(5);
    /// # });
    /// ```
    pub fn multiline(self, rows: u32) -> Self {
        self.with(|i| i.rows = Some(rows.max(1)))
    }

    /// Lets a [multiline](Self::multiline) input grow with its text, up to `rows` rows, before it
    /// scrolls, as the box for a message does. A single-line input ignores it, and so does one
    /// with a [height](Self::h).
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut message = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.textarea(&mut message).multiline(1).max_rows(6).placeholder("Message");
    /// # });
    /// ```
    pub fn max_rows(self, rows: u32) -> Self {
        self.with(|i| i.max_rows = Some(rows))
    }

    /// Shows the text in the monospace font, as code, paths and logs are.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut path = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut path).mono().placeholder("/usr/local");
    /// # });
    /// ```
    pub fn mono(self) -> Self {
        self.with(|i| i.mono = true)
    }

    /// Keeps each line of a [multiline](Self::multiline) input whole and scrolls across to the
    /// ends of long ones, as an editor of code or logs does. A single-line input already does.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut source = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.textarea(&mut source).multiline(12).mono().no_wrap();
    /// # });
    /// ```
    pub fn no_wrap(self) -> Self {
        self.with(|i| i.no_wrap = true)
    }

    /// Takes the focus when first shown.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut name = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut name).autofocus();
    /// # });
    /// ```
    pub fn autofocus(self) -> Self {
        self.with(|i| i.autofocus = true)
    }

    /// The placeholder, as text already in the frame's strings.
    pub(in crate::ui) fn placeholder_range(mut self, text: Range<u32>) -> Self {
        self.spec().placeholder = text;
        self
    }

    /// Drops the frame and the padding, for a widget that draws them around the input, and
    /// describes the input as a combobox.
    pub(in crate::ui) fn bare(self) -> Self {
        self.with(|i| (i.bare, i.unframed) = (true, true))
    }

    /// Drops the frame, background and padding, for a box of the app's own that draws them
    /// around the input along with more, as a message composer's toolbar and status line. The
    /// input keeps its behavior and icons; give the box the focus ring with
    /// [`focus_within`](crate::Container::focus_within).
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut message = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// let composer = ui.column().w(360).p(8).gap(8).bordered().rounded_md();
    /// composer.focus_within(|s| s.ring(3, t.ring)).children(|ui| {
    ///     ui.textarea(&mut message).placeholder("Message").multiline(3).w_fill().unframed();
    ///     ui.text(format_args!("{} characters", message.chars().count())).text_sm().muted();
    /// });
    /// # });
    /// ```
    pub fn unframed(self) -> Self {
        self.with(|i| i.unframed = true)
    }

    /// Draws every character as a dot.
    ///
    /// Copy and cut are blocked, assistive technology gets dots, and it is always single-line.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut secret = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut secret).placeholder("Password").password();
    /// # });
    /// ```
    pub fn password(self) -> Self {
        self.with(|i| i.password = true)
    }

    /// Adds a button to a [password](Self::password) input that shows what was typed, and
    /// hides it again. The input starts hidden. Ignored without `password`.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut secret = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut secret).password().revealable();
    /// # });
    /// ```
    pub fn revealable(self) -> Self {
        self.with(|i| i.revealable = true)
    }

    /// Makes the text read-only.
    ///
    /// The input still takes the focus, and its text can be selected and copied.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut token = String::from("a1b2-c3d4");
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut token).read_only();
    /// # });
    /// ```
    pub fn read_only(self) -> Self {
        self.with(|i| i.read_only = true)
    }

    /// Limits typing and pasting to `length` characters.
    ///
    /// Longer existing text is left as it is.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut code = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut code).placeholder("6-digit code").max_length(6);
    /// # });
    /// ```
    pub fn max_length(self, length: usize) -> Self {
        self.with(|i| i.max_length = Some(length))
    }

    /// An icon before the text. A multiline input ignores it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # let mut query = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut query).placeholder("Search").icon(IconName::Search);
    /// # });
    /// ```
    pub fn icon(self, icon: impl Into<IconSource>) -> Self {
        self.with(|i| i.icon = Some(icon.into()))
    }

    /// An icon after the text. A multiline input ignores it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # let mut path = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut path).icon_end(IconName::Folder);
    /// # });
    /// ```
    pub fn icon_end(self, icon: impl Into<IconSource>) -> Self {
        self.with(|i| i.icon_end = Some(icon.into()))
    }

    /// Shows a clear button at the end while there is text.
    ///
    /// Clearing reports [`changed`](Element::changed), keeping focus. Ignored if multiline.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut query = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.text_input(&mut query).placeholder("Filter").clearable();
    /// # });
    /// ```
    pub fn clearable(self) -> Self {
        self.with(|i| i.clearable = true)
    }

    /// Paints `color` behind the bytes `range` of the value, as the matches of a search; call it
    /// once for each range. It stays where the bytes are this frame, so give it again from the
    /// value as it changes. [`Ui::select_text`] scrolls one into view. A password shows none.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut notes = String::from("Pack the tent, then the tent poles.");
    /// # fui::doctest::show(move |ui| {
    /// let found = ui.theme().warning.alpha(0.3);
    /// let matches: Vec<_> = notes.match_indices("tent").map(|(at, s)| at..at + s.len()).collect();
    /// let mut input = ui.textarea(&mut notes);
    /// for range in matches {
    ///     input = input.highlight(range, found);
    /// }
    /// # });
    /// ```
    pub fn highlight(self, range: Range<usize>, color: Color) -> Self {
        let highlights = &mut self.ui.ctx.input_highlights;
        highlights.push((range.start as u32..range.end as u32, color));
        let end = highlights.len() as u32;
        self.with(|i| i.highlights.end = end)
    }
}
