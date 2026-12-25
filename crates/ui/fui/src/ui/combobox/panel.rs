//! 下拉弹层的绘制与命中：选项行、创建行、选中标记、滚动高亮指示与可访问性列表描述。

use super::*;

/// The button removing the `n`th chosen option of the combobox `id`.
pub(super) fn chip_id(id: Id, n: usize) -> Id {
    id.with(("chip", n))
}

/// A chosen option in the field, `height` tall, with the button `id` to remove it unless it is
/// `locked`. Returns whether the button was clicked.
pub(super) fn chip_of(
    ui: &mut Ui<'_>,
    id: Id,
    label: Range<u32>,
    (height, font): (f32, f32),
    locked: bool,
) -> bool {
    let response = ui.respond(id);
    let (t, disabled) = (ui.ctx.theme, ui.disabled);
    let style = Style::row().h(height).pl(6).pr(4).gap(2).bg(t.muted).rounded(t.radius_sm);
    ui.open(if locked { style.pr(6) } else { style }, Content::Box);
    ui.text_leaf_range(label.clone(), font - 1.0, t.foreground, false);
    if locked {
        ui.ctx.tree.close();
        return false;
    }
    let color = if response.hovered {
        t.foreground
    } else {
        t.muted_foreground
    };
    let button = ui.icon_leaf(IconName::Close, font - 2.0, color);
    if !disabled {
        ui.ctx.widgets.push((id, button));
        if response.hovered {
            ui.ctx.cursor = crate::CursorIcon::Pointer;
        }
    }
    ui.ctx.tree.close();
    let clear = ui.push_text(ui.ctx.locale().clear);
    let access = ui.describe(id, button, accesskit::Role::Button);
    (access.label, access.description, access.disabled) = (clear, label, disabled);
    response.clicked && !disabled
}

/// A row of the list that is chosen: an option by its index, or the row creating the typed text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Row {
    Option(usize),
    Create,
}

/// The text of the row creating the typed text, from a pattern with `{text}`.
pub(super) struct Create<'t> {
    pub(super) pattern: &'static str,
    pub(super) text: &'t str,
}

impl Display for Create<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.pattern.split_once("{text}") {
            Some((before, after)) => write!(f, "{before}{}{after}", self.text),
            None => write!(f, "{} {}", self.pattern, self.text),
        }
    }
}

