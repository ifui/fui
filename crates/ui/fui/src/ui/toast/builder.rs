//! Toast 构建器：描述、语气、图标、动作、键与显示时长。

use super::*;

impl Toast<'_, '_> {
    /// A second line in smaller muted text.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.toast("Upload failed").description("Check your connection.").danger();
    /// # });
    /// ```
    pub fn description(mut self, text: impl Display) -> Self {
        self.description = Some(self.ui.push_text(text));
        self
    }

    /// Sets the tone: the icon's color, and the icon itself unless one is set.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Tone;
    /// # fui::doctest::show(move |ui| {
    /// ui.toast("Synced").tone(Tone::Success);
    /// # });
    /// ```
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The accent color.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.toast("Update available").primary();
    /// # });
    /// ```
    pub fn primary(self) -> Self {
        self.tone(Tone::Accent)
    }

    /// The success color.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.toast("Saved").success();
    /// # });
    /// ```
    pub fn success(self) -> Self {
        self.tone(Tone::Success)
    }

    /// The warning color.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.toast("Disk almost full").warning();
    /// # });
    /// ```
    pub fn warning(self) -> Self {
        self.tone(Tone::Warning)
    }

    /// The danger color. Screen readers announce the toast at once.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.toast("Could not save").danger();
    /// # });
    /// ```
    pub fn danger(self) -> Self {
        self.tone(Tone::Danger)
    }

    /// The icon before the text.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # fui::doctest::show(move |ui| {
    /// ui.toast("Starred").icon(IconName::Star);
    /// # });
    /// ```
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Adds a button, such as Undo, that triggers `action` and closes the toast.
    ///
    /// The default duration becomes 8 seconds. A disabled action disables the button.
    ///
    /// # Examples
    ///
    /// ```
    /// fui::actions! {
    ///     enum Command {
    ///         Undo = "undo",
    ///     }
    /// }
    ///
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Delete").danger().clicked() {
    ///     ui.toast("Note deleted").action("Undo", Command::Undo);
    /// }
    /// if ui.action(Command::Undo) {
    ///     // Restore the note.
    /// }
    /// # });
    /// ```
    pub fn action<A: Action>(mut self, label: impl Display, action: A) -> Self {
        let label = self.ui.push_text(label);
        self.action = Some((label, ActionKey::of(action)));
        self
    }

    /// Identifies the toast by `key` instead of its text.
    ///
    /// # Examples
    ///
    /// ```
    /// # let percent = 40;
    /// # fui::doctest::show(move |ui| {
    /// ui.toast(format_args!("Uploading… {percent}%")).key("upload");
    /// # });
    /// ```
    pub fn key(mut self, key: impl Hash) -> Self {
        self.key = Some(toast_id(key));
        self
    }

    /// How long the toast shows: 4 seconds by default, 8 with an action.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::time::Duration;
    /// # fui::doctest::show(move |ui| {
    /// ui.toast("Reconnected").duration(Duration::from_secs(2));
    /// # });
    /// ```
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(Some(duration));
        self
    }

    /// Keeps the toast until its close button or [`Ui::close_toast`] closes it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.toast("Offline").description("Changes are saved on this device.").persistent();
    /// # });
    /// ```
    pub fn persistent(mut self) -> Self {
        self.duration = Some(None);
        self
    }
}

impl Drop for Toast<'_, '_> {
    fn drop(&mut self) {
        let ctx = &mut *self.ui.ctx;
        let now = ctx.now();
        let text = |range: &Range<u32>| &ctx.strings[range.start as usize..range.end as usize];
        let id = self.key.unwrap_or_else(|| toast_id(text(&self.title)));
        let duration = self.duration.unwrap_or(Some(if self.action.is_some() {
            DURATION_WITH_ACTION
        } else {
            DURATION
        }));
        let index = match ctx.toasts.iter().position(|t| t.id == id) {
            Some(i) => i,
            None => {
                ctx.toasts.push(Entry {
                    id,
                    title: String::new(),
                    description: String::new(),
                    tone: Tone::Neutral,
                    icon: None,
                    action: None,
                    duration: None,
                    deadline: None,
                    left: Duration::ZERO,
                    closing: false,
                    opacity: 0.0,
                    buttons: [None; 2],
                    natural: 0.0,
                    place: (0.0, 0.0, 0.0),
                    shows: true,
                    leads: true,
                });
                ctx.animate_slower_effect(id, 0, 0.0, 1.0, MotionEffect::Popup);
                ctx.toasts.len() - 1
            }
        };
        let (title, description) = (self.title.clone(), self.description.clone());
        let action = self.action.as_ref().map(|(label, key)| (label.clone(), *key));
        let strings = std::mem::take(&mut ctx.strings);
        let t = &mut ctx.toasts[index];
        t.title.clear();
        t.title.push_str(&strings[title.start as usize..title.end as usize]);
        t.description.clear();
        if let Some(d) = description {
            t.description.push_str(&strings[d.start as usize..d.end as usize]);
        }
        t.action = action.map(|(label, key)| {
            let mut text = t.action.take().map(|(s, _)| s).unwrap_or_default();
            text.clear();
            text.push_str(&strings[label.start as usize..label.end as usize]);
            (text, key)
        });
        ctx.strings = strings;
        (t.tone, t.icon, t.duration, t.closing) = (self.tone, self.icon.take(), duration, false);
        t.left = duration.unwrap_or_default();
        t.deadline = duration.map(|d| now + d);
    }
}
