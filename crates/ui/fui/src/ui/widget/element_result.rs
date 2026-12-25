//! `Element` 的结果读取、落位与回收：查询交互结果、执行绘制、无障碍描述与 `Drop`。

use super::*;

impl<'u, 'a, W: Widget> Element<'u, 'a, W> {
    /// Places the widget and returns its full interaction result.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let more = ui.button("More").response();
    /// ui.popover(&more).children(|ui| {
    ///     ui.text("Shown after clicking More");
    /// });
    /// # });
    /// ```
    pub fn response(mut self) -> Response {
        self.place()
    }

    /// Places the widget and returns whether it was clicked this frame.
    ///
    /// Space or Enter on buttons and menu items also counts.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut count = 0;
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Add one").clicked() {
    ///     count += 1;
    /// }
    /// # });
    /// ```
    pub fn clicked(self) -> bool {
        self.response().clicked
    }

    /// Places the widget and returns how many clicks in a row this frame's click completes, or 0;
    /// see [`Response::clicks`].
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Chapter 3").ghost().clicks() == 3 {
    ///     // Select the whole chapter.
    /// }
    /// # });
    /// ```
    pub fn clicks(self) -> u32 {
        self.response().clicks()
    }

    /// Places the widget and returns whether it was double-clicked this frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("notes.txt").ghost().double_clicked() {
    ///     // Open the file.
    /// }
    /// # });
    /// ```
    pub fn double_clicked(self) -> bool {
        self.response().double_clicked()
    }

    /// Places the widget and returns whether it got a secondary (right) button press this frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("photo.png").ghost().secondary_clicked() {
    ///     // Select it.
    /// }
    /// # });
    /// ```
    pub fn secondary_clicked(self) -> bool {
        self.response().secondary_clicked
    }

    /// Places the widget and returns whether a middle-button click completed on it this frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("main.rs").ghost().middle_clicked() {
    ///     // Close the tab.
    /// }
    /// # });
    /// ```
    pub fn middle_clicked(self) -> bool {
        self.response().middle_clicked
    }

    /// Places the widget and returns whether the mouse pointer is over it. A touch does not hover.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::CursorIcon;
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Open").hovered() {
    ///     ui.set_cursor(CursorIcon::Pointer);
    /// }
    /// # });
    /// ```
    pub fn hovered(self) -> bool {
        self.response().hovered
    }

    /// Places the widget and returns [`Response::lost_focus`].
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut port = String::new();
    /// # fui::doctest::show(move |ui| {
    /// if ui.text_input(&mut port).lost_focus() {
    ///     // Check the port.
    /// }
    /// # });
    /// ```
    pub fn lost_focus(self) -> bool {
        self.response().lost_focus
    }

    /// Places the widget and returns [`Response::released`].
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut volume = 0.5;
    /// # fui::doctest::show(move |ui| {
    /// if ui.slider(&mut volume, 0.0..=1.0).released() {
    ///     // Play a sample.
    /// }
    /// # });
    /// ```
    pub fn released(self) -> bool {
        self.response().released
    }

    /// Places the widget and returns whether its value changed this frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut dark = false;
    /// # fui::doctest::show(move |ui| {
    /// if ui.switch(&mut dark, "Dark mode").changed() {
    ///     // Apply the setting.
    /// }
    /// # });
    /// ```
    pub fn changed(self) -> bool {
        self.response().changed
    }

    /// Places the widget and returns [`Response::submitted`].
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut query = String::new();
    /// # fui::doctest::show(move |ui| {
    /// if ui.text_input(&mut query).placeholder("Search").submitted() {
    ///     // Search.
    /// }
    /// # });
    /// ```
    pub fn submitted(self) -> bool {
        self.response().submitted
    }

