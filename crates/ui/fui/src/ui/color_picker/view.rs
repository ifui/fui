//! 颜色选择器的绘制与交互：色板、通道滑条、预设与键盘调节。

use super::*;

impl Widget for ColorPicker<'_> {
    fn show(self, ui: &mut Ui<'_>) -> crate::Response {
        ui.ctx.composite = true;
        let ColorPicker {
            value,
            alpha,
            presets,
        } = self;
        let t = ui.ctx.theme;
        let before = *value;
        let mut color = before;
        // What the user did this frame, if anything.
        let mut chosen = None;
        let mut button = ui.popup_button(KeySet::ACTIVATE, false);
        let code = ui.push_text(Hex(color, alpha.then_some(color.a)));
        let frame = (Sizing::Fit, t.control_height, 8.0, 8.0);
        let (node, ()) = ui.popup_button_box(&button, frame, |ui| {
            let swatch =
                Style::default().w(16).h(16).rounded(t.radius_sm).bg(color).border(1, t.border);
            ui.leaf(swatch, (0.0, 0.0), Content::Box);
            ui.text_from(code.clone()).mono().text_sm();
        });
        ui.popup_dismiss(&mut button, true);
        let open = button.open;
        let shown = ui.float_shown(button.id, open);
        if shown > 0.0 {
            let anchor = button.response.last_rect;
            let style = ui.panel_style(t.spacing * 1.5).gap(t.spacing * 1.5).opacity(shown);
            let edit = button.id.with("hex");
            let frames = ui.ctx.frames;
            ui.inert_unless(open, |ui| {
                let place = Place::Below(anchor).following(button.response.id);
                ui.panel_layer(place, style, FLOAT_GAP, |ui| {
                    let mut state = ui.local_mut(
                        "hsv",
                        || Hsv::of(color),
                        |kept| {
                            // Changed from outside: start again from the new color.
                            if kept.key != key(color) {
                                *kept = Hsv::of(color);
                            }
                            *kept
                        },
                    );
                    let mut opacity = color.a;
                    let mut touched = false;

                    // Saturation across, brightness down.
                    let locale = ui.locale();
                    let id = ui.peek_id(Kind::Canvas);
                    let area = ui.respond(id);
                    let (focused, ring) = ui.take_focus(id, AREA_KEYS);
                    ui.grab(&area);
                    if focused && let Some((s, v)) = ui.nudged((state.s, state.v), 100.0, false) {
                        (state.s, state.v, touched) = (s, v, true);
                    }
                    let rect = area.last_rect;
                    if area.pressed
                        && rect.w > 0.0
                        && rect.h > 0.0
                        && let Some((x, y)) = ui.ctx.input.pointer
                    {
                        state.s = ((x - rect.x) / rect.w).clamp(0.0, 1.0);
                        state.v = 1.0 - ((y - rect.y) / rect.h).clamp(0.0, 1.0);
                        touched = true;
                    }
                    let pure = hsv(state.h, 1.0, 1.0);
                    let (hue, s, v) = (state.h, state.s, state.v);
                    ui.open(
                        Style::default().rounded(t.radius).focus_ring(&t, ring),
                        Content::Box,
                    );
                    ui.canvas(AREA.0, AREA.1).paint(|p| {
                        let (w, h) = p.size();
                        let white = Color::hex(0xffffff);
                        let columns = w.ceil().max(1.0) as usize;
                        for i in 0..columns {
                            let t = i as f32 / (columns - 1).max(1) as f32;
                            p.rect(Rect::new(i as f32, 0.0, 1.0, h), white.mix(pure, t));
                        }
                        let rows = h.ceil().max(1.0) as usize;
                        for j in 0..rows {
                            let t = j as f32 / (rows - 1).max(1) as f32;
                            p.rect(Rect::new(0.0, j as f32, w, 1.0), Color::hex(0).alpha(t));
                        }
                        let theme = *p.theme();
                        round_corners(p, Rect::new(0.0, 0.0, w, h), theme.radius, theme.surface);
                        let x = (s * w).clamp(KNOB, (w - KNOB).max(KNOB));
                        let y = ((1.0 - v) * h).clamp(KNOB, (h - KNOB).max(KNOB));
                        knob(p, (x, y), hsv(hue, s, v));
                    });
                    ui.ctx.tree.close();
                    // Increment and Decrement press Up and Down, so the number is the brightness;
                    // the text gives both, in the order of the name.
                    let both = ui.push_text(format_args!("{:.0}%, {:.0}%", s * 100.0, v * 100.0));
                    let name = locale.saturation_brightness;
                    if let Some(access) = ui.color_slider(id, name, (v * 100.0, 100.0)) {
                        access.value = both;
                    }

                    let hue = Channel {
                        label: locale.hue,
                        max: 360.0,
                    };
                    let at = state.h / 360.0;
                    if let Some(at) = ui.color_bar(at, |t| hsv(t * 360.0, 1.0, 1.0), false, hue) {
                        state.h = at * 360.0;
                        touched = true;
                    }
                    if alpha {
                        let solid = state.color();
                        let channel = Channel {
                            label: locale.opacity,
                            max: 100.0,
                        };
                        if let Some(at) = ui.color_bar(opacity, |t| solid.alpha(t), true, channel) {
                            opacity = at;
                            touched = true;
                        }
                    }

                    // The color chosen, beside its hex code. Half-typed text is kept, as it may not
                    // be a color yet.
                    let mut text =
                        (ui.ctx.edits.remove(&edit)).map_or_else(String::new, |(text, _)| text);
                    let shown = state.color();
                    let typed = ui.row().w(AREA.0).gap(8).children(|ui| {
                        let preview = Style::default()
                            .w(t.control_height_sm)
                            .h(t.control_height_sm)
                            .rounded(t.radius)
                            .bg(shown.alpha(opacity))
                            .border(1, t.border);
                        ui.leaf(preview, (0.0, 0.0), Content::Box);
                        let field = ui.peek_id(Kind::Input);
                        if ui.ctx.focus != Some(field) || touched {
                            use std::fmt::Write as _;
                            text.clear();
                            let _ = write!(text, "{}", Hex(shown, alpha.then_some(opacity)));
                        }
                        let changed = ui.text_input(&mut text).w_fill().small().changed();
                        changed.then(|| parse(&text)).flatten()
                    });
                    if let Some((typed, typed_opacity)) = typed {
                        state = Hsv::of(typed);
                        opacity = typed_opacity.filter(|_| alpha).unwrap_or(opacity);
                        touched = true;
                    }
                    ui.ctx.edits.insert(edit, (text, frames));

                    if !presets.is_empty() {
                        ui.flow().w(AREA.0).gap(6).children(|ui| {
                            for &preset in presets {
                                let current = key(preset) == state.key;
                                let id = ui.peek_id(Kind::Canvas);
                                let (focused, ring) = ui.take_focus(id, KeySet::ACTIVATE);
                                let chosen = ui.activated(focused);
                                let around =
                                    Style::default().rounded(t.radius_sm).focus_ring(&t, ring);
                                ui.open(around, Content::Box);
                                let swatch = ui.canvas(SWATCH, SWATCH).paint(|p| {
                                    let theme = *p.theme();
                                    let whole = Rect::new(0.0, 0.0, SWATCH, SWATCH);
                                    if current {
                                        // A ring around it, a gap apart.
                                        p.rounded(whole, theme.radius_sm + 1.0, theme.foreground);
                                        let gap = whole.inset(1.5, 1.5);
                                        p.rounded(gap, theme.radius_sm, theme.surface);
                                        p.rounded(
                                            whole.inset(3.0, 3.0),
                                            theme.radius_sm - 1.0,
                                            preset,
                                        );
                                    } else {
                                        p.rounded(whole, theme.radius_sm, theme.border);
                                        p.rounded(
                                            whole.inset(1.0, 1.0),
                                            theme.radius_sm - 1.0,
                                            preset,
                                        );
                                    }
                                });
                                ui.ctx.tree.close();
                                if let Some(&(_, node)) = ui.ctx.widgets.last() {
                                    ui.focus_order(id, node);
                                    let name = ui.push_text(Hex(preset, alpha.then_some(preset.a)));
                                    let access = ui.describe(id, node, accesskit::Role::Button);
                                    access.label = name;
                                }
                                if swatch.clicked || chosen {
                                    state = Hsv::of(preset);
                                    opacity = if alpha { preset.a } else { opacity };
                                    touched = true;
                                }
                            }
                        });
                    }

                    if touched {
                        let picked = state.color().alpha(opacity);
                        state.key = key(picked);
                        chosen = Some(picked);
                    }
                    ui.local_mut("hsv", || state, |kept| *kept = state);
                })
            });
        }
        if let Some(picked) = chosen.filter(|_| open) {
            color = picked;
        }
        ui.popup_describe(&button, node, code, None);
        // Written only when chosen, so a color the picker cannot show exactly stays as it is.
        button.response.changed = chosen.is_some() && color != before;
        if button.response.changed {
            *value = color;
        }
        button.response
    }
}
