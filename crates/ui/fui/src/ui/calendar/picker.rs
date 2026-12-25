//! 日期选择器输入框：占位/已选日期显示与弹出月历浮层的触发。

use super::*;

/// The button of a picker, and its calendar while open.
pub(super) fn picker(
    ui: &mut Ui<'_>,
    pick: Pick<'_>,
    limits: Limits,
    placeholder: Range<u32>,
    width: Option<Sizing>,
) -> Response {
    let mut button = ui.popup_button(KeySet::ACTIVATE, false);
    let t = ui.ctx.theme;
    let ranged = matches!(pick, Pick::Range(_));

    let placeholder = if !placeholder.is_empty() {
        placeholder
    } else if ranged {
        ui.push_text(ui.ctx.locale.pick_date_range)
    } else {
        ui.push_text(ui.ctx.locale.pick_date)
    };
    let (px, gap, font, icon) = (t.spacing * 1.5, 8.0, t.font_size, t.font_size + 2.0);
    let width = width.unwrap_or_else(|| {
        let longest = match ranged {
            true => "0000-00-00 – 0000-00-00",
            false => "0000-00-00",
        };
        let longest = ui.push_text(longest);
        let widest = (ui.measure(longest, font)).max(ui.measure(placeholder.clone(), font));
        // The icon gap and a 1 px border on each side.
        Sizing::Fixed(widest + 2.0 * px + gap + icon + 2.0)
    });
    let value = pick.span();
    let (node, shown) = ui.popup_button_box(&button, (width, t.control_height, px, gap), |ui| {
        ui.icon_leaf(IconName::Calendar, icon, t.muted_foreground);
        let text = match value {
            Some((first, last)) if ranged => ui.widget_text(Span(first, last)),
            Some((day, _)) => ui.widget_text(day),
            None => {
                let text = ui.text_from(placeholder.clone()).text_px(font);
                text.text_color(t.muted_foreground).truncate();
                return None;
            }
        };
        let text = text.text_px(font).text_color(t.foreground);
        Some(text.truncate().node())
    });
    let shown = shown.map_or(0..0, |node| ui.text_of(node));

    ui.popup_dismiss(&mut button, true);
    let open = button.open;
    let fade = ui.float_shown(button.id, open);
    let calendar = (fade > 0.0).then(|| {
        let anchor = button.response.last_rect;
        let style = ui.panel_style(t.spacing * 1.5).opacity(fade);
        ui.inert_unless(open, |ui| {
            let place = Place::Below(anchor).following(button.response.id);
            ui.float_layer(place, style, true, |ui| month(ui, pick, limits, true))
        })
    });
    if let Some(((grid, done), overlay, panel)) = calendar.filter(|_| open) {
        ui.describe(overlay, panel, accesskit::Role::Group);
        button.response.changed = grid.changed;
        // Enter or Space on a calendar of one day confirms and closes, except the press that
        // opened it. A calendar of a range takes them itself, and closes when the range is whole.
        let on_grid = ui.ctx.focus == Some(grid.id);
        if on_grid {
            ui.ctx.claim_keys(KeySet::ACTIVATE);
        }
        let confirmed = !ranged && !button.opened && ui.activated(on_grid);
        // A range stays for a moment once it is whole, to be seen before the calendar closes.
        let linger = if t.motion_enabled(MotionEffect::Popup) {
            Duration::from_secs_f32(t.motion * LINGER)
        } else {
            Duration::ZERO
        };
        let now = ui.ctx.now();
        let mut closing = ui.local((button.id, "closing"), || None::<Instant>);
        if done && ranged && !linger.is_zero() {
            closing = Some(now + linger);
        }
        let due = closing.is_some_and(|at| now >= at);
        if (done && closing.is_none()) || confirmed || due {
            closing = None;
            ui.popup_close(&button);
        } else if let Some(at) = closing {
            ui.ctx.wake_at(at);
        }
        ui.local_mut((button.id, "closing"), || None, |kept| *kept = closing);
    } else {
        ui.local_mut(
            (button.id, "closing"),
            || None::<Instant>,
            |kept| *kept = None,
        );
    }
    ui.popup_describe(&button, node, shown, Some(placeholder));
    button.response
}