    fn place(&mut self) -> Response {
        let widget = self.widget.take().expect("an element is placed once");
        let outer = (
            self.ui.disabled,
            self.ui.disabled_by_parent,
            self.ui.tooltip_pending,
        );
        self.ui.disabled_by_parent = self.ui.disabled;
        self.ui.disabled |= self.disabled;
        // A widget's inner elements may carry its tooltip, as an icon-only button in a custom
        // widget does.
        self.ui.tooltip_pending |= self.tooltip.is_some();
        let described = self.ui.ctx.access.len();
        let first = self.ui.ctx.tree.nodes.len();
        let focusables = self.ui.ctx.focusables.len();
        let parts = self.ui.ctx.widgets.len();
        let around = std::mem::take(&mut self.ui.ctx.composite);
        let mut response = if self.scoped {
            let id = self.ui.next_id(Kind::Widget);
            self.ui.nested(id, |ui| widget.show(ui))
        } else {
            widget.show(self.ui)
        };
        (
            self.ui.disabled,
            self.ui.disabled_by_parent,
            self.ui.tooltip_pending,
        ) = outer;
        if std::mem::replace(&mut self.ui.ctx.composite, around) {
            let from = (parts, focusables);
            self.ui.take_from_parts(&mut response, from, self.disabled);
        }
        if self.skip_tab {
            let ctx = &mut *self.ui.ctx;
            let skipped = ctx.focusables[focusables..].iter().map(|&(id, _)| id);
            ctx.tab_skipped.extend(skipped);
        }
        // The first node is the widget's box in the container, so layout settings go there.
        if let Some(node) = self.ui.ctx.tree.nodes.get_mut(first) {
            if self.align_self.is_some() {
                node.style.align_self = self.align_self;
            }
            if self.justify_self.is_some() {
                node.style.justify_self = self.justify_self;
            }
            if let Some(priority) = self.layout_priority {
                node.style.layout_priority = priority;
            }
            if let Some(columns) = self.col_span {
                node.style.col_span = columns;
            }
            if let Some(offset) = self.offset {
                node.style.offset = offset;
            }
            if self.margin != Edges::default() {
                node.style.margin = self.margin;
            }
            if self.absolute {
                node.style.absolute = true;
            }
            if self.inset != Inset::default() {
                node.style.inset = self.inset;
            }
        }
        if self.maximize {
            self.ui.ctx.maximize_button = Some(response.id);
        }
        self.describe(response.id, described, first);
        // What only shows something, as plain text does, is not under the pointer by itself. It
        // goes under its own parts, as the links of a paragraph.
        let hit = |&(id, _): &(Id, u32)| id == response.id;
        if self.tooltip.is_some() && !self.ui.ctx.widgets[parts..].iter().any(hit) {
            let ctx = &mut *self.ui.ctx;
            ctx.widgets.insert(parts, (response.id, first as u32));
            ctx.decorations.push((response.id, first as u32));
        }
        if let Some(text) = self.tooltip.take() {
            self.ui.tooltip_range(&response, text, self.tooltip_key);
        }
        response
    }
}

impl<W: Widget> Element<'_, '_, W> {
    /// Applies the accessibility settings to the widget's description, from index `described`
    /// of this frame's. A widget without one, such as a canvas, gets one for its first node.
    fn describe(&mut self, id: Id, described: usize, first: usize) {
        let asked = self.label.is_some()
            || self.aria_description.is_some()
            || self.role.is_some()
            || self.value.is_some()
            || self.range.is_some();
        if !asked {
            return;
        }
        let ctx = &mut *self.ui.ctx;
        let found = ctx.access[described..].iter().rposition(|a| a.is_of(id));
        let at = match found {
            Some(at) => described + at,
            None if first < ctx.tree.nodes.len() => {
                let role = self.role.unwrap_or(accesskit::Role::Image);
                let mut access = crate::access::Access::new(id, first as u32, role);
                access.disabled = self.disabled || self.ui.disabled;
                ctx.access.push(access);
                ctx.access.len() - 1
            }
            None => return,
        };
        let access = &mut ctx.access[at];
        if let Some(role) = self.role {
            access.role = role;
        }
        if let Some(label) = self.label.take() {
            access.label = label;
        }
        if let Some(description) = self.aria_description.take() {
            access.description = description;
        }
        if let Some(value) = self.value.take() {
            access.value = value;
        }
        if let Some(range) = self.range {
            access.numeric = Some(range);
        }
    }
}

impl<W: Widget> Drop for Element<'_, '_, W> {
    fn drop(&mut self) {
        if self.widget.is_some() && !std::thread::panicking() {
            self.place();
        }
    }
}
