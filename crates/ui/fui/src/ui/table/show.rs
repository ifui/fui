//! 表格的展示流程：布局列宽、表头、行内容、空状态与响应汇总。

use super::*;

impl<'u, 'a> Table<'u, 'a> {
    /// Places the table.
    ///
    /// `row` declares visible cells in column order with [`TableRow::text`] and [`TableRow::cell`].
    ///
    /// A click or secondary click selects a row; double click or Enter activates it. Arrows, Page
    /// Up, Page Down, Home and End move the selection; with no row selected, Down, Page Down and
    /// Home go to the first row, and Up, Page Up and End to the last, as in a list box. Any
    /// selection change scrolls into view.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{IconName, TableColumn};
    /// # let names = ["Alpha", "Beta", "Gamma"];
    /// # fui::doctest::show(move |ui| {
    /// let columns = [TableColumn::new("Name"), TableColumn::new("").w(40)];
    /// let table = ui.table(&columns, names.len()).show(|row, i| {
    ///     row.text(names[i]);
    ///     row.cell(|ui| {
    ///         ui.icon(IconName::Star);
    ///     });
    ///     row.tooltip(format_args!("Item {}", i + 1));
    /// });
    /// if let Some(i) = table.activated() {
    ///     // Double-click or Enter opens names[i].
    /// }
    /// # });
    /// ```
    pub fn show(self, mut row: impl FnMut(&mut TableRow<'_, 'a>, usize)) -> TableResponse {
        let Table {
            ui,
            columns,
            rows,
            row_height,
            height,
            selected: bound,
            mut selection,
            sort,
            mut column_widths,
            setup,
        } = self;
        let theme = ui.ctx.theme;
        let table = ui.next_id(Kind::Table);
        let mut selected = match bound.as_deref() {
            Some(&row) => row,
            None => ui.local((table, "selected"), || None::<usize>),
        };
        // A row past the end is gone; should rows come back, that index is another record.
        let dropped = selected.is_some_and(|row| row >= rows);
        if dropped {
            selected = None;
        }
        let keys = [
            Key::Up,
            Key::Down,
            Key::PageUp,
            Key::PageDown,
            Key::Home,
            Key::End,
            Key::Enter,
        ];
        let mut keys = KeySet::of(&keys);
        if selection.is_some() {
            keys = keys.union(KeySet::of(&[Key::SelectAll]));
        }
        // Columns wider than the table scroll across, which Left and Right then do.
        let across = across(table);
        let wide = ui.ctx.scroll.get(&across).is_some_and(|state| state.overflows());
        if wide {
            keys = keys.union(KeySet::of(&[Key::Left, Key::Right]));
        }
        let (focused, ring) = ui.take_focus(table, keys);
        if focused && wide {
            let step: f32 = (ui.ctx.input.widget_keys().iter())
                .map(|key| match key {
                    Key::Left => -ACROSS_STEP,
                    Key::Right => ACROSS_STEP,
                    _ => 0.0,
                })
                .sum();
            if step != 0.0
                && let Some(state) = ui.ctx.scroll.get_mut(&across)
            {
                let end = (state.extent - state.viewport).max(0.0);
                state.offset = (state.offset + step).clamp(0.0, end);
                ui.ctx.stop_scrolling(across);
            }
        }
        let mut response = ui.respond(table);
        let before = selected;
        // The rows' positions are kept under the table's own id, so that its response reads and
        // sets them.
        let viewport = ui.ctx.scroll.get(&table).map(|state| state.viewport);
        let page = viewport.map_or(1, |h| ((h / row_height).floor() as usize).max(1));
        let (moved, mut activated, select_all) = match focused && rows > 0 {
            true => navigate(ui.ctx.input.widget_keys(), before, rows, page),
            false => (None, None, false),
        };
        // Shift selects from the anchor, the row last selected without Shift, to the target.
        let (shift, command) = (ui.ctx.input.shift, ui.ctx.input.command);
        let mut anchor = ui.local((table, "anchor"), || None::<usize>).filter(|&row| row < rows);
        let mut selection_changed = false;
        if let Some(set) = selection.as_deref_mut() {
            // Rows that are gone are at the end: found without a walk of every selected row.
            if set.last().is_some_and(|&last| last >= rows) {
                set.split_off(&rows);
                selection_changed = true;
            }
            if let Some(row) = moved {
                let from = if shift { anchor.unwrap_or(row) } else { row };
                selection_changed |= select_range(set, from.min(row)..=from.max(row));
                if !shift {
                    anchor = Some(row);
                }
            }
            if select_all && rows > 0 {
                selection_changed |= select_range(set, 0..=rows - 1);
            }
        }
        let highlighted = moved.or(before);
        let seen = ui.local((table, "seen"), || None::<usize>);
        let reveal = moved.or(highlighted.filter(|_| highlighted != seen));
        // Header, separator, rows, the frame's own edges, and room for a bar across that keeps
        // its own, or that has no rows to lie over.
        let across_bar = ScrollSetup {
            gutter: setup.gutter || rows == 0,
            ..setup
        };
        let bar = across_bar.make_room(Style::default(), false, wide).padding.bottom;
        let fitted = (rows + 1) as f32 * row_height + 3.0 + bar;
        let tallest = ui.ctx.theme.taller_rows(MAX_HEIGHT);
        let height = height.unwrap_or(Sizing::Fixed(fitted.min(tallest)));
        let disabled = ui.disabled;
        let frame = Style::column()
            .w_fill()
            .h(height)
            .p(1)
            .border(1, theme.border)
            .rounded(theme.radius)
            .focus_ring(&theme, ring)
            .dimmed(&theme, disabled);
        let node = ui.open(frame, Content::Box);
        ui.ctx.widgets.push((table, node));
        let row_style = Style::row().w_fill().px(COLUMN_GAP).gap(COLUMN_GAP);
        let (mut clicked, mut secondary, mut hovered) = (None, None, None);
        let mut sorted = None;
        // Taken out here and put back at the end to avoid allocating.
        let mut widths = match column_widths.as_deref_mut() {
            Some(bound) => std::mem::take(bound),
            None => ui.local_mut((table, "widths"), Vec::<f32>::new, std::mem::take),
        };
        if widths.len() != columns.len() && columns.iter().any(|c| c.resizable) {
            widths.resize(columns.len(), -1.0);
        }
        ui.nested(table, |ui| {
            if let Some(row) = reveal.filter(|&row| row < rows)
                && let Some(state) = ui.ctx.scroll.get_mut(&table)
            {
                let top = row as f32 * row_height;
                let offset =
                    super::super::list::reveal(state.offset, state.viewport, top, row_height);
                // A fling or wheel glide would carry it off.
                if offset != state.offset {
                    state.offset = offset;
                    ui.ctx.stop_scrolling(table);
                }
            }
            let current = sort.as_deref().copied();
            let content = content_width(columns, &widths);
            // The header scrolls across with the rows. A column, so that clipping it does not
            // keep its content from sizing a table.
            let offset = ui.scroll_state(across, ui.has_corner(table)).offset;
            let band = Style {
                clip: true,
                ..setup.make_room(Style::column().w_fill().h(row_height), true, false)
            };
            let band = ui.open(band, Content::Box);
            let scale = ui.effective_scale();
            ui.ctx.tree.nodes[band as usize].scroll = (scroll_px(offset, scale), 0);
            ui.pan(band);
            ui.ctx.followers.push((table, band));
            let header = row_style.h(row_height).min_w(content);
            sorted = ui.table_header(table, columns, current, &mut widths, header);
            ui.ctx.tree.close();
            if !disabled {
                ui.focus_order(table, node);
            }
            ui.separator();
            let list = Style::column().fill();
            let shown = Rows {
                count: rows,
                height: RowHeight::Fixed(row_height),
                key: None,
                stick_to_end: false,
                sideways: Some((table, content_width(columns, &widths))),
            };
            ui.virtual_list(shown, list, setup, false, |ui, index| {
                let id = ui.next_id(Kind::Row);
                let hit = ui.respond(id);
                if hit.clicked {
                    clicked = Some(index);
                }
                if hit.double_clicked() {
                    activated = Some(index);
                }
                if hit.secondary_clicked {
                    secondary = Some(index);
                }
                if hit.hovered {
                    hovered = Some(index);
                }
                response.hovered |= hit.hovered;
                response.pressed |= hit.pressed;
                response.merge_clicks(&hit);
                response.secondary_clicked |= hit.secondary_clicked;
                response.middle_clicked |= hit.middle_clicked;
                if !disabled && ui.ctx.input.pressed && ui.ctx.hot == Some(id) {
                    (ui.ctx.focus, ui.ctx.focus_claimed) = (Some(table), true);
                    ui.ctx.focus_visible = false;
                }
                let hover = (ui.ctx).animate(id, 0, if hit.hovered { 1.0 } else { 0.0 });
                let on = match selection.as_deref() {
                    Some(set) => set.contains(&index),
                    None => highlighted == Some(index),
                };
                let background = if on {
                    theme.accent.alpha(0.14)
                } else {
                    theme.muted.alpha(hover)
                };
                let node = ui.open(row_style.h_fill().bg(background), Content::Box);
                ui.ctx.widgets.push((id, node));
                ui.nested(id, |ui| {
                    let mut cells = TableRow {
                        ui,
                        columns,
                        widths: &widths,
                        column: 0,
                        open: None,
                        hit,
                    };
                    row(&mut cells, index);
                    cells.finish();
                });
                ui.ctx.tree.close();
                let access = ui.describe(id, node, accesskit::Role::Row);
                access.selected = Some(on);
            });
        });
        ui.ctx.tree.close();
        match column_widths {
            Some(bound) => *bound = widths,
            None => ui.local_mut((table, "widths"), Vec::<f32>::new, |kept| *kept = widths),
        }
        ui.describe(table, node, accesskit::Role::Table);
        let chosen = clicked.or(secondary).or(moved);
        if let Some(row) = chosen {
            selected = Some(row);
        }
        match bound {
            Some(bound) => *bound = selected,
            None => ui.local_mut((table, "selected"), || None::<usize>, |s| *s = selected),
        }
        if let Some(set) = selection {
            let clicks = (clicked, secondary, command, shift);
            selection_changed |= select_clicked(set, clicks, &mut anchor);
        }
        ui.local_mut((table, "anchor"), || None::<usize>, |a| *a = anchor);
        // Recorded once the scroll area exists, so a first-frame selection scrolls in next frame.
        if viewport.is_some() {
            ui.local_mut((table, "seen"), || None::<usize>, |seen| *seen = selected);
        }
        response.changed = (chosen.is_some() && chosen != before) || dropped || selection_changed;
        let mut sort_changed = false;
        if let (Some(column), Some(sort)) = (sorted, sort) {
            *sort = Sort::toggled(*sort, column);
            sort_changed = true;
        }
        TableResponse {
            response,
            activated,
            hovered,
            sort_changed,
        }
    }
}

