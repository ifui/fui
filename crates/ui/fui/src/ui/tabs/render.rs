//! 标签栏的绘制与交互细节：单个标签、关闭按钮和滑动指示条。

use super::*;

impl Ui<'_> {
    /// Scrolls the tab bar `list` to show the tab `selected` once the selection moves, or the
    /// tab's place or width or the bar's width change. Scrolled elsewhere by the user since, it
    /// stays.
    pub(super) fn show_tab(&mut self, strip: Id, list: Id, selected: Option<Id>, pad: f32) {
        let Some(tab) = selected else {
            return;
        };
        let (Some(bar), Some(rect), Some(row)) = (
            self.ctx.local_rect_of(list),
            self.ctx.local_rect_of(tab),
            self.ctx.local_rect_of(strip),
        ) else {
            // Not laid out yet: the next pass shows it.
            self.ctx.relayout = true;
            return;
        };
        // The tab's place within the scrolled row, which scrolling does not change.
        let seen = (tab, [rect.x - row.x, rect.w, bar.w]);
        let same = |a: &[f32; 3], b: &[f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01);
        let shown = self.local_mut(
            (list, "shown"),
            || None,
            |shown: &mut Option<(Id, [f32; 3])>| {
                let known = shown.is_some_and(|(id, at)| id == seen.0 && same(&at, &seen.1));
                if !known {
                    *shown = Some(seen);
                }
                known
            },
        );
        if shown {
            return;
        }
        let (left, right) = (bar.x + pad, bar.right() - pad);
        let by = (rect.right() - right).max(0.0).min(rect.x - left);
        if let Some(state) = self.ctx.scroll.get_mut(&strip) {
            state.offset = (state.offset + by).max(0.0);
        }
    }
}

/// One tab. Its own fill or line shows only until the list's mark `slides`: in the first frame,
/// before the tabs are laid out.
/// A tab, dimmed on its own with `dim`, and a button to close it with `closable`. Returns its
/// response and whether the button was clicked.
pub(super) fn tab(
    ui: &mut Ui<'_>,
    text: Range<u32>,
    (active, line, slides): (bool, bool, bool),
    (dim, closable): (bool, bool),
) -> (Response, bool) {
    let id = ui.next_id(Kind::Button);
    let disabled = ui.disabled;
    let response = ui.respond(id);
    let t = ui.ctx.theme;
    let on = ui.ctx.animate(id, 0, if active { 1.0 } else { 0.0 });
    let hover = ui.ctx.animate(id, 1, if response.hovered { 1.0 } else { 0.0 });
    let mut style = Style::row().px(t.spacing * 1.5).center().gap(CLOSE_GAP);
    if line {
        // Equal padding above the line keeps the text centered.
        style = Style::column().px(t.spacing * 1.5).pt(LINE).items_center();
    } else if !slides {
        style = style.rounded(t.radius_sm).bg(t.surface.alpha(on));
        if on > 0.0 {
            style = style.shadow(4, 1, t.shadow.alpha(t.shadow.a * on));
        }
    }
    let style = if closable { style.pr(5) } else { style };
    let node = ui.open(style.dimmed(&t, dim), Content::Box);
    // A disabled tab keeps its place for the bar to show it, and takes no pointer.
    ui.widget(id, node, disabled);
    let mut pressed = false;
    let color = t.muted_foreground.mix(t.foreground, hover).mix(t.foreground, on);
    let mut label = |ui: &mut Ui<'_>| {
        ui.text_leaf_range(text.clone(), t.font_size, color, false);
        if closable {
            pressed = close_button(ui, id.with("close"));
        }
    };
    if line {
        ui.open(Style::row().h_fill().center().gap(CLOSE_GAP), Content::Box);
        label(ui);
        ui.ctx.tree.close();
        let shown = if slides { 0.0 } else { on };
        let mark = Style::default()
            .w_fill()
            .h(LINE)
            .bg(t.foreground.alpha(shown))
            .rounded(LINE / 2.0);
        ui.leaf(mark, (0.0, 0.0), Content::Rule);
    } else {
        label(ui);
    }
    ui.ctx.tree.close();
    let access = ui.describe(id, node, accesskit::Role::Tab);
    (access.label, access.selected, access.disabled) = (text, Some(active), disabled);
    access.shortcut = closable.then(|| Shortcut::new(Key::Delete));
    (response, pressed)
}

/// The button closing a tab, a part of it: assistive technology hears of closing as the tab's
/// Delete key. Returns whether it was clicked, with either button.
pub(super) fn close_button(ui: &mut Ui<'_>, id: Id) -> bool {
    let response = ui.respond(id);
    let t = ui.ctx.theme;
    let hover = ui.ctx.animate(id, 0, f32::from(response.hovered));
    let style = Style::row().w(CLOSE).h(CLOSE).center().rounded(t.radius_sm);
    let node = ui.open(style.bg(t.foreground.alpha(0.08 * hover)), Content::Box);
    if !ui.disabled {
        ui.ctx.widgets.push((id, node));
        if response.hovered {
            ui.ctx.cursor = crate::CursorIcon::Pointer;
        }
    }
    let color = t.muted_foreground.mix(t.foreground, hover);
    ui.icon_leaf(IconName::Close, t.font_size - 2.0, color);
    ui.ctx.tree.close();
    response.clicked || response.middle_clicked
}
