//! 单选按钮与单选组项的绘制、选中动画与无障碍状态。

use super::*;

impl<V: PartialEq> Widget for Radio<'_, V> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.next_id(Kind::Radio);
        let disabled = ui.disabled;
        let mut response = ui.respond(id);
        // The type too, as a struct and its first field share an address.
        let address = std::ptr::from_ref::<V>(self.current).addr();
        let key = Id::ROOT.with(("radio-group", address, std::any::type_name::<V>()));
        let pass = ui.ctx.frames;
        let mut group = match ui.ctx.locals.remove(&key) {
            Some((kept, _)) => kept.downcast::<Group>().unwrap_or_default(),
            None => Box::default(),
        };
        // The group's first radio this pass handles the keys, before any target is declared.
        if group.pass != pass {
            group.pass = pass;
            std::mem::swap(&mut group.items, &mut group.last);
            group.items.clear();
            group.was_selected = std::mem::take(&mut group.selected);
            group.target = ui.roving_focus(&group.last, false);
        }
        let (focused, ring) = ui.take_focus(id, KeySet::ACTIVATE);
        let mut selected = *self.current == self.value;
        let target = group.target == Some(id) && !disabled;
        if (response.clicked || ui.activated(focused) || target) && !selected {
            *self.current = self.value;
            (selected, response.changed) = (true, true);
        }
        let theme = ui.ctx.theme;
        let on = ui.ctx.animate(id, 0, if selected { 1.0 } else { 0.0 });
        let hover = ui.ctx.fade(id, 1, response.hovered && !disabled, 1.0);
        let size = theme.font_size + 2.0;
        let style = Style::row().gap(8).dimmed(&theme, disabled);
        let node = ui.open(style, Content::Box);
        if !disabled {
            ui.ctx.widgets.push((id, node));
            let first = !group.was_selected && group.target.is_none() && group.items.is_empty();
            ui.focus_item(id, node, focused || selected || first);
            group.items.push(id);
            group.selected |= selected;
        } else {
            ui.focus_order(id, node);
        }
        ui.ctx.locals.insert(key, (group as Box<dyn std::any::Any>, pass));
        ui.leaf(
            // The ring goes around the circle, not the label.
            Style::default().w(size).h(size).rounded(size / 2.0).focus_ring(&theme, ring),
            (0.0, 0.0),
            Content::Radio { on, hover },
        );
        ui.text_leaf_range(self.text.clone(), theme.font_size, theme.foreground, false);
        ui.ctx.tree.close();
        let access = ui.describe(id, node, accesskit::Role::RadioButton);
        (access.label, access.toggled) = (self.text, Some(selected));
        access.disabled = disabled;
        response
    }
}

impl<V: PartialEq> Widget for RadioItem<'_, V> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let radio = Radio {
            current: self.current,
            value: self.value,
            text: self.text,
        };
        let response = radio.show(ui);
        *self.changed |= response.changed;
        response
    }
}
