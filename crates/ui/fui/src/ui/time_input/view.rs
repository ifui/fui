//! 时间输入框的绘制、命中学段与键盘指针交互。

use super::*;

impl Widget for TimeInput<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        let TimeInput {
            value,
            min,
            max,
            step,
            width,
            size,
            steppers,
        } = self;
        let id = ui.next_id(Kind::Number);
        let (t, locale, disabled) = (ui.ctx.theme, ui.ctx.locale, ui.disabled);
        let mut response = ui.respond(id);
        let twelve = locale.twelve_hour_clock;
        let segments: &[Segment] = match (twelve, locale.day_period_first) {
            (false, _) => &[Segment::Hour, Segment::Minute],
            (true, true) => &[Segment::Period, Segment::Hour, Segment::Minute],
            (true, false) => &[Segment::Hour, Segment::Minute, Segment::Period],
        };
        let part = |segment: Segment| id.with(segment as u8);
        // The hour stands for the widget, whichever segment comes first, and takes a press on the
        // field.
        if !disabled {
            ui.ctx.parts.push((id, part(Segment::Hour)));
        }
        let pressed = ui.ctx.input.pressed && ui.ctx.hot == Some(id);
        if !disabled && pressed {
            ui.ctx.focus = Some(part(Segment::Hour));
            ui.ctx.focus_claimed = true;
            ui.ctx.focus_visible = false;
        }
        let before = *value;
        let mut at =
            (segments.iter().position(|&s| ui.ctx.focus == Some(part(s)))).filter(|_| !disabled);
        let mut entry = ui.local((id, "entry"), || Entry::of(before));
        // A time the app set shows, as does the one kept within the limits once the field is
        // left; part of a time stays.
        if entry.seen != before || (at.is_none() && before.is_some()) {
            entry = Entry {
                current: entry.current,
                stepping: entry.stepping,
                ..Entry::of(before)
            };
        }
        let mut edited = false;
        // Assistive technology may set a segment that has not the keyboard.
        for &segment in segments {
            let set = ui.ctx.access_value.take_if(|(to, _)| *to == part(segment));
            if let Some(number) = set.and_then(|(_, text)| text.trim().parse::<u8>().ok()) {
                match segment {
                    // As the segment reads: on the 12-hour clock, of the morning or afternoon.
                    Segment::Hour if twelve && (1..=12).contains(&number) => {
                        entry.set_hour(number % 12 + 12 * u8::from(entry.afternoon));
                    }
                    Segment::Hour if !twelve && number < 24 => entry.set_hour(number),
                    Segment::Minute if number < 60 => entry.minute = Some(number),
                    _ => continue,
                }
                edited = true;
            }
        }
        if let Some(from) = at {
            let mut to = from;
            if entry.first.is_some_and(|(s, _)| s != segments[to]) {
                entry.first = None;
            }
            let next = |to: usize| (to + 1).min(segments.len() - 1);
            for &key in ui.ctx.input.widget_keys() {
                match key {
                    Key::Up | Key::Down => {
                        entry.step(segments[to], key == Key::Up, step, twelve);
                        edited = true;
                    }
                    Key::Left => to = to.saturating_sub(1),
                    Key::Right => to = next(to),
                    Key::Backspace | Key::Delete => {
                        match segments[to] {
                            Segment::Hour => entry.hour = None,
                            Segment::Minute => entry.minute = None,
                            Segment::Period => continue,
                        }
                        edited = true;
                    }
                    Key::Enter => {
                        response.submitted = true;
                        continue;
                    }
                    _ => continue,
                }
                entry.first = None;
            }
            for c in ui.ctx.input.widget_text().chars() {
                let segment = segments[to];
                if segment == Segment::Period {
                    if let Some(afternoon) = afternoon_of(c, &locale) {
                        entry.set_afternoon(afternoon);
                        edited = true;
                    }
                } else if let Some(digit) = digit_of(c) {
                    edited = true;
                    if entry.digit(segment, digit, twelve) {
                        to = next(to);
                    }
                } else if matches!(c, ':' | '：' | ' ') {
                    (to, entry.first) = (next(to), None);
                }
            }
            if to != from {
                ui.ctx.focus = Some(part(segments[to]));
                at = Some(to);
            }
        }
        if let Some(to) = at {
            entry.current = segments[to];
        }
        // The segments lie over the field, which is hovered with them, as for its tooltip.
        let hot = ui.ctx.hovered();
        response.hovered |= !disabled && segments.iter().any(|&s| hot == Some(part(s)));
        let hover = ui.ctx.animate(id, 0, f32::from(response.hovered));
        let ring = ui.ctx.animate(id, 1, f32::from(at.is_some()));
        let (font, height) = (size.font(&t), size.height(&t));
        let (outer, inner) = match width {
            Some(width @ (Sizing::Grow(_) | Sizing::Percent(_))) => (width, Some(Sizing::FILL)),
            width => (Sizing::Fit, width),
        };
        let row = Style::row().gap(t.spacing / 2.0).w(outer);
        let whole = ui.open(row, Content::Box);
        let style = Style::row()
            .h(height)
            .px(size.padding(&t) * 12.0 / 14.0 - 1.0)
            .items_center()
            .bg(t.surface)
            .rounded(t.radius)
            .field_frame(&t, (hover, ring, ring), ui.invalid)
            .dimmed(&t, disabled);
        let node = ui.open(inner.map_or(style, |w| style.w(w)), Content::Box);
        if !disabled {
            ui.ctx.widgets.push((id, node));
        }
        let digits = ui.push_text("00");
        let digits = ui.measure(digits, font);
        ui.nested(id, |ui| {
            for (n, &segment) in segments.iter().enumerate() {
                if n > 0 {
                    if segment == Segment::Minute {
                        ui.text_leaf(":", font, t.muted_foreground, false);
                    } else {
                        ui.leaf(Style::default().w(2), (0.0, 0.0), Content::Box);
                    }
                }
                let sid = part(segment);
                let (focused, _) = ui.take_focus(sid, KEYS);
                // Marked too while a button steps it.
                let marked = focused || (entry.stepping && entry.current == segment);
                let shade = t.accent.alpha(if marked { 0.18 } else { 0.0 });
                let style = Style::row().h(height - 8.0).px(1).center().rounded(t.radius_sm);
                let style = style.bg(shade);
                let style = match segment {
                    Segment::Period => style,
                    _ => style.min_w(digits + 2.0),
                };
                let cell = ui.open(style, Content::Box);
                ui.interactive(sid, cell);
                // What the segment shows, and whether that is a value.
                let shown = match (segment, entry.hour, entry.minute) {
                    (Segment::Hour, Some(h), _) if twelve => Some((h + 11) % 12 + 1),
                    (Segment::Hour, h, _) => h,
                    (Segment::Minute, _, m) => m,
                    (Segment::Period, h, _) => h,
                };
                let color = match shown {
                    Some(_) => t.foreground,
                    None => t.muted_foreground,
                };
                let text = match (segment, shown) {
                    (Segment::Period, _) if entry.afternoon => ui.push_text(locale.pm),
                    (Segment::Period, _) => ui.push_text(locale.am),
                    (_, Some(number)) => ui.push_text(format_args!("{number:02}")),
                    (_, None) => ui.push_text("--"),
                };
                ui.text_leaf_range(text.clone(), font, color, false);
                ui.ctx.tree.close();
                if focused {
                    // Typed digits come as text, which also brings up a phone's keyboard.
                    let caret = Rect::new(0.0, 0.0, 1.0, font);
                    ui.ctx.ime = Some(ImeTarget {
                        id: sid,
                        node: cell,
                        caret,
                    });
                }
                let (name, least, most) = match segment {
                    Segment::Hour if twelve => (locale.hour, 1, 12),
                    Segment::Hour => (locale.hour, 0, 23),
                    Segment::Minute => (locale.minute, 0, 59),
                    Segment::Period => (locale.day_period, 0, 0),
                };
                let name = ui.push_text(name);
                let disabled = ui.disabled;
                let access = ui.describe(sid, cell, accesskit::Role::SpinButton);
                (access.label, access.owner, access.disabled) = (name, Some(id), disabled);
                // An empty segment has no value to read out.
                if shown.is_some() || segment == Segment::Period {
                    access.value = text;
                }
                if segment != Segment::Period {
                    let range = |n| (f64::from(n), f64::from(least), f64::from(most), None);
                    access.numeric = shown.map(range);
                }
            }
        });
        ui.ctx.tree.close();
        let mut stepping = false;
        if steppers {
            // As a number input's: they step as they are held, and stop at the limits.
            let shown = entry.time();
            ui.nested(id, |ui| {
                for up in [false, true] {
                    let (label, icon, limit) = match up {
                        false => (locale.decrease, IconName::Minus, min),
                        true => (locale.increase, IconName::Plus, max),
                    };
                    let at_end = (shown.zip(limit))
                        .is_some_and(|(time, end)| if up { time >= end } else { time <= end });
                    let button = ui.button(label).icon(icon).icon_only().tooltip(label);
                    let button = button.control_size(size).disabled(at_end).response();
                    stepping |= button.focused();
                    if stepper_steps(ui, &button) {
                        (entry.first, edited) = (None, true);
                        entry.step(entry.current, up, step, twelve);
                        ui.ctx.relayout = true;
                    }
                }
            });
        }
        ui.ctx.tree.close();
        // After its parts, so that what is said of the widget goes to the whole.
        let disabled = ui.disabled;
        ui.describe(id, whole, accesskit::Role::Group).disabled = disabled;
        // Written only as the user changes it, so a time outside the limits stays until then.
        let time = match edited {
            true => (entry.time())
                .map(|time| time.max(min.unwrap_or(time)))
                .map(|time| time.min(max.unwrap_or(time))),
            false => before,
        };
        response.changed = time != before;
        if response.changed {
            *value = time;
        }
        entry.seen = time;

        entry.stepping = stepping;
        ui.local_mut((id, "entry"), || entry, |kept| *kept = entry);
        response
    }
}
