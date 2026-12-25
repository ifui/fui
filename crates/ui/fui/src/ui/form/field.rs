//! 表单字段的构建器与放置交互：说明、错误、必填标记、标签列测量与控件放置。

use super::*;

impl<'a> Field<'_, 'a> {
    /// A note below the control.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut find = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.field("Find").description("Matches are case-sensitive.").children(|ui| {
    ///     ui.text_input(&mut find);
    /// });
    /// # });
    /// ```
    pub fn description(mut self, text: impl Display) -> Self {
        self.description = Some(self.ui.push_text(text));
        self
    }

    /// An error in the danger color below the control, whose value is reported as invalid. Text
    /// inputs, selects, comboboxes and pickers in the field also take the danger color in their
    /// border and focus ring, unless [`error_frame`](Field::error_frame) turns that off. Pass it
    /// only while there is one, as with [`when_some`](Field::when_some).
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut email = String::from("ada");
    /// # fui::doctest::show(move |ui| {
    /// let problem = (!email.contains('@')).then_some("Enter an email address.");
    /// ui.field("Email").when_some(problem, |f, p| f.error(p)).children(|ui| {
    ///     ui.text_input(&mut email);
    /// });
    /// # });
    /// ```
    pub fn error(mut self, text: impl Display) -> Self {
        self.error = Some(self.ui.push_text(text));
        self
    }

    /// Whether an [`error`](Field::error) also frames the control in the danger color; on by
    /// default. Off, only the message below the control shows the error.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut email = String::from("ada");
    /// # fui::doctest::show(move |ui| {
    /// let problem = (!email.contains('@')).then_some("Enter an email address.");
    /// let field = ui.field("Email").error_frame(false);
    /// field.when_some(problem, |f, p| f.error(p)).children(|ui| {
    ///     ui.text_input(&mut email);
    /// });
    /// # });
    /// ```
    pub fn error_frame(mut self, on: bool) -> Self {
        self.error_frame = on;
        self
    }

    /// Adds an asterisk to the label and reports the control as required. The application still
    /// checks the value.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut name = String::new();
    /// # fui::doctest::show(move |ui| {
    /// let problem = name.is_empty().then_some("Enter a name.");
    /// ui.field("Name").required().when_some(problem, |f, p| f.error(p)).children(|ui| {
    ///     ui.text_input(&mut name);
    /// });
    /// # });
    /// ```
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Applies `f` when `condition` is true.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut email = String::new();
    /// # let checkout = true;
    /// # fui::doctest::show(move |ui| {
    /// ui.field("Email").when(checkout, |f| f.required()).children(|ui| {
    ///     ui.text_input(&mut email);
    /// });
    /// # });
    /// ```
    pub fn when(self, condition: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if condition { f(self) } else { self }
    }

    /// Applies `f` to the value when there is one.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut age = 20_u32;
    /// # fui::doctest::show(move |ui| {
    /// let hint = (age < 18).then_some("Parental consent needed.");
    /// ui.field("Age").when_some(hint, |f, h| f.description(h)).children(|ui| {
    ///     ui.number_input(&mut age, 0..=120);
    /// });
    /// # });
    /// ```
    pub fn when_some<T>(self, value: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self {
        match value {
            Some(v) => f(self, v),
            None => self,
        }
    }

    /// Places the field with the control declared by `f`, and returns the result of `f`.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut plan = 0;
    /// # fui::doctest::show(move |ui| {
    /// let changed = ui.field("Plan").children(|ui| {
    ///     ui.select(&mut plan, &[(0, "Free"), (1, "Pro")]).changed()
    /// });
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let Field {
            ui,
            label,
            description,
            error,
            error_frame,
            required,
        } = self;
        let t = ui.ctx.theme;
        let id = ui.next_id(Kind::Field);
        let size = ui.text_size.unwrap_or(t.font_size);
        let form = ui.form;
        let gap = t.spacing * 0.75;
        let outer = match form {
            Some(_) => Style::row().w_fill().gap(t.spacing * 1.5).items_start(),
            None => Style::column().w_fill().gap(gap),
        };
        ui.open(outer, Content::Box);
        let result = ui.nested(id, |ui| {
            // Clicking the label focuses the control.
            let label_id = ui.next_id(Kind::Text);
            let clicked = ui.respond(label_id).clicked;
            let label_node = match form {
                Some((width, _)) => {
                    let text = &ui.ctx.strings[label.start as usize..label.end as usize];
                    let mut measured = ui.label_width(text, size);
                    if required {
                        measured += STAR_GAP + ui.label_width("*", size);
                    }
                    if let Some(form) = &mut ui.form {
                        form.1 = form.1.max(measured);
                    }
                    // Align the label with the control's first line of text.
                    let top = ((t.control_height - ui.glyph_height(size)) / 2.0).max(0.0);
                    let column = Style::row().w(width.max(measured)).justify_end().pt(top);
                    ui.open(column, Content::Box);
                    let node = ui.field_label(label.clone(), size, required);
                    ui.ctx.tree.close();
                    node
                }
                None => ui.field_label(label.clone(), size, required),
            };
            ui.ctx.widgets.push((label_id, label_node));
            ui.open(Style::column().w_fill().gap(gap), Content::Box);
            let (focusables, accesses) = (ui.ctx.focusables.len(), ui.ctx.access.len());
            ui.ctx.first_control = None;
            let invalid = std::mem::replace(&mut ui.invalid, error.is_some() && error_frame);
            let result = f(ui);
            ui.invalid = invalid;
            let stop = (ui.ctx.focusables[focusables..].iter())
                .map(|&(id, _)| id)
                .find(|id| !ui.ctx.tab_skipped.contains(id));
            let first = ui.ctx.first_control;
            let muted = t.muted_foreground;
            if let Some(text) = description.clone() {
                ui.text_from(text).text_sm().text_color(muted);
            }
            if let Some(text) = error.clone() {
                ui.text_from(text).text_sm().text_color(t.danger);
            }
            ui.ctx.tree.close();
            // Label, description and error belong to the field's first control, enabled or not.
            // Among choices, such as radios, the one Tab reaches stands for them.
            let declared = &ui.ctx.access[accesses..];
            let find = |id: Option<Id>| declared.iter().position(|a| Some(a.id) == id);
            let at = match (find(first), find(stop)) {
                (Some(first), Some(stop)) if alike(&declared[first], &declared[stop]) => Some(stop),
                (first, stop) => first.or(stop),
            };
            // A press on the label focuses that control, if it can be used.
            let target = at.map_or(stop, |at| Some(declared[at].id));
            let usable =
                |id: &Id| ui.ctx.focusables[focusables..].iter().any(|(stop, _)| stop == id);
            if clicked
                && at.is_none_or(|i| !declared[i].disabled)
                && let Some(target) = target.filter(usable)
            {
                ui.ctx.focus = Some(target);
                ui.ctx.focus_visible = true;
            }
            let declared = &mut ui.ctx.access[accesses..];
            if let Some(at) = at {
                // A control made of named parts, as a time input, takes the label as a whole.
                let owner = declared[at].owner;
                let whole = declared.iter().position(|a| Some(a.id) == owner);
                let named = &mut declared[whole.unwrap_or(at)];
                if named.label.is_empty() {
                    named.label = label.clone();
                }
                let access = &mut declared[at];
                // An error is heard before what the control says of itself.
                let help = description.clone().filter(|_| access.description.is_empty());
                if let Some(text) = error.clone().or(help) {
                    access.description = text;
                }
                access.invalid = error.is_some();
                access.required = required;
            }
            result
        });
        ui.ctx.tree.close();
        result
    }
}
