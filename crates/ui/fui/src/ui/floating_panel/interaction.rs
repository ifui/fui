//! 浮动面板的标题栏、移动与缩放交互，以及拉伸方向的边界计算。

use super::*;

impl<'a> Ui<'a> {
    /// Moves the panel with a press held on its title bar, or with the arrow keys while `focused`,
    /// which with Shift resize it.
    pub(super) fn panel_moved(&mut self, id: Id, title_id: Id, focused: bool, placed: &mut Placed) {
        let response = self.respond(title_id);
        let Some(whole) = placed.whole else {
            return;
        };
        let extent = (whole.w, whole.h);
        if let Some((x, y)) = self.ctx.input.pointer {
            // Where on the bar it was taken, so that the panel does not jump to the pointer.
            if self.ctx.input.pressed && self.ctx.hot == Some(title_id) {
                let grab = (x - whole.x, y - whole.y);
                self.local_mut((id, "grab"), || grab, |kept| *kept = grab);
            }
            if response.pressed {
                let grab = self.local((id, "grab"), || (0.0, 0.0));
                placed.at = placed.inside((x - grab.0, y - grab.1), extent);
            }
        }
        if !focused {
            return;
        }
        let shift = self.ctx.input.shift;
        for &key in self.ctx.input.widget_keys() {
            let (dx, dy) = match key {
                Key::Left => (-STEP, 0.0),
                Key::Right => (STEP, 0.0),
                Key::Up => (0.0, -STEP),
                Key::Down => (0.0, STEP),
                _ => continue,
            };
            match placed.size.filter(|_| shift) {
                Some((w, h)) => {
                    let (min, window) = (placed.min, placed.window);
                    let (_, w) = stretch(1, (placed.at.0, w), dx, (min.0, window.0));
                    let (_, h) = stretch(1, (placed.at.1, h), dy, (min.1, window.1));
                    placed.size = Some((w, h));
                }
                None => placed.at = placed.inside((placed.at.0 + dx, placed.at.1 + dy), extent),
            }
        }
    }

    /// Resizes the panel with a press held on one of its edges or corners.
    pub(super) fn panel_resized(&mut self, id: Id, placed: &mut Placed) {
        for (name, (sx, sy), cursor) in HANDLES {
            let handle = id.with(name);
            let response = self.respond(handle);
            if response.hovered || response.pressed {
                self.ctx.cursor = cursor;
            }
            let (Some((x, y)), Some(whole)) = (self.ctx.input.pointer, placed.whole) else {
                continue;
            };
            if self.ctx.input.pressed && self.ctx.hot == Some(handle) {
                let start = [whole.x, whole.y, whole.w, whole.h, x, y];
                self.local_mut((id, "start"), || start, |kept| *kept = start);
            }
            if !response.pressed {
                continue;
            }
            let [left, top, w, h, from_x, from_y] = self.local((id, "start"), || [0.0; 6]);
            let (dx, dy) = (x - from_x, y - from_y);
            // The edge the pointer takes moves to it, and the one opposite stays where it is.
            let (left, w) = stretch(sx, (left, w), dx, (placed.min.0, placed.window.0));
            let (top, h) = stretch(sy, (top, h), dy, (placed.min.1, placed.window.1));
            placed.at = (left, top);
            placed.size = Some((w, h));
        }
    }

    /// The title bar of a panel: its title, and the close button where it has one. Returns
    /// whether that was pressed.
    pub(super) fn panel_title(
        &mut self,
        id: Id,
        title: Option<Range<u32>>,
        closable: bool,
        ring: f32,
        t: &Theme,
    ) -> bool {
        let style = Style::row()
            .w_fill()
            .h(t.control_height)
            .pl(t.spacing * 1.5)
            .pr(t.spacing / 2.0)
            .gap(t.spacing)
            .rounded_t(t.radius_lg)
            .focus_ring(t, ring);
        let node = self.open(style, Content::Box);
        self.interactive(id, node);
        if !self.disabled {
            self.ctx.grabbers.push(id);
        }
        match title.clone() {
            Some(title) => {
                self.text_from(title).font_semibold().truncate().w_fill();
            }
            None => self.spacer(),
        }
        let mut closed = false;
        if closable {
            let close = self.ctx.locale().close;
            closed = self.nested(id.with("close"), |ui| {
                let button = ui.button(close).icon(IconName::Close).icon_only();
                button.ghost().small().tooltip(close).clicked()
            });
        }
        self.ctx.tree.close();
        let access = self.describe(id, node, accesskit::Role::TitleBar);
        if let Some(title) = title {
            access.label = title;
        }
        closed
    }

    /// The areas along the edges and at the corners of a panel that resize it, over the content.
    pub(super) fn panel_handles(&mut self, id: Id) {
        if self.disabled {
            return;
        }
        for (name, (sx, sy), _) in HANDLES {
            let handle = id.with(name);
            // A side lies between the corners, a corner reaches along both edges.
            let mut style = Style::default().absolute();
            style = match sx {
                -1 => style.left(0),
                1 => style.right(0),
                _ => style.left(CORNER).right(CORNER),
            };
            style = match sy {
                -1 => style.top(0),
                1 => style.bottom(0),
                _ => style.top(CORNER).bottom(CORNER),
            };
            let corner = sx != 0 && sy != 0;
            if sx != 0 {
                style = style.w(if corner { CORNER } else { EDGE });
            }
            if sy != 0 {
                style = style.h(if corner { CORNER } else { EDGE });
            }
            let node = self.open(style, Content::Box);
            self.ctx.widgets.push((handle, node));
            self.ctx.tree.close();
        }
    }
}

/// The start and length along one axis of a panel at `from` and `length` once its `side`
/// (`-1` start, `1` end) is moved by `delta`, at least `min` long and inside a window `window`
/// long.
pub(super) fn stretch(
    side: i8,
    (from, length): (f32, f32),
    delta: f32,
    (min, window): (f32, f32),
) -> (f32, f32) {
    match side {
        1 => (
            from,
            (length + delta).clamp(min, (window - FLOAT_GAP - from).max(min)),
        ),
        -1 => {
            let end = from + length;
            let start = (from + delta).clamp(FLOAT_GAP, (end - min).max(FLOAT_GAP));
            (start, end - start)
        }
        _ => (from, length),
    }
}
