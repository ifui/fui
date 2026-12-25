//! 数字输入框的绘制、步进按钮与键盘指针交互，以及步进按钮的按住连发。

use super::*;

impl<N: Num> Widget for NumberInput<'_, N> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        let NumberInput {
            value: target,
            range,
            step,
            decimals,
            width,
            size,
            steppers,
        } = self;
        let (lo, hi) = N::bounds(&range);
        let decimals = match decimals {
            _ if N::INTEGER => 0,
            Some(d) => d,
            None if step.to_f64().fract() == 0.0 => 0,
            None => 2,
        };
        let before = *target;
        let mut value = before;
        let id = ui.next_id(Kind::Number);
        let frame = ui.ctx.frames;
        // The edit text persists: half-typed input may not be a valid number.
        let mut text = (ui.ctx.edits.remove(&id)).map_or_else(String::new, |(text, _)| text);
        let gap = ui.ctx.theme.spacing / 2.0;
        // Room for the widest value, up to about ten digits, so that the field stays readable in
        // a row sized to its content. A fixed width is kept as given.
        struct End<N>(N, usize);
        impl<N: Num> fmt::Display for End<N> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.write_to(self.1, f);
                Ok(())
            }
        }
        let ends = [End(lo, decimals), End(hi, decimals)];
        let font = size.font(&ui.ctx.theme);
        let widest = match width {
            Sizing::Fixed(_) => 0.0,
            _ => crate::ui::select::widest(ui, id, ends.iter(), font).min(font * 6.0),
        };
        let (outer, inner) = match width {
            Sizing::Fixed(_) | Sizing::Fit => (Sizing::Fit, width),
            _ => (width, Sizing::FILL),
        };
        ui.open(Style::row().gap(gap).w(outer), crate::element::Content::Box);
        let mut response = ui.nested(id, |ui| {
            let enabled = !ui.disabled;
            let field = ui.peek_id(Kind::Input);
            let focused = enabled && ui.ctx.focus == Some(field);
            let mut stepped = false;
            if focused {
                ui.ctx.input.widget_keys_mut().retain(|key| {
                    let up = match key {
                        Key::Up => true,
                        Key::Down => false,
                        _ => return true,
                    };
                    value = value.offset(step, up).clamp_to(lo, hi);
                    stepped = true;
                    false
                });
            }
            if !focused || stepped {
                text.clear();
                value.write_to(decimals, &mut text);
            }
            // In the order they are laid out. A button declared before the field changes the
            // text the field then shows.
            let parts: &[Option<bool>] = match steppers {
                Steppers::Start => &[Some(false), Some(true), None],
                Steppers::End => &[None, Some(false), Some(true)],
                Steppers::Around => &[Some(false), None, Some(true)],
                Steppers::None => &[None],
            };
            let mut input = None;
            for &part in parts {
                let Some(up) = part else {
                    let field = ui.text_input(&mut text).w(inner).control_size(size);
                    let field = field.min_text_width(widest).response();
                    if field.changed
                        && let Some(typed) = N::parse(text.trim())
                    {
                        value = typed.clamp_to(lo, hi);
                    }
                    input = Some(field);
                    continue;
                };
                // Icons, because font minus and plus glyphs differ in height and weight.
                let locale = ui.locale();
                let (label, icon) = match up {
                    false => (locale.decrease, IconName::Minus),
                    true => (locale.increase, IconName::Plus),
                };
                // Off at the end it steps toward; also past it, where a step would jump back.
                let at_end = if up { value >= hi } else { value <= lo };
                let button = ui.button(label).icon(icon).icon_only().tooltip(label);
                let button = button.control_size(size).disabled(at_end).response();
                if stepper_steps(ui, &button) {
                    value = value.offset(step, up).clamp_to(lo, hi);
                    text.clear();
                    value.write_to(decimals, &mut text);
                }
            }
            let input = input.expect("the field is one of the parts");
            // Assistive technology sees the whole widget as one spin button.
            if let Some(access) = ui.ctx.access.iter_mut().rev().find(|a| a.id == field) {
                access.role = accesskit::Role::SpinButton;
                access.numeric = Some((
                    value.to_f64(),
                    lo.to_f64(),
                    hi.to_f64(),
                    Some(step.to_f64()),
                ));
            }
            input
        });
        ui.ctx.tree.close();
        ui.ctx.edits.insert(id, (text, frame));
        // Write only on user changes, so large integers and out-of-range values stay exact.
        response.changed = !value.same(before);
        if response.changed {
            *target = value;
        }
        response
    }
}

/// Whether the stepper `button` steps this frame: as a press starts, then again and again while
/// it is held, as the system's steppers do; and on a click from the keyboard. A finger steps as it
/// lifts, as it may be starting a scroll.
pub(in crate::ui) fn stepper_steps(ui: &mut Ui<'_>, button: &Response) -> bool {
    if ui.ctx.input.touch {
        return button.clicked;
    }
    let key = (button.id, "next");
    // When it next steps, while held.
    let next = ui.local(key, || None::<Instant>);
    let now = ui.ctx.now();
    let (steps, next) = match (button.pressed, next) {
        (true, None) => (true, Some(now + REPEAT_AFTER)),
        (true, Some(at)) if button.hovered && now >= at => {
            // On the beat, or from now on if it fell behind: no burst to catch up.
            let on_beat = Some(at + REPEAT_EVERY).filter(|&at| at > now);
            (true, on_beat.or(Some(now + REPEAT_EVERY)))
        }
        // Not due yet, or held off it, waiting for the pointer to come back.
        (true, Some(_)) => (false, next),
        // The click that ends a press it stepped on is that press.
        (false, _) => (button.clicked && next.is_none(), None),
    };
    if let Some(at) = next.filter(|_| button.hovered) {
        ui.ctx.wake_at(at);
    }
    ui.local_mut(key, || None, |kept| *kept = next);
    steps
}
