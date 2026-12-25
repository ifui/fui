//! 月历网格的绘制与交互：按周排布日期、范围高亮、键盘导航、悬停与焦点处理。

use super::*;

/// A cell beyond the supported years is blank instead of repeating the nearest date.
fn grid_day(days: i64) -> Option<Date> {
    (Date::FIRST_DAY..=Date::LAST_DAY)
        .contains(&days)
        .then(|| Date::from_days(days))
}

/// `autofocus` takes focus on first appearance. Returns the response (`changed` when the
/// value changed) and whether the choice was made this frame: a day clicked, or a range
/// completed.
pub(super) fn month(
    ui: &mut Ui<'_>,
    mut pick: Pick<'_>,
    limits: Limits,
    autofocus: bool,
) -> (Response, bool) {
    let id = ui.next_id(Kind::Container);
    let disabled = ui.disabled;
    let mut response = ui.respond(id);
    let t = ui.ctx.theme;
    let locale = ui.ctx.locale;
    let today = Date::today();
    let ranged = matches!(pick, Pick::Range(_));
    let appears = ui.ctx.full_rect_of(id).is_none();
    if autofocus && !disabled && appears {
        ui.ctx.focus = Some(id);
    }

    let current = pick.span();
    let fresh = View {
        month: current.map_or(today, |(first, _)| first).first_of_month(),
        seen: current,
        anchor: None,
        cursor: None,
        reach: None,
        hovered: None,
        dragging: false,
    };
    let mut view = ui.local((id, "view"), || fresh);
    // A range begun in a popup closed since is given up.
    if view.seen != current || (appears && ranged) {
        view = fresh;
    }
    let mut keys = KEYS;
    if ranged {
        keys = keys.union(KeySet::ACTIVATE);
    }
    if view.anchor.is_some() {
        keys = keys.union(KeySet::of(&[Key::Escape]));
    }
    let (focused, ring) = ui.take_focus(id, keys);
    let first_weekday = if locale.week_starts_on_sunday { 6 } else { 0 };
    let column = |date: Date| i64::from((date.weekday() + 7 - first_weekday) % 7);

    // The day the keyboard is on: the chosen day, or in a range the cursor.
    let mut at = match &pick {
        Pick::Day(day) => **day,
        Pick::Range(_) => view.cursor.or(current.map(|(_, last)| last)),
    };
    let mut picked = None;
    if focused {
        let before = at;
        for &key in ui.ctx.input.widget_keys() {
            let from = at.unwrap_or(today);
            // Where the key leads, and which way to go on from a disabled date there.
            let (to, onward) = match key {
                Key::Left => (from.add_days(-1), -1),
                Key::Right => (from.add_days(1), 1),
                Key::Up => (from.add_days(-7), -7),
                Key::Down => (from.add_days(7), 7),
                Key::Home => (from.add_days(-column(from)), 1),
                Key::End => (from.add_days(6 - column(from)), -1),
                Key::PageUp => (from.add_months(-1), -1),
                Key::PageDown => (from.add_months(1), 1),
                // Not the press that opened the calendar.
                Key::Space | Key::Enter if ranged && !appears => {
                    at = Some(limits.clamp(from));
                    picked = at.filter(|&date| limits.allows(date, &ui.ctx.disabled_days));
                    continue;
                }
                Key::Escape if ranged => {
                    (view.anchor, view.dragging) = (None, false);
                    continue;
                }
                _ => continue,
            };
            // The arrows choose a single day, so they pass over disabled ones; the cursor of a
            // range goes anywhere, to reach across them.
            let to = limits.clamp(to);
            at = match ranged {
                true => Some(to),
                false => limits.seek(to, onward, &ui.ctx.disabled_days).or(at),
            };
        }
        if at != before {
            match &mut pick {
                Pick::Day(day) => {
                    **day = at;
                    response.changed = true;
                }
                Pick::Range(_) => (view.cursor, view.reach) = (at, at),
            }
            if let Some(date) = at {
                view.month = date.first_of_month();
            }
        }
    }

    let start = view.month.to_days() - column(view.month);
    let shown = |date: Date| (0..WEEKS * 7).contains(&(date.to_days() - start));
    let hovered = (0..WEEKS * 7)
        .filter_map(|i| grid_day(start + i))
        .find(|date| ui.ctx.hot == Some(id.with(date.to_days())))
        .filter(|date| !disabled && limits.allows(*date, &ui.ctx.disabled_days));
    if hovered.is_some() && hovered != view.hovered {
        view.reach = hovered;
    }
    view.hovered = hovered;
    // What is drawn as chosen. A range begun reaches to where the pointer or the keyboard is.
    let span = match view.anchor {
        Some(anchor) => {
            let to = view.reach.unwrap_or(anchor);
            Some((anchor.min(to), anchor.max(to)))
        }
        None => pick.span(),
    };
    // Paler while the other end is awaited, and deepening once it is chosen.
    let pending = if view.anchor.is_some() { PENDING } else { 1.0 };
    let depth = ui.ctx.animate(id, 0, pending);
    // The focus ring goes on the keyboard's day, or on the calendar if that day is not shown.
    let marked = at.filter(|date| shown(*date));
    let mut style = Style::column().gap(4).rounded(t.radius);
    style = style.focus_ring(&t, if marked.is_some() { 0.0 } else { ring });
    style = style.dimmed(&t, disabled);
    let node = ui.open(style, Content::Box);
    if !disabled {
        ui.ctx.widgets.push((id, node));
    }
    let heading = Heading {
        pattern: locale.month_heading,
        month: locale.months[usize::from(view.month.month() - 1)],
        year: view.month.year(),
    };
    let heading = ui.push_text(heading);
    let (side, weekdays) = (t.taller(CELL), t.taller(WEEKDAYS));
    let mut turned = 0;
    ui.nested(id, |ui| {
        ui.open(Style::row().w_fill().items_center(), Content::Box);
        let before = ui.button(locale.previous_month).icon(IconName::ChevronLeft);
        let before = before.icon_only().ghost().small();
        if before.tooltip(locale.previous_month).clicked() {
            turned -= 1;
        }
        ui.open(Style::row().fill().center(), Content::Box);
        ui.text_leaf_range(heading.clone(), t.font_size, t.foreground, true);
        ui.ctx.tree.close();
        let after = ui.button(locale.next_month).icon(IconName::ChevronRight);
        let after = after.icon_only().ghost().small();
        if after.tooltip(locale.next_month).clicked() {
            turned += 1;
        }
        ui.ctx.tree.close();

        ui.open(Style::row(), Content::Box);
        for day in 0..7 {
            let name = locale.weekdays[usize::from((first_weekday + day) % 7)];
            ui.open(Style::row().w(side).h(weekdays).center(), Content::Box);
            ui.text_leaf(name, t.font_size_sm, t.muted_foreground, false);
            ui.ctx.tree.close();
        }
        ui.ctx.tree.close();
    });
    // Tab order: month buttons, then the calendar.
    if !disabled {
        ui.focus_order(id, node);
    }
    let mut clicked = false;
    for week in 0..WEEKS {
        ui.open(Style::row(), Content::Box);
        for day in 0..7 {
            let Some(date) = grid_day(start + week * 7 + day) else {
                ui.leaf(Style::default().w(side).h(side), (0.0, 0.0), Content::Box);
                continue;
            };
            let cell = id.with(date.to_days());
            let enabled = !disabled && limits.allows(date, &ui.ctx.disabled_days);
            let pointer = ui.respond(cell);
            if enabled && ui.ctx.input.pressed && ui.ctx.hot == Some(cell) {
                let ctx = &mut *ui.ctx;
                (ctx.focus, ctx.focus_claimed, ctx.focus_visible) = (Some(id), true, false);
            }
            // One day is chosen by a click. The ends of a range are chosen as the button goes
            // down, or by dragging from one to the other.
            let here = enabled && ui.ctx.hot == Some(cell);
            let dropped = view.dragging && ui.ctx.input.released && view.anchor != Some(date);
            let chosen = match ranged {
                true => here && (ui.ctx.input.pressed || dropped),
                false => enabled && pointer.clicked,
            };
            if chosen {
                (picked, clicked) = (Some(date), true);
            }
            let end = span.is_some_and(|(first, last)| date == first || date == last);
            let within = span.is_some_and(|(first, last)| first < date && date < last);
            // A band joins the ends of a range of several days, behind the days.
            let band = span.filter(|(first, last)| first != last && (end || within));
            // Shown at once, so the range keeps up with the pointer, and faded out.
            let fade = |ui: &mut Ui<'_>, slot: u8, on: bool| {
                let shown = ui.ctx.fade(cell, slot, on, 1.0);
                if on { 1.0 } else { shown }
            };
            let ended = fade(ui, 0, end);
            let banded = fade(ui, 1, band.is_some());
            let lit = fade(ui, 2, !end && !within && enabled && pointer.hovered);
            if ranged {
                ui.open(Style::stack().w(side).h(side), Content::Box);
            }
            if banded > 0.0 {
                let tint = t.accent.alpha(BAND * depth * banded);
                let piece = |x: f32, w: f32| {
                    let piece = Style::default().w(w).h(side - 2.0 * BAND_INSET);
                    piece.offset(x, BAND_INSET).bg(tint)
                };
                let half = side / 2.0;
                // An end takes the half towards the other end, unless the week ends there. A
                // day between them, or one fading out, is rounded where the week ends.
                let (first, last) = band.map_or((false, false), |(a, b)| (date == a, date == b));
                match (first, last, day) {
                    (true, _, 6) | (_, true, 0) => {}
                    (true, ..) => _ = ui.leaf(piece(half, half), (0.0, 0.0), Content::Box),
                    (_, true, _) => _ = ui.leaf(piece(0.0, half), (0.0, 0.0), Content::Box),
                    (.., 0 | 6) => {
                        // Wider than the day by the radius, with the inner corners clipped off.
                        let r = t.radius_sm;
                        let x = if day == 0 { 0.0 } else { -r };
                        ui.open(
                            Style::stack().w(side).h(side).overflow_hidden(),
                            Content::Box,
                        );
                        ui.leaf(piece(x, side + r).rounded(r), (0.0, 0.0), Content::Box);
                        ui.ctx.tree.close();
                    }
                    _ => _ = ui.leaf(piece(0.0, side), (0.0, 0.0), Content::Box),
                }
            }
            let outside = date.month() != view.month.month();
            // Today is in the accent and bold, with a dot under it.
            let is_today = date == today;
            let base = if is_today {
                Style::stack()
            } else {
                Style::row()
            };
            let mut style = base.w(side).h(side).center().rounded(t.radius_sm);
            let color = if is_today {
                t.accent
            } else if outside || !disabled && !enabled {
                // Dimmed too, a disabled day is fainter than one of another month.
                t.muted_foreground
            } else {
                t.foreground
            };
            let color = color.mix(t.accent_foreground, ended);
            if ended > 0.0 {
                style = style.bg(t.accent.alpha(ended));
            } else if lit > 0.0 {
                style = style.bg(t.muted.alpha(lit));
            }
            style = style.focus_ring(&t, if marked == Some(date) { ring } else { 0.0 });
            style = style.dimmed(&t, !disabled && !enabled);
            let cell_node = ui.open(style, Content::Box);
            if enabled {
                ui.ctx.widgets.push((cell, cell_node));
            }
            ui.text_leaf(date.day(), t.font_size, color, is_today);
            if is_today {
                let dot = Style::default().w(TODAY_DOT).h(TODAY_DOT).rounded(TODAY_DOT / 2.0);
                let dot = dot.offset(0.0, side / 2.0 - TODAY_DOT - 2.0).bg(color);
                ui.leaf(dot, (0.0, 0.0), Content::Box);
            }
            ui.ctx.tree.close();
            if ranged {
                ui.ctx.tree.close();
            }
            let label = ui.push_text(date);
            let access = ui.describe(cell, cell_node, accesskit::Role::Button);
            (access.label, access.selected) = (label, Some(end || within));
            access.disabled = !enabled;
        }
        ui.ctx.tree.close();
    }
    ui.ctx.tree.close();
    ui.describe(id, node, accesskit::Role::Group).label = heading;

    let mut done = false;
    if let Some(date) = picked {
        view.month = date.first_of_month();
        match &mut pick {
            Pick::Day(day) => {
                response.changed |= **day != Some(date);
                **day = Some(date);
                done = clicked;
            }
            Pick::Range(range) => {
                view.cursor = Some(date);
                match view.anchor.take() {
                    Some(anchor) => {
                        let chosen = Some((anchor.min(date), anchor.max(date)));
                        response.changed |= **range != chosen;
                        **range = chosen;
                        done = true;
                    }
                    None => {
                        view.anchor = Some(date);
                        (view.reach, view.dragging) = (Some(date), clicked);
                    }
                }
            }
        }
    }
    if turned != 0 {
        view.month = view.month.add_months(turned);
    }
    if !ui.ctx.input.down {
        view.dragging = false;
    }
    view.seen = pick.span();
    ui.local_mut((id, "view"), || fresh, |kept| *kept = view);
    (response, done)
}