/// The options under the field: `matches` when the typed text filters them, else all of
/// `options`, and after them the row creating the typed text if `state` has its text, shown by
/// `shown` and taking no input once closed. Returns the row clicked this frame.
pub(super) fn panel<V, T: Display>(
    ui: &mut Ui<'_>,
    response: Response,
    matches: Option<&[(usize, Range<u32>)]>,
    options: &[(V, T)],
    state: &mut State,
    (moved, open, shown, off): (bool, bool, f32, (u32, u32)),
    is_chosen: impl Fn(usize) -> bool,
) -> Option<Row> {
    let anchor = response.last_rect;
    let width = ui.ctx.local_rect_of(response.id).map_or(anchor.w, |r| r.w);
    let t = ui.ctx.theme;
    let locale = ui.ctx.locale;
    let mut chosen = None;
    let count = matches.map_or(options.len(), <[_]>::len);
    let create = state.create.clone();
    let rows_len = count + usize::from(create.is_some());
    let style = ui.panel_style(0.0).gap(0).w(width).rounded(t.radius).opacity(shown);
    // An option is a row tall, or its text's line if taller.
    let height = t.row_height.max(ui.glyph_height(t.font_size));
    let layer = |ui: &mut Ui<'_>| {
        let place = Place::Below(anchor).following(response.id);
        ui.float_layer(place, style, true, |ui| {
            let list = ui.peek_id(Kind::Scroll);
            if state.reveal
                && let Some(scroll) = ui.ctx.scroll.get_mut(&list)
                && scroll.viewport > 0.0
            {
                let top = state.active as f32 * height;
                let offset = super::super::list::reveal(
                    scroll.offset,
                    scroll.viewport,
                    top,
                    height + 2.0 * PAD,
                );
                // A fling or wheel glide would carry it off.
                if offset != scroll.offset {
                    scroll.offset = offset;
                    ui.ctx.stop_scrolling(list);
                }
                state.reveal = false;
            }
            let tallest = ui.ctx.theme.taller_rows(LIST_MAX);
            let area = Style::column().w_fill().max_h(tallest).p(PAD).gap(0);
            ui.scroll_area(area, false, ScrollSetup::default(), |ui| {
                if rows_len == 0 {
                    ui.open(Style::row().w_fill().py(12).center(), Content::Box);
                    ui.widget_text(locale.no_results).text_sm().muted();
                    ui.ctx.tree.close();
                }
                let rows_id = list.with("rows");
                let mut rows = ui.begin_culled(rows_id, height);
                // The highlight follows the active row by its key, sliding between rows.
                let active = if state.active < count {
                    let i = match matches {
                        Some(matches) => matches[state.active].0,
                        None => state.active,
                    };
                    (!ui.is_off(off, i)).then_some(Row::Option(i))
                } else if state.active == count && create.is_some() {
                    Some(Row::Create)
                } else {
                    None
                };
                let rect = active.and_then(|_| {
                    let width = ui.ctx.full_rect_of(rows_id)?.w;
                    Some(Rect::new(0.0, state.active as f32 * height, width, height))
                });
                if active.is_some() && rect.is_none() {
                    // The column's width is known once it has been laid out.
                    ui.ctx.settle = true;
                }
                indicator::show(ui, rows_id, active.zip(rect));
                for n in 0..rows_len {
                    if !ui.culled_row(&mut rows, n == state.active) {
                        continue;
                    }
                    if let (true, Some(text)) = (n == count, &create) {
                        // The row after the options is under a key no option has.
                        let row = ui.key(options.len(), |ui| option(ui, text.clone(), false));
                        ui.set_position(n);
                        if row.clicked {
                            chosen = Some(Row::Create);
                        }
                        if row.hovered && moved {
                            state.active = n;
                        }
                        continue;
                    }
                    let (i, text) = match matches {
                        Some(matches) => matches[n].clone(),
                        None => (n, ui.push_text(&options[n].1)),
                    };
                    let (outer, locked) = (ui.disabled, ui.is_off(off, i));
                    ui.disabled |= locked;
                    let row = ui.key(i, |ui| option(ui, text, is_chosen(i)));
                    ui.disabled = outer;
                    ui.set_position(n);
                    if row.clicked {
                        chosen = Some(Row::Option(i));
                    }
                    if row.hovered && moved {
                        state.active = n;
                    }
                }
                ui.end_culled(rows);
            });
        })
    };
    let (_, overlay, node) = ui.inert_unless(open, layer);
    if !open {
        return None;
    }
    ui.describe(overlay, node, accesskit::Role::ListBox);
    ui.set_size(rows_len);
    chosen
}

fn option(ui: &mut Ui<'_>, text: Range<u32>, selected: bool) -> Response {
    let id = ui.next_id(Kind::Button);
    let response = ui.respond(id);
    let t = ui.ctx.theme;
    let disabled = ui.disabled;
    let style = Style::item(&t, 0.0).dimmed(&t, disabled);
    let node = ui.open(style, Content::Box);
    if !disabled {
        ui.ctx.widgets.push((id, node));
    }
    ui.text_leaf_range(text.clone(), t.font_size, t.foreground, false);
    ui.nested(id, |ui| {
        ui.spacer();
        if selected {
            check_mark(ui);
        }
    });
    ui.ctx.tree.close();
    let access = ui.describe(id, node, accesskit::Role::ListBoxOption);
    (access.label, access.selected, access.disabled) = (text, Some(selected), disabled);
    response
}
