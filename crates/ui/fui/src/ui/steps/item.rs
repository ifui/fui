//! 步骤项的绘制与其无障碍名称的生成。

use super::*;

impl Widget for StepItem {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let StepItem {
            title,
            description,
            icon,
            failed,
            state,
            index,
            vertical,
        } = self;
        let t = ui.ctx.theme;
        let id = ui.next_id(Kind::Row);
        let response = ui.respond(id);
        let size = t.control_height_sm;
        // What the marker is filled with, what is drawn on it, and the color of the name.
        let (fill, on_fill, name_color) = match (failed, state) {
            (true, _) => (Some(t.danger), t.danger_foreground, t.danger),
            (false, State::Upcoming) => (None, t.muted_foreground, t.muted_foreground),
            (false, _) => (Some(t.accent), t.accent_foreground, t.foreground),
        };
        let style = Style::row().items_start().gap(t.spacing);
        let style = if vertical { style.w_fill() } else { style };
        let node = ui.open(style, Content::Box);
        ui.decoration(id, node);
        if vertical {
            // The line down to the next step, from under the marker to the bottom of the step,
            // whose text keeps the steps apart.
            let line = if state == State::Done {
                t.accent
            } else {
                t.border
            };
            let rule = Style::default()
                .absolute()
                .left((size / 2.0).floor())
                .top(size + LINE_GAP)
                .bottom(LINE_GAP)
                .w(1)
                .bg(line);
            ui.leaf(rule, (0.0, 0.0), Content::Rule);
        }
        ui.nested(id, |ui| {
            // The circle: filled once reached, holding the icon, or else a check mark once done,
            // a cross once failed, or the number.
            let marker = Style::row().size(size, size).center().rounded(size / 2.0);
            let marker = match fill {
                Some(fill) => marker.bg(fill),
                None => marker.border(1, t.border),
            };
            ui.open(marker, Content::Box);
            let glyph = t.font_size_sm + 2.0;
            match (icon.as_ref(), failed, state) {
                (Some(icon), ..) => {
                    ui.icon_slot(icon, glyph, on_fill);
                }
                (None, true, _) => {
                    ui.icon_leaf(IconName::Close, glyph, on_fill);
                }
                (None, false, State::Done) => {
                    ui.icon_leaf(IconName::Check, glyph, on_fill);
                }
                (None, false, _) => {
                    ui.text_leaf(index + 1, t.font_size_sm, on_fill, true);
                }
            }
            ui.ctx.tree.close();
            let text = Style::column();
            let text = if vertical {
                text.w_fill().pb(t.spacing * 2.0)
            } else {
                text
            };
            ui.open(text, Content::Box);
            // The name level with the middle of the marker, so that names line up across a row
            // whether or not a step has a description.
            ui.open(Style::row().h(size).items_center(), Content::Box);
            (ui.text_from(title.clone()).text_color(name_color))
                .when(state == State::Current, |name| name.font_medium());
            ui.ctx.tree.close();
            if let Some(description) = description.clone() {
                (ui.text_from(description).text_sm().muted()).when(vertical, |text| text.w_fill());
            }
            ui.ctx.tree.close();
        });
        ui.ctx.tree.close();
        let pattern = match (failed, state) {
            (true, _) => Some(ui.ctx.locale.step_failed),
            (false, State::Done) => Some(ui.ctx.locale.step_done),
            _ => None,
        };
        let name = match pattern {
            Some(pattern) => ui.push_step_name(pattern, title),
            None => title,
        };
        let access = ui.describe(id, node, accesskit::Role::ListItem);
        (access.label, access.position_in_set) = (name, Some(index));
        access.speaks = true;
        if let Some(description) = description {
            access.description = description;
        }
        if state == State::Current {
            access.current = Some(accesskit::AriaCurrent::Step);
        }
        response
    }
}

impl Ui<'_> {
    /// A step's name for assistive technology: `pattern` with its `title` at `{step}`.
    fn push_step_name(&mut self, pattern: &str, title: Range<u32>) -> Range<u32> {
        let strings = &mut self.ctx.strings;
        let start = strings.len();
        let (before, after) = pattern.split_once("{step}").unwrap_or(("", pattern));
        strings.push_str(before);
        // The title is in `strings` already: copy it one character at a time, without allocating.
        let mut at = title.start as usize;
        while let Some(ch) = strings[..title.end as usize][at..].chars().next() {
            strings.push(ch);
            at += ch.len_utf8();
        }
        strings.push_str(after);
        start as u32..strings.len() as u32
    }
}
