//! 开关组单项的构建器与绘制交互：图标与图标模式。

use super::*;

impl<V: PartialEq> Element<'_, '_, ToggleItem<'_, '_, V>> {
    /// The icon before the text.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # let mut view = Some(0);
    /// # fui::doctest::show(move |ui| {
    /// ui.toggle_group(&mut view).children(|group| {
    ///     group.item(0, "List").icon(IconName::List);
    ///     group.item(1, "Images").icon(IconName::Image);
    /// });
    /// # });
    /// ```
    pub fn icon(self, icon: impl Into<IconSource>) -> Self {
        self.with(|item| item.face.icon = Some(icon.into()))
    }

    /// Shows only the icon, in a square. The text still names the toggle to screen readers; add
    /// a [tooltip](Element::tooltip) for everyone else.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # let mut view = Some(0);
    /// # fui::doctest::show(move |ui| {
    /// ui.toggle_group(&mut view).outline().children(|group| {
    ///     group.item(0, "List").icon(IconName::List).icon_only().tooltip("List");
    ///     group.item(1, "Images").icon(IconName::Image).icon_only().tooltip("Images");
    /// });
    /// # });
    /// ```
    pub fn icon_only(self) -> Self {
        self.with(|item| item.face.icon_only = true)
    }
}

impl<V: PartialEq> Widget for ToggleItem<'_, '_, V> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let ToggleItem {
            chosen,
            changed,
            roving,
            value,
            mut face,
        } = self;
        // One Tab stop for the group: the focused item, else the first pressed one of last
        // frame, else the first.
        let id = ui.peek_id(crate::ui::Kind::Button);
        let first = roving.stop.is_none() && roving.items.is_empty();
        face.tab_stop = ui.ctx.focus == Some(id) || roving.stop == Some(id) || first;
        let mut pressed = false;
        let response = face.show(ui, |clicked| {
            *changed |= clicked;
            pressed = match chosen {
                Chosen::One(current) => {
                    let pressed = current.as_ref() == Some(&value);
                    if clicked {
                        **current = (!pressed).then_some(value);
                    }
                    pressed != clicked
                }
                Chosen::Many(values) => {
                    let at = values.iter().position(|v| *v == value);
                    match (clicked, at) {
                        (true, Some(at)) => drop(values.remove(at)),
                        (true, None) => values.push(value),
                        (false, _) => {}
                    }
                    at.is_some() != clicked
                }
            };
            pressed
        });
        if ui.disabled {
            return response;
        }
        roving.items.push(id);
        if pressed && roving.pressed.is_none() {
            roving.pressed = Some(id);
        }
        response
    }
}
