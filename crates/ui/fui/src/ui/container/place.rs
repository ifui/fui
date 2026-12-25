//! 容器的布局与绘制：把已配置的容器放入界面并绘制子节点。

use super::*;

impl<'u, 'a> Container<'u, 'a> {
    /// The container takes the pointer if `respond` or it has an interaction look.
    pub(super) fn place<R>(
        &mut self,
        f: impl FnOnce(&mut Ui<'a>) -> R,
        respond: bool,
    ) -> (R, Response) {
        self.placed = true;
        let ui = &mut *self.ui;
        let disabled = ui.disabled;
        let outer = (
            ui.text_color,
            ui.text_size,
            ui.line_height,
            ui.tabular_nums,
            ui.font,
        );
        ui.disabled |= self.disabled;
        ui.tabular_nums = self.tabular_nums.unwrap_or(ui.tabular_nums);
        ui.text_color = self.text_color.or(ui.text_color);
        ui.text_size = self.text_size.or(ui.text_size);
        ui.line_height = self.line_height.or(ui.line_height);
        ui.font = self.font.over(ui.font);
        let states = !(self.hover.is_empty() && self.active.is_empty() && self.focus.is_empty());
        let (result, response) = match self.mode {
            Mode::Plain => {
                let id = ui.next_id(Kind::Container);
                let disabled = ui.disabled;
                let mut response = ui.respond(id);
                let node = ui.open(self.style, Content::Box);
                let outer_scale = ui.subtree_scale;
                let total_scale = (outer_scale * self.child_scale).clamp(MIN_SCALE, MAX_SCALE);
                let local_scale = total_scale / outer_scale;
                let transform = Transform {
                    scale: local_scale,
                    x: self.child_translate.0,
                    y: self.child_translate.1,
                };
                if !transform.is_identity() {
                    ui.ctx.tree.set_child_transform(node, transform);
                    ui.subtree_scale = total_scale;
                }
                if self.col_weights.1 > 0 || self.row_weights.1 > 0 {
                    ui.ctx.tree.set_grid_weights(node, self.col_weights, self.row_weights);
                }
                let (widgets, focusables) = (ui.ctx.widgets.len(), ui.ctx.focusables.len());
                let interactive = respond || states || self.drag_window;
                if interactive && !disabled {
                    ui.ctx.widgets.push((id, node));
                }
                let result = ui.nested(id, f);
                ui.subtree_scale = outer_scale;
                ui.ctx.tree.close();
                if self.drag_window && !disabled {
                    let ctx = &mut *ui.ctx;
                    let inside = ctx.widgets[widgets + 1..].iter().map(|&(w, _)| w);
                    ctx.title_bar_widgets.extend(inside);
                    if ui.ctx.active == Some(id) && ui.ctx.dragged() {
                        (ui.ctx.drag_window, ui.ctx.active) = (true, None);
                    } else if response.double_clicked() {
                        ui.ctx.title_bar_double_click = true;
                    } else if ui.ctx.secondary == Some(id) {
                        ui.ctx.window_menu = ui.ctx.input.pointer;
                    }
                }
                if respond || states {
                    let live = !disabled;
                    response.hovered = live && ui.within(id, widgets, ui.ctx.hovered());
                    let pressed = ui.ctx.active.or(ui.ctx.touched);
                    response.pressed = live && ui.within(id, widgets, pressed);
                }
                if states {
                    let ctx = &mut *ui.ctx;
                    let focused = ctx
                        .focus
                        .is_some_and(|f| ctx.focusables[focusables..].iter().any(|&(w, _)| w == f));
                    let on = |b: bool| if b { 1.0 } else { 0.0 };
                    let hover = ctx.animate(id, 0, on(response.hovered));
                    let active = ctx.animate(id, 1, on(response.pressed));
                    let focus = ctx.animate(id, 2, on(focused));
                    let style = self.hover.blend(self.style, hover);
                    let style = self.active.blend(style, active);
                    let style = self.focus.blend(style, focus);
                    ctx.tree.nodes[node as usize].style = style;
                }
                (result, response)
            }
            Mode::Scroll => {
                let id = ui.peek_id(Kind::Scroll);
                if self.stick_to_end {
                    ui.ctx.sticky.push(id);
                }
                let response = ui.respond(id);
                (
                    ui.scroll_area(self.style, self.both_axes, self.setup, f),
                    response,
                )
            }
            Mode::Overlay(place) => {
                let (result, id, _) = ui.float_layer(place, self.style, true, f);
                (result, ui.respond(id))
            }
        };
        ui.disabled = disabled;
        (
            ui.text_color,
            ui.text_size,
            ui.line_height,
            ui.tabular_nums,
            ui.font,
        ) = outer;
        (result, response)
    }
}
