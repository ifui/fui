//! 表头绘制与交互：排序列箭头、拖拽调整列宽、键盘可达的分隔条。

use super::*;

impl Ui<'_> {
    /// Declares the header row in `style`: a title or a sort button per column, and a handle
    /// after each resizable one, which writes the dragged width to `widths`. `sort` is the
    /// current sort of a sortable table. Returns the column whose sort button was pressed.
    pub(super) fn table_header(
        &mut self,
        table: Id,
        columns: &[TableColumn<'_>],
        sort: Option<Option<Sort>>,
        widths: &mut [f32],
        style: Style,
    ) -> Option<usize> {
        let muted = self.ctx.theme.muted_foreground;
        let mut sorted = None;
        let room = self.ctx.local_rect_of(table).map(|r| r.w);
        self.open(style, Content::Box);
        for (i, column) in columns.iter().enumerate() {
            let cell = column.cell(widths.get(i).copied().unwrap_or(-1.0));
            let outer = table.with(("column", i));
            let inner = if column.resizable {
                let wrap = Style::row().w(cell.width).min_w(cell.min_width).h_fill();
                let node = self.open(wrap, Content::Box);
                self.ctx.widgets.push((outer, node));
                cell.w(Sizing::FILL)
            } else {
                cell
            };
            if let Some(current) = sort.filter(|_| column.sortable) {
                let direction = current.filter(|s| s.column == i).map(|s| s.direction);
                if self.sort_header(column, inner, direction) {
                    sorted = Some(i);
                }
            } else {
                self.container(inner).children(|ui| {
                    let text = ui.widget_text(column.title).text_sm().font_bold();
                    text.text_color(muted).truncate();
                });
            }
            if column.resizable {
                let edge = self.ctx.local_rect_of(outer);
                let handle = table.with(("resize", i));
                if let Some(width) = self.resize_handle(handle, column.title, edge, room) {
                    widths[i] = width;
                }
                self.ctx.tree.close();
            }
        }
        self.ctx.tree.close();
        sorted
    }

    /// Places the resize handle of the column titled `title`; `edge` is last frame's column and
    /// `room` the table's width. Returns the width while dragged or moved with the keyboard,
    /// negative on double click or Enter.
    fn resize_handle(
        &mut self,
        id: Id,
        title: &str,
        edge: Option<Rect>,
        room: Option<f32>,
    ) -> Option<f32> {
        let t = self.ctx.theme;
        let response = self.respond(id);
        let keys = KeySet::of(&[Key::Left, Key::Right, Key::Enter]);
        let (focused, ring) = self.take_focus(id, keys);
        let active = response.hovered || response.pressed || ring > 0.0;
        let glow = self.ctx.animate(id, 0, if active { 1.0 } else { 0.0 });
        // In the middle of the gap after the column, so that it takes nothing from the title.
        let past = ((COLUMN_GAP + RESIZE_HANDLE) / 2.0).ceil();
        let bar = Style::row().w(RESIZE_HANDLE).px(3).py(4);
        let bar = bar.absolute().top(0).bottom(0).right(-past);
        let node = self.open(bar, Content::Box);
        self.interactive(id, node);
        if !self.disabled {
            self.ctx.grabbers.push(id);
            if response.hovered || response.pressed {
                self.ctx.cursor = CursorIcon::ResizeHorizontal;
            }
        }
        let line = Style::default().fill().rounded(t.radius_sm);
        let line = line.bg(t.border.mix(t.accent, glow)).focus_ring(&t, ring);
        self.open(line, Content::Box);
        self.ctx.tree.close();
        self.ctx.tree.close();
        // A step may take the edge out of view: it is shown again once the column is laid out so.
        if self.local_mut((id, "stepped"), || false, std::mem::take) {
            self.ctx.reveal = Some(id);
        }
        // Steps from the width shown, which is unknown until the column has been laid out.
        let mut stepped = None;
        if let Some(mut width) = edge.map(|r| r.w).filter(|_| focused) {
            for &key in self.ctx.input.widget_keys() {
                width = match key {
                    Key::Left => (width - super::super::resizable::STEP).max(MIN_COLUMN),
                    Key::Right => width + super::super::resizable::STEP,
                    Key::Enter => {
                        stepped = Some(-1.0);
                        break;
                    }
                    _ => continue,
                };
                stepped = Some(width);
            }
        }
        let shown = stepped.filter(|&w| w >= 0.0).or(edge.map(|r| r.w));
        let label = self.push_text(title);
        let disabled = self.disabled;
        let access = self.describe(id, node, accesskit::Role::Splitter);
        (access.label, access.disabled) = (label, disabled);
        access.numeric = shown.map(|w| {
            let most = room.unwrap_or(w).max(w);
            let step = Some(f64::from(super::super::resizable::STEP));
            (f64::from(w), f64::from(MIN_COLUMN), f64::from(most), step)
        });
        if response.double_clicked() {
            return Some(-1.0);
        }
        if stepped.is_some() {
            self.local_mut((id, "stepped"), || false, |kept| *kept = true);
            return stepped;
        }
        let ((x, _), shown) = (self.ctx.local_pointer_for(id)?, edge?.w);
        // The column widens by as far as the pointer moves from where it grabbed, wherever the
        // column's left edge goes meanwhile.
        if self.ctx.input.pressed && self.ctx.hot == Some(id) {
            self.local_mut((id, "grab"), || (x, shown), |kept| *kept = (x, shown));
        }
        if !response.pressed {
            return None;
        }
        let (from, start) = self.local((id, "grab"), || (x, shown));
        let width = start + x - from;
        // A press alone records nothing, so that a column that fills keeps filling.
        ((width - shown).abs() >= 0.5).then(|| width.max(MIN_COLUMN))
    }

    /// Places a sortable header button and returns whether it was pressed.
    fn sort_header(
        &mut self,
        column: &TableColumn<'_>,
        cell: Style,
        direction: Option<SortDirection>,
    ) -> bool {
        let t = self.ctx.theme;
        let id = self.next_id(Kind::Button);
        let response = self.respond(id);
        let (focused, ring) = self.take_focus(id, KeySet::ACTIVATE);
        let pressed = response.clicked || self.activated(focused);
        let hover = (self.ctx).animate(id, 0, if response.hovered { 1.0 } else { 0.0 });
        let mut style = cell.gap(4).rounded(t.radius_sm);
        style = style.focus_ring(&t, ring);
        let node = self.open(style, Content::Box);
        self.interactive(id, node);
        let (icon, arrow) = match direction {
            Some(SortDirection::Descending) => (IconName::ArrowDown, t.foreground),
            Some(SortDirection::Ascending) => (IconName::ArrowUp, t.foreground),
            None => (IconName::ArrowUp, t.muted_foreground.alpha(0.6 * hover)),
        };
        let color = if direction.is_some() {
            t.foreground
        } else {
            t.muted_foreground
        };
        let size = t.font_size_sm;
        // End-aligned columns put the arrow first so the title stays aligned with the numbers.
        let arrow_first = matches!(column.align, Align::End);
        self.nested(id, |ui| {
            if arrow_first {
                ui.icon_leaf(icon, size, arrow);
            }
            ui.widget_text(column.title).text_sm().font_bold().text_color(color).truncate();
            if !arrow_first {
                ui.icon_leaf(icon, size, arrow);
            }
        });
        self.ctx.tree.close();
        let (label, disabled) = (self.push_text(column.title), self.disabled);
        let access = self.describe(id, node, accesskit::Role::ColumnHeader);
        (access.label, access.disabled) = (label, disabled);
        access.sort = direction.map(|d| match d {
            SortDirection::Ascending => accesskit::SortDirection::Ascending,
            SortDirection::Descending => accesskit::SortDirection::Descending,
        });
        pressed
    }
}
