//! 菜单行的绘制与交互：悬停子菜单切换、键盘选择、图标与描述、快捷键、勾选标记及可访问性描述。

use super::*;

impl<'a> Ui<'a> {
    /// Whether the pointer on the row `id` of a menu acts now, opening its submenu or closing the
    /// open one: once each time it comes onto the row, and at once while no submenu is open.
    /// While another is open, a move onto the row switches at once unless it is heading for the
    /// open panel through the triangle from the open row, where it is deferred up to
    /// [`TRAVEL_LIMIT`]; a pointer resting on the row takes over after [`SWITCH_DELAY`].
    pub(super) fn menu_hover_acts(&mut self, id: Id) -> bool {
        let (ctx, Some(scope)) = (&mut *self.ctx, &mut self.menu) else {
            return false;
        };
        scope.hovered = Some(id);
        let open = scope.state.open;
        if open == Some(id)
            && let Some(at) = ctx.input.pointer
        {
            // The last point on the open row, from which the pointer heads for its panel.
            scope.state.anchor = Some(at);
        }
        if scope.state.acted == Some(id) || ctx.input.down {
            return false;
        }
        if open.is_some_and(|open| open != id) {
            let (now, since) = (ctx.now(), ctx.hot_since);
            let moved = ctx.pointer_step().filter(|&(dx, dy)| dx != 0.0 || dy != 0.0);
            // The last move, when it was since the pointer came onto this row, and how long ago.
            let last = ctx.pointer_move().filter(|&(at, _)| since.is_none_or(|since| at >= since));
            let step = moved.or_else(|| last.map(|(_, step)| step));
            let heading = step.is_some_and(|step| {
                match (
                    ctx.input.pointer,
                    scope.state.anchor,
                    scope.state.panel.and_then(|panel| ctx.full_rect_of(panel)),
                ) {
                    (Some(to), Some(anchor), Some(panel)) => {
                        heading_to_panel(anchor, panel, (to.0 - step.0, to.1 - step.1), to)
                    }
                    _ => false,
                }
            });
            let rest = last.map_or(Duration::ZERO, |(at, _)| now.saturating_duration_since(at));
            if heading
                && rest < SWITCH_DELAY
                && let Some(since) = since
                && now < since + TRAVEL_LIMIT
            {
                // Still on the way: keep it open, and check again if the pointer pauses or the
                // limit passes.
                ctx.wake_at(now + (SWITCH_DELAY - rest));
                ctx.wake_at(since + TRAVEL_LIMIT);
                return false;
            }
            // Not heading for the panel: a move switches at once, while a pointer resting on the
            // row takes over after the delay.
            if moved.is_none()
                && let Some(at) = since.map(|since| since + SWITCH_DELAY)
                && now < at
            {
                ctx.wake_at(at);
                return false;
            }
        }
        scope.state.acted = Some(id);
        true
    }

    pub(in crate::ui) fn menu_row(&mut self, row: MenuRow) -> Response {
        let ui = self;
        let id = ui.next_id(Kind::Button);
        let disabled = ui.disabled;
        let mut response = ui.respond(id);
        let t = ui.ctx.theme;
        // Arrows move focus between items; Space or Enter chooses, and Right opens a submenu.
        let focused = ui.ctx.focus == Some(id) && !disabled;
        if focused {
            if let Some(scope) = &mut ui.menu {
                scope.focused = Some(id);
            }
            let keys = if row.submenu.is_some() {
                KeySet::ACTIVATE.union(KeySet::of(&[Key::Right]))
            } else {
                KeySet::ACTIVATE
            };
            ui.ctx.claim_keys(keys);
        }
        if ui.activated(focused) || ui.menu_released_on(&response) {
            response.activate();
        }
        // Resting on another row closes an open submenu.
        if row.submenu.is_none()
            && !disabled
            && response.hovered
            && ui.menu_hover_acts(id)
            && let Some(scope) = &mut ui.menu
        {
            scope.state.open = None;
            scope.state.panel = None;
            scope.state.anchor = None;
        }
        let color = if row.danger { t.danger } else { t.foreground };
        let mut style = Style::item(&t, 0.0).dimmed(&t, disabled);
        if row.description.is_some() {
            // Two lines need room above and below that one line gets from the row height.
            style = style.py(6);
        }
        let node = ui.open(style, Content::Box);
        if !disabled {
            ui.ctx.widgets.push((id, node));
            ui.ctx.menu_items.push((id, node));
        }
        ui.nested(id, |ui| {
            let icon_size = t.font_size + 2.0;
            if let Some(icon) = row.icon {
                ui.menu_icons.1 = true;
                ui.icon_slot(&icon, icon_size, color);
            } else if ui.menu_icons.0 {
                ui.leaf(
                    Style::default().w(icon_size).h(icon_size),
                    (0.0, 0.0),
                    Content::Box,
                );
            }
            match row.description.clone() {
                Some(description) => {
                    ui.open(Style::column().gap(1), Content::Box);
                    ui.text_leaf_range(row.text.clone(), t.font_size, color, false);
                    let muted = t.muted_foreground;
                    ui.text_leaf_range(description, t.font_size_sm, muted, false);
                    ui.ctx.tree.close();
                }
                None => {
                    ui.text_leaf_range(row.text.clone(), t.font_size, color, false);
                }
            }
            ui.spacer();
            if let Some(shortcut) = row.shortcut {
                // Apart from the longest text.
                ui.leaf(Style::default().w(SHORTCUT_GAP), (0.0, 0.0), Content::Box);
                let muted = t.muted_foreground;
                ui.text_leaf(shortcut, t.font_size_sm, muted, false);
            }
            if row.submenu.is_some() {
                ui.leaf(Style::default().w(SHORTCUT_GAP), (0.0, 0.0), Content::Box);
                ui.chevron(ARROW, 0.0);
                ui.part_of_parent();
            }
            // An item switched off keeps the room of its check, so that nothing moves.
            let check = row.checked == Some(true) || row.toggled == Some(true);
            if check {
                check_mark(ui);
            } else if row.toggled.is_some() {
                let (w, h) = CHECK;
                ui.leaf(Style::default().w(w).h(h), (0.0, 0.0), Content::Box);
            }
        });
        ui.ctx.tree.close();
        let role = match (row.checked, row.toggled) {
            (Some(_), _) => accesskit::Role::ListBoxOption,
            (None, Some(_)) => accesskit::Role::MenuItemCheckBox,
            (None, None) => accesskit::Role::MenuItem,
        };
        let access = ui.describe(id, node, role);
        (access.label, access.selected) = (row.text, row.checked);
        access.toggled = row.toggled;
        access.expanded = row.submenu;
        if let Some(description) = row.description {
            access.description = description;
        }
        access.disabled = disabled;
        access.shortcut = row.shortcut;
        if response.clicked {
            // Toggled items and submenu triggers leave the menu open.
            ui.chosen |= row.toggled.is_none() && row.submenu.is_none();
            if let Some(action) = row.action {
                ui.ctx.trigger(action);
            }
        }
        response
    }
}
