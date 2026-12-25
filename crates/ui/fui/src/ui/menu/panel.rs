//! 菜单面板与作用域状态：面板外观和层级、菜单主体、图标的预留宽度，以及跨帧保存的子菜单状态。

use super::*;

impl<'a> Ui<'a> {
    /// A menu panel at `place`, with `style` adjusting the default. Returns `f`'s result and
    /// whether an item was chosen or Left/Right was handled by a submenu. That choice does not
    /// count for an outer popover or menu unless the caller propagates it.
    pub(in crate::ui) fn menu_panel<R>(
        &mut self,
        place: impl Into<OverlayPlace>,
        style: impl FnOnce(Style) -> Style,
        role: accesskit::Role,
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> (R, MenuOutcome) {
        let radius = self.ctx.theme.radius;
        let style = style(self.panel_style(4.0).gap(0).rounded(radius));
        let mut slot = None;
        let mut f = Some(f);
        let outcome = self.menu_panel_inner(place.into(), style, role, &mut |ui| {
            if let Some(f) = f.take() {
                slot = Some(f(ui));
            }
        });
        (slot.expect("menu panel body always runs"), outcome)
    }

    pub(super) fn menu_panel_inner(
        &mut self,
        place: OverlayPlace,
        style: Style,
        role: accesskit::Role,
        f: &mut dyn FnMut(&mut Ui<'a>),
    ) -> MenuOutcome {
        let outer = std::mem::take(&mut self.chosen);
        let panel_id = self.peek_id(Kind::Overlay);
        // Whether an item has an icon is known once the items are declared: the others then keep
        // room for one, so that every text starts at the same place.
        let key = (panel_id, "icons");
        let reserve = self.local(key, || false);
        let icons = std::mem::replace(&mut self.menu_icons, (reserve, false));
        let (((), id, node), scope) =
            self.menu_scope(panel_id, |ui| ui.menu_body(panel_id, place, style, f));
        let (_, seen) = std::mem::replace(&mut self.menu_icons, icons);
        if seen != reserve {
            self.local_mut(key, || false, |kept| *kept = seen);
            self.ctx.relayout = true;
        }
        self.describe(id, node, role);
        MenuOutcome {
            chosen: std::mem::replace(&mut self.chosen, outer),
            left_consumed: scope.left_consumed,
            right_consumed: scope.right_consumed,
        }
    }

    /// A menu panel's body: its rows in a column with the moving highlight behind them.
    pub(in crate::ui) fn menu_body<R>(
        &mut self,
        scope: Id,
        place: impl Into<OverlayPlace>,
        style: Style,
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> (R, Id, u32) {
        let gap = style.gap;
        let rows = scope.with("menu rows");
        self.panel_layer(place, style, FLOAT_GAP, |ui| {
            let node = ui.open(Style::column().w_fill().gap(gap), Content::Box);
            ui.widget(rows, node, true);
            let active = ui.menu.as_ref().and_then(|scope| scope.state.active);
            let rect = active.and_then(|row| content_rect(ui, rows, row));
            indicator::show(ui, scope, active.zip(rect));
            let result = f(ui);
            ui.ctx.tree.close();
            result
        })
    }

    /// Runs `f` with the submenus of the panel `panel`, kept between frames, and returns what
    /// they did this pass.
    pub(in crate::ui) fn menu_scope<R>(
        &mut self,
        panel: Id,
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> (R, MenuScope) {
        let key = (panel, "menu");
        let before = self.local(key, MenuState::default);
        let scope = MenuScope {
            state: before,
            hovered: None,
            focused: None,
            left_consumed: false,
            right_consumed: false,
        };
        let outer = self.menu.replace(scope);
        let result = f(self);
        let mut scope = std::mem::replace(&mut self.menu, outer).unwrap_or(scope);
        // A row acts once each time the pointer comes onto it.
        scope.state.acted = scope.state.acted.filter(|&row| scope.hovered == Some(row));
        // Leaving the panel, the pointer no longer travels from the open row toward its submenu.
        let inside = match (self.ctx.input.pointer, self.ctx.full_rect_of(panel)) {
            (Some((x, y)), Some(rect)) => rect.contains(x, y),
            _ => false,
        };
        if !inside {
            scope.state.anchor = None;
        }
        let pointer = self.ctx.input.pointer;
        let moved = pointer != before.pointer;
        // The pointer takes over when it moves onto a row; otherwise keyboard focus does.
        let active = match moved {
            true => scope.hovered.or(scope.focused),
            false => scope.focused.or(scope.hovered),
        }
        .or(scope.state.open);
        scope.state.active = active;
        scope.state.pointer = pointer;
        if scope.state.open != before.open || scope.state.active != before.active {
            self.ctx.settle = true;
        }
        if scope.state != before {
            self.local_mut(key, MenuState::default, |kept| *kept = scope.state);
        }
        if let Some(outer) = &mut self.menu {
            outer.left_consumed |= scope.left_consumed;
            outer.right_consumed |= scope.right_consumed;
        }
        (result, scope)
    }
}
