//! 确认对话框（AlertDialog）的构建器、打开/关闭状态与确认回调。

use super::*;

const ALERT_WIDTH: f32 = 420.0;

impl<'a> Ui<'a> {
    /// A modal question with a title, a description and two buttons, shown while `key` is open.
    ///
    /// Open with [`Ui::open_dialog`]. The confirming button, or after
    /// [`danger`](AlertDialog::danger) the cancelling one, has the focus. Escape cancels; outside
    /// clicks do nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Delete").danger().clicked() {
    ///     ui.open_dialog("delete");
    /// }
    /// let confirmed = ui
    ///     .alert_dialog("delete", "Delete “Notes”?")
    ///     .description("You cannot undo this.")
    ///     .confirm("Delete")
    ///     .danger()
    ///     .confirmed();
    /// if confirmed {
    ///     // Delete.
    /// }
    /// # });
    /// ```
    pub fn alert_dialog(&mut self, key: impl Hash, title: impl Display) -> AlertDialog<'_, 'a> {
        let title = self.push_text(title);
        let locale = self.ctx.locale;
        let cancel = self.push_text(locale.cancel);
        let confirm = self.push_text(locale.ok);
        AlertDialog {
            ui: self,
            id: dialog_id(key),
            title,
            description: None,
            cancel,
            confirm,
            danger: false,
            shown: false,
        }
    }
}

/// An alert dialog from [`Ui::alert_dialog`], shown even without
/// [`confirmed`](AlertDialog::confirmed).
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// ui.alert_dialog("quit", "Quit without saving?")
///     .description("Your changes will be lost.")
///     .cancel("Keep editing")
///     .confirm("Quit");
/// # });
/// ```
pub struct AlertDialog<'u, 'a> {
    ui: &'u mut Ui<'a>,
    id: Id,
    title: Range<u32>,
    description: Option<Range<u32>>,
    cancel: Range<u32>,
    confirm: Range<u32>,
    danger: bool,
    shown: bool,
}

impl AlertDialog<'_, '_> {
    /// The text below the title.
    ///
    /// # Examples
    ///
    /// ```
    /// # let count = 3;
    /// # fui::doctest::show(move |ui| {
    /// ui.alert_dialog("rename", "Rename the files?")
    ///     .description(format_args!("{count} files will be renamed."));
    /// # });
    /// ```
    pub fn description(mut self, text: impl Display) -> Self {
        self.description = Some(self.ui.push_text(text));
        self
    }

    /// The cancel button's text; by default [`Locale::cancel`](crate::Locale::cancel) ("Cancel").
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.alert_dialog("discard", "Discard the draft?").cancel("Keep");
    /// # });
    /// ```
    pub fn cancel(mut self, text: impl Display) -> Self {
        self.cancel = self.ui.push_text(text);
        self
    }

    /// The confirm button's text; by default [`Locale::ok`](crate::Locale::ok) ("OK").
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.alert_dialog("send", "Send the message?").confirm("Send");
    /// # });
    /// ```
    pub fn confirm(mut self, text: impl Display) -> Self {
        self.confirm = self.ui.push_text(text);
        self
    }

    /// Marks the action as irreversible: danger color, and initial focus on the cancel button.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.alert_dialog("erase", "Erase the disk?").confirm("Erase").danger();
    /// # });
    /// ```
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Shows the dialog while open and returns whether it was confirmed this frame.
    ///
    /// Confirming also closes it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.alert_dialog("reset", "Reset all settings?").confirm("Reset").confirmed() {
    ///     // Reset.
    /// }
    /// # });
    /// ```
    pub fn confirmed(mut self) -> bool {
        self.show()
    }

    fn show(&mut self) -> bool {
        self.shown = true;
        let ui = &mut *self.ui;
        let id = self.id;
        let open = ui.dialog_open(id, false);
        let shown = ui.dialog_shown(id, open);
        if shown <= 0.0 {
            return false;
        }
        let (description, cancel, accept) = (
            self.description.clone(),
            self.cancel.clone(),
            self.confirm.clone(),
        );
        let danger = self.danger;
        let header = (Some(self.title.clone()), description);
        let frame = ui.dialog_panel(ui.ctx.theme.wider(ALERT_WIDTH), shown);
        let gap = ui.ctx.theme.spacing;
        let (answer, panel, _) = ui.modal(frame, header, (open, shown), |ui| {
            ui.row().w_fill().gap(gap).justify_end().children(|ui| {
                let cancel = ui.button_from(cancel).outline().response();
                let confirm = ui
                    .button_from(accept)
                    .when(danger, |b| b.danger())
                    .when(!danger, |b| b.primary())
                    .response();
                (cancel, confirm)
            })
        });
        let (cancel, confirm) = answer;
        if !open {
            return false;
        }
        if ui.ctx.full_rect_of(panel).is_none() {
            let default = if danger { cancel.id } else { confirm.id };
            // The ring shows only if the dialog was opened from the keyboard.
            ui.ctx.focus = Some(default);
        }
        if ui.ctx.focus == Some(cancel.id) || ui.ctx.focus == Some(confirm.id) {
            // Presses on the backdrop or panel padding keep the chosen button focused.
            ui.ctx.focus_claimed = true;
        }
        if cancel.clicked {
            ui.dismiss_dialog(id);
        } else if confirm.clicked {
            ui.end_dialog(id);
        }
        confirm.clicked
    }
}

impl Drop for AlertDialog<'_, '_> {
    fn drop(&mut self) {
        if !self.shown && !std::thread::panicking() {
            self.show();
        }
    }
}
