//! `Submenu` 的构建器与展开逻辑：图标、描述、禁用选项，指针或键盘打开子菜单，以及 Left/Escape 关闭和焦点归还。

use super::*;

impl<'a> Submenu<'_, 'a> {
    /// Shows the icon `icon` before the text.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # fui::doctest::show(move |ui| {
    /// let item = ui.button("notes").ghost().response();
    /// ui.context_menu(&item).children(|ui| {
    ///     ui.submenu("Share").icon(IconName::Share).children(|ui| {
    ///         ui.menu_item("Copy Link");
    ///     });
    /// });
    /// # });
    /// ```
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.row.icon = Some(icon.into());
        self
    }

    /// A second, quieter line under the text, saying what the submenu holds.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let more = ui.button("More").response();
    /// ui.dropdown_menu(&more).children(|ui| {
    ///     ui.submenu("Export").description("Save in another format").children(|ui| {
    ///         ui.menu_item("PDF");
    ///     });
    /// });
    /// # });
    /// ```
    pub fn description(mut self, text: impl Display) -> Self {
        self.row.description = Some(self.ui.push_text(text));
        self
    }

    /// Disables the submenu when `disabled` is true, preventing it from opening.
    ///
    /// # Examples
    ///
    /// ```
    /// # let has_selection = false;
    /// # fui::doctest::show(move |ui| {
    /// let editor = ui.button("main.rs").ghost().response();
    /// ui.context_menu(&editor).children(|ui| {
    ///     ui.submenu("Refactor").disabled(!has_selection).children(|ui| {
    ///         ui.menu_item("Extract Function");
    ///     });
    /// });
    /// # });
    /// ```
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Places the submenu row; `f` declares its items while open. Returns the result of `f`, or
    /// `None` while closed. Closing with its menu, it fades out: `f` still runs for those frames
    /// to draw it, but nothing in it takes input.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let item = ui.button("report.txt").ghost().response();
    /// let format = ui.context_menu(&item).children(|ui| {
    ///     ui.submenu("Export").children(|ui| {
    ///         if ui.menu_item("PDF").clicked() {
    ///             return Some("pdf");
    ///         }
    ///         ui.menu_item("PNG").clicked().then_some("png")
    ///     })
    /// });
    /// if let Some(Some(Some(kind))) = format {
    ///     // Export as `kind`.
    /// }
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
        let mut slot = None;
        let mut f = Some(f);
        self.children_inner(&mut |ui| {
            if let Some(f) = f.take() {
                slot = Some(f(ui));
            }
        });
        slot
    }

    fn children_inner(mut self, f: &mut dyn FnMut(&mut Ui<'a>)) {
        let ui = self.ui;
        debug_assert!(
            ui.menu.is_some(),
            "a submenu belongs in a menu or a popover"
        );
        let id = ui.peek_id(Kind::Button);
        let disabled = ui.disabled || self.disabled;
        let was_open = !disabled && ui.menu.is_some_and(|scope| scope.state.open == Some(id));
        let row = ui.respond(id);
        let focused = !disabled && ui.ctx.focus == Some(id);
        let right = focused && ui.ctx.input.widget_keys().contains(&Key::Right);
        let key_open = !disabled && (right || ui.activated(focused));
        let hover_opens = !disabled && row.hovered && ui.menu_hover_acts(id);
        let panel = ui.nested(id, |ui| ui.peek_id(Kind::Overlay));

        let mut open = was_open;
        let mut closed_by_key = false;
        if was_open {
            let left =
                ui.ctx.input.widget_keys().contains(&Key::Left) && ui.ctx.is_top_closer(panel);
            let escape = ui.ctx.escape_closes(panel);
            // The widget pressed decides, not the row's rect, which may be covered.
            let outside =
                ui.ctx.input.pressed && !ui.ctx.pointer_inside(panel) && ui.ctx.hot != Some(id);
            if left || escape || outside {
                open = false;
                if left || escape {
                    closed_by_key = true;
                    (ui.ctx.focus, ui.ctx.focus_visible) = (Some(id), true);
                }
                if left && let Some(scope) = &mut ui.menu {
                    scope.left_consumed = true;
                }
            }
        }
        if !disabled && !closed_by_key && (row.clicked || key_open || hover_opens) {
            open = true;
            if right && let Some(scope) = &mut ui.menu {
                scope.right_consumed = true;
            }
        }
        if open && !was_open {
            // Escape and Left close this submenu first from the next pass on.
            ui.ctx.register_closer(panel);
        }
        if open {
            ui.ctx.claim_keys(KeySet::of(&[Key::Up, Key::Down, Key::Left]));
        }
        if let Some(scope) = &mut ui.menu {
            if open {
                if scope.state.open != Some(id) {
                    scope.state.panel = Some(panel);
                    // Opened under the pointer, travel starts from the point on its row.
                    scope.state.anchor = ui.ctx.input.pointer.filter(|_| row.hovered);
                }
                scope.state.open = Some(id);
            } else if scope.state.open == Some(id) {
                scope.state.open = None;
                scope.state.panel = None;
                scope.state.anchor = None;
            }
        }

        self.row.submenu = Some(open);
        let enabled = std::mem::replace(&mut ui.disabled, disabled);
        let response = ui.menu_row(self.row);
        ui.disabled = enabled;
        // Another submenu taking its place replaces it at once; closing the menu fades it out.
        let replaced = ui.menu.as_ref().is_some_and(|scope| scope.state.open.is_some());
        let shown = match open || !replaced {
            true => ui.float_shown(id, open),
            false => 0.0,
        };
        if shown <= 0.0 {
            return;
        }
        ui.nested(id, |ui| {
            let items_before = ui.ctx.menu_items.len();
            let place = Place::Anchored {
                anchor: response.last_rect,
                side: Side::Right,
                align: Align::Start,
            }
            .following(response.id);
            let radius = ui.ctx.theme.radius;
            let style = ui.panel_style(4.0).gap(0).rounded(radius).min_w(MENU_MIN_WIDTH);
            let style = style.opacity(shown);
            let outcome = ui.inert_unless(open, |ui| {
                ui.menu_panel_inner(place, style, accesskit::Role::Menu, f)
            });
            if !open {
                return;
            }
            // Opened from the keyboard, the submenu takes focus on its first item.
            if key_open && let Some(&(first, _)) = ui.ctx.menu_items[items_before..].first() {
                (ui.ctx.focus, ui.ctx.focus_visible) = (Some(first), true);
                (ui.ctx.reveal_focus, ui.ctx.settle) = (true, true);
            }
            if outcome.chosen {
                if let Some(scope) = &mut ui.menu
                    && scope.state.open == Some(id)
                {
                    scope.state.open = None;
                }
                ui.chosen = true;
            }
        });
    }
}