/// Follows the keys of a focused table from the row `before`: returns the row moved to, the
/// row Enter activates, and whether everything is to be selected. `page` is the rows a page
/// key steps over.
fn navigate(
    keys: &[Key],
    before: Option<usize>,
    rows: usize,
    page: usize,
) -> (Option<usize>, Option<usize>, bool) {
    let (mut moved, mut activated, mut select_all) = (None, None, false);
    for &key in keys {
        let current = moved.or(before);
        moved = Some(match key {
            Key::Down => current.map_or(0, |row| (row + 1).min(rows - 1)),
            Key::Up => current.map_or(rows - 1, |row| row.saturating_sub(1)),
            Key::PageDown => current.map_or(0, |row| (row + page).min(rows - 1)),
            Key::PageUp => current.map_or(rows - 1, |row| row.saturating_sub(page)),
            Key::Home => 0,
            Key::End => rows - 1,
            Key::Enter => {
                activated = current;
                continue;
            }
            Key::SelectAll => {
                select_all = true;
                continue;
            }
            _ => continue,
        });
    }
    (moved, activated, select_all)
}

/// Updates a multiple selection for this frame's click: the row clicked, the row clicked with
/// the secondary button, and whether Command and Shift were held. `anchor` is the row a Shift
/// click selects from. Returns whether the selection changed.
fn select_clicked(
    set: &mut BTreeSet<usize>,
    (clicked, secondary, command, shift): (Option<usize>, Option<usize>, bool, bool),
    anchor: &mut Option<usize>,
) -> bool {
    if let Some(row) = clicked {
        if command {
            if !set.remove(&row) {
                set.insert(row);
            }
            *anchor = Some(row);
            return true;
        }
        if shift {
            let from = anchor.unwrap_or(row);
            return select_range(set, from.min(row)..=from.max(row));
        }
        *anchor = Some(row);
        return select_range(set, row..=row);
    }
    // A secondary click inside the selection keeps it for a context menu.
    if let Some(row) = secondary.filter(|row| !set.contains(row)) {
        *anchor = Some(row);
        return select_range(set, row..=row);
    }
    false
}

/// Makes `set` exactly `range` and returns whether it changed. Does not allocate if unchanged.
fn select_range(set: &mut BTreeSet<usize>, range: RangeInclusive<usize>) -> bool {
    let (first, last) = (*range.start(), *range.end());
    // Distinct rows from `first` to `last`, as many as the range holds, are all of it.
    let same =
        set.first() == Some(&first) && set.last() == Some(&last) && set.len() == last - first + 1;
    if !same {
        set.clear();
        set.extend(range);
    }
    !same
}
