//! `Combobox` 的 `Widget` 实现：字段与标签、文本输入、弹层开关、键盘选择、筛选匹配与创建选项。

use super::panel::{Create, Row, chip_id, chip_of, panel};
use super::*;

impl<V: PartialEq + Clone, T: Display> Widget for Combobox<'_, V, T> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        let Combobox {
            mut value,
            options,
            placeholder,
            width,
            size,
            off,
            mut created,
        } = self;
        let id = ui.next_id(Kind::Select);
        let (t, disabled, frame) = (ui.ctx.theme, ui.disabled, ui.ctx.frames);
        let mut response = ui.respond(id);
        // The chosen options, measured apart from the field, whose height eases after theirs.
        let chosen_box = id.with("chosen");
        let inside = ui.respond(chosen_box);
        response.merge_clicks(&inside);
        response.hovered |= inside.hovered;
        let anchor = response.last_rect;
        let input = ui.nested(id, |ui| ui.peek_id(Kind::Input));
        let overlay = ui.peek_id(Kind::Overlay);
        let multiple = matches!(value, Chosen::Many(_));
        let mut state = ui.local_mut((id, "combobox"), State::default, std::mem::take);
        if disabled {
            ui.ctx.popups.remove(&id);
        }
        let mut open = ui.ctx.popups.contains_key(&id);

        // A press on the field or the list keeps the text focused: the list stays open, and
        // typing goes on. The widget pressed decides, not the field's rect, which may be covered
        // or scrolled out of view.
        let ctx = &mut *ui.ctx;
        let chips = match &value {
            Chosen::One(_) => 0,
            Chosen::Many(values) => values.len(),
        };
        let on_field = |hot: Id| {
            [id, chosen_box, input].contains(&hot) || (0..chips).any(|n| hot == chip_id(id, n))
        };
        let pressed = ctx.input.pressed && !disabled;
        if pressed && (ctx.hot.is_some_and(on_field) || (open && ctx.pointer_inside(overlay))) {
            (ctx.focus, ctx.focus_claimed) = (Some(input), true);
        }
        let focused = ctx.focus == Some(input) && !disabled;

        // The field outside the text shows and hides the list; the text and typing show it.
        let mut opened = false;
        if !disabled && response.clicked {
            (open, opened) = (!open, !open);
        } else if !disabled && !open && ui.respond(input).clicked {
            (open, opened) = (true, true);
        }
        if open && !opened && (ui.dismissed(overlay, anchor) || !focused) {
            open = false;
        }

        let mut matches = std::mem::take(&mut state.matches);
        matches.clear();
        let matches_built = open || focused;
        let mut filtered = matches_built && state.filters();
        if filtered {
            state.collect_matches(ui, options, &mut matches);
        }
        let count = if matches_built && !filtered {
            options.len()
        } else {
            matches.len()
        };
        // The row after the options that creates the typed text.
        let creates = |state: &State, filtered: bool| {
            created.is_some() && filtered && !state.exact && !state.query.trim().is_empty()
        };
        let mut create = creates(&state, filtered);
        state.active = state.active.min((count + usize::from(create)).saturating_sub(1));
        // Whether the row `n` can be chosen: every option but a disabled one, and the creating row.
        let on = |ui: &Ui<'_>, matches: &[(usize, Range<u32>)], filtered: bool, n: usize| {
            let len = if filtered {
                matches.len()
            } else {
                options.len()
            };
            n >= len || !ui.is_off(off, if filtered { matches[n].0 } else { n })
        };

        // Arrows and Enter are handled here: the input would move its caret on Up and Down.
        let mut chosen = None;
        if !focused {
            // Keys held for a pass that did not come are stale once focus is gone.
            state.later.clear();
        }
        if focused {
            let keys = [Key::Up, Key::Down, Key::Enter];
            let taken = if open { &keys[..] } else { &keys[..2] };
            // The list stays as it is while an input method composes. Keys that came with text
            // wait for the input to take it, so they act on the options it leaves.
            let composing = !ui.ctx.input.preedit.is_empty();
            let pending = !ui.ctx.input.widget_text().is_empty() || ui.ctx.input.widget_pasted();
            let replay = std::mem::take(&mut state.later);
            let held = replay.iter().map(|&key| (true, key));
            let fresh = ui.ctx.input.widget_keys().iter().map(|&key| (false, key));
            for (replayed, key) in held.chain(fresh).filter(|_| !composing) {
                if pending && !replayed && keys.contains(&key) {
                    state.later.push(key);
                    ui.ctx.relayout = true;
                    continue;
                }
                match key {
                    Key::Up | Key::Down if !open => (open, opened) = (true, true),
                    Key::Down => {
                        let rows = count + usize::from(create);
                        let next =
                            (state.active + 1..rows).find(|&n| on(ui, &matches, filtered, n));
                        state.active = next.unwrap_or(state.active);
                    }
                    Key::Up => {
                        let next = (0..state.active).rfind(|&n| on(ui, &matches, filtered, n));
                        state.active = next.unwrap_or(state.active);
                    }
                    Key::Enter if open => {
                        let i = if filtered {
                            matches.get(state.active).map(|m| m.0)
                        } else {
                            (state.active < options.len()).then_some(state.active)
                        };
                        chosen = i.filter(|&i| !ui.is_off(off, i)).map(Row::Option);
                        if create && state.active == count {
                            chosen = Some(Row::Create);
                        }
                    }
                    // Backspace with nothing typed removes the last chosen option that can be.
                    Key::Backspace if state.query.is_empty() && !pending => {
                        if let Chosen::Many(values) = &mut value {
                            let removable = |v: &V| {
                                let at = options.iter().position(|(o, _)| o == v);
                                at.is_none_or(|i| !ui.is_off(off, i))
                            };
                            if let Some(at) = values.iter().rposition(removable) {
                                values.remove(at);
                                response.changed = true;
                            }
                        }
                        continue;
                    }
                    _ => continue,
                }
                state.reveal = true;
            }
            // A key held for the next pass leaves the input as the list would have taken it,
            // so the text field under it does not also act on it.
            let take = match pending {
                true => &keys[..],
                false => taken,
            };
            ui.ctx.input.widget_keys_mut().retain(|key| !take.contains(key));
            ui.ctx.claim_keys(KeySet::of(take));
        }
        if opened {
            let first = match &value {
                Chosen::One(v) => options.iter().position(|(o, _)| o == *v),
                Chosen::Many(values) => options.iter().position(|(o, _)| values.contains(o)),
            };
            (state.active, state.reveal, state.typed) = (first.unwrap_or(0), true, false);
            // Typing replaces the chosen option's text.
            (ui.ctx.focus, ui.ctx.tabbed) = (Some(input), Some(input));
        }

        // The field.
        let (px, gap, font) = (size.padding(&t) * 12.0 / 14.0, 8.0, size.font(&t));
        let height = size.height(&t);
        let width = width.unwrap_or_else(|| {
            if multiple {
                return Sizing::Fixed(MULTI_WIDTH);
            }
            let widest = widest(ui, id, options.iter().map(|(_, l)| l), font);
            let widest = widest.max(ui.measure(placeholder.clone(), font));
            // The caret, the gap, the arrow and a 1 px border on each side.
            Sizing::Fixed(widest + 2.0 * px + gap + CHEVRON.0 + 4.0)
        });
        // Chosen options sit as close to the border on the left as above and below.
        let chips = matches!(&value, Chosen::Many(values) if !values.is_empty());
        let hovered = response.hovered || ui.respond(input).hovered;
        let hover = ui.ctx.animate(id, 0, if hovered { 1.0 } else { 0.0 });
        let ring = ui.ctx.animate(id, 1, if focused { 1.0 } else { 0.0 });
        // As the chosen options wrap onto another line the field grows smoothly, not at once.
        let natural = ui.ctx.local_rect_of(chosen_box).map(|r| r.h.max(height));
        let eased = natural.map(|h| {
            let shown = ui.ctx.animate_length_effect(id, 2, h, REVEAL, MotionEffect::Popup);
            (h, shown)
        });
        // Always the eased height once it is known: the frame an option is added draws the old
        // height, and the next ones ease to the new.
        let sized = match eased {
            Some((natural, shown)) if shown != natural => Style::row().h(shown).overflow_hidden(),
            Some((natural, _)) => Style::row().h(natural),
            None => Style::row().min_h(height),
        };
        let style = sized
            .w(width)
            .gap(gap)
            .pl(if chips { CHIP_GAP } else { px })
            .pr(px)
            .bg(t.surface)
            .field_frame(&t, (hover, ring, ring), ui.invalid)
            .rounded(t.radius)
            .dimmed(&t, disabled);
        let node = ui.open(style, Content::Box);
        if !disabled {
            ui.ctx.widgets.push((id, node));
        }
        // Until the user types, the field of one option shows the chosen one.
        if !state.typed || !open {
            state.typed = false;
            let label = match &value {
                Chosen::One(v) => options.iter().find(|(o, _)| o == *v).map(|(_, label)| label),
                Chosen::Many(_) => None,
            };
            let shown = label.map_or(0..0, |label| ui.push_text(label));
            let shown = &ui.ctx.strings[shown.start as usize..shown.end as usize];
            if state.query != shown {
                state.query.clear();
                state.query.push_str(shown);
            }
        }
        let mut removed = None;
        let typed = ui.nested(id, |ui| {
            let mut field = None;
            if let Chosen::Many(values) = &value {
                // Chosen options and the text wrap together, a little inside the border.
                let chip = height - 2.0 - 2.0 * CHIP_GAP;
                let wrap = Style::row().flex_wrap().w_fill().gap(CHIP_GAP).py(CHIP_GAP);
                let wrap = ui.open(wrap, Content::Box);
                if !ui.disabled {
                    ui.ctx.widgets.push((chosen_box, wrap));
                }
                for (n, v) in values.iter().enumerate() {
                    if let Some(i) = options.iter().position(|(o, _)| o == v) {
                        let label = ui.push_text(&options[i].1);
                        let locked = ui.is_off(off, i) && !ui.disabled;
                        if chip_of(ui, chip_id(id, n), label, (chip, font), locked) {
                            removed = Some(n);
                        }
                    }
                }
                // Text being typed has room of its own; an empty field at rest takes no line.
                let resting = !focused && state.query.is_empty() && !values.is_empty();
                let room = if resting { 1.0 } else { INPUT_MIN };
                field = Some(Style::row().w_fill().min_w(room).h(chip));
            }
            if let Some(style) = field {
                ui.open(style, Content::Box);
            }
            let mut text = ui.text_input(&mut state.query).bare().w_fill();
            text = match size {
                Size::Small => text.small(),
                Size::Medium => text,
                Size::Large => text.large(),
            };
            let none = match &value {
                Chosen::One(_) => true,
                Chosen::Many(values) => values.is_empty(),
            };
            if none {
                text = text.placeholder_range(placeholder.clone());
            }
            let typed = text.changed();
            if field.is_some() {
                ui.ctx.tree.close();
                ui.ctx.tree.close();
            }
            chevron(ui);
            typed
        });
        ui.ctx.tree.close();
        if let (Some(n), Chosen::Many(values)) = (removed, &mut value) {
            values.remove(n);
            response.changed = true;
        }
        if typed {
            // The matches changed: show them, from the first.
            (state.typed, state.active, state.reveal) = (true, 0, true);
            open = true;
        }

        let shown = ui.float_shown(input, open);
        if shown > 0.0 {
            // The text field can open the popup while it is being built.
            if !matches_built && state.filters() {
                state.collect_matches(ui, options, &mut matches);
                filtered = true;
                create = creates(&state, filtered);
            }
            let (pointer, moved);
            (pointer, moved) = (ui.ctx.input.pointer, ui.ctx.input.pointer != state.pointer);
            state.pointer = pointer;
            // The highlight rests on an option that can be chosen.
            let count = if filtered {
                matches.len()
            } else {
                options.len()
            };
            let rows = count + usize::from(create);
            if state.active < rows && !on(ui, &matches, filtered, state.active) {
                let mut after = (state.active..rows).chain(0..state.active);
                let next = after.find(|&n| on(ui, &matches, filtered, n));
                state.active = next.unwrap_or(state.active);
            }
            let is_chosen = |i: usize| match &value {
                Chosen::One(v) => options[i].0 == **v,
                Chosen::Many(values) => values.contains(&options[i].0),
            };
            // The text of the creating row: only a list that is shown needs it.
            state.create = create.then(|| {
                let locale = ui.ctx.locale;
                ui.push_text(Create {
                    pattern: locale.create,
                    text: state.query.trim(),
                })
            });
            let clicked = panel(
                ui,
                response,
                filtered.then_some(matches.as_slice()),
                options,
                &mut state,
                (moved, open, shown, off),
                is_chosen,
            );
            chosen = chosen.or(clicked);
        }
        if chosen == Some(Row::Create) {
            if let Some(created) = created.take() {
                *created = Some(state.query.trim().to_owned());
            }
            // The app adds the option; the field waits, empty, for it.
            state.query.clear();
            (state.typed, state.active) = (false, 0);
            if !multiple {
                open = false;
                ui.ctx.tabbed = Some(input);
            }
            ui.ctx.relayout = true;
        } else if let Some(Row::Option(i)) = chosen {
            let option = &options[i].0;
            match &mut value {
                Chosen::One(v) => {
                    response.changed |= **v != *option;
                    **v = option.clone();
                    // The list closes, and the field shows the choice.
                    open = false;
                    ui.ctx.tabbed = Some(input);
                }
                Chosen::Many(values) => {
                    // Choosing again removes it; the list stays for the next one.
                    match values.iter().position(|v| v == option) {
                        Some(at) => drop(values.remove(at)),
                        None => values.push(option.clone()),
                    }
                    response.changed = true;
                    state.query.clear();
                }
            }
            state.typed = false;
            ui.ctx.relayout = true;
        }
        match open {
            true => drop(ui.ctx.popups.insert(id, frame)),
            false => drop(ui.ctx.popups.remove(&id)),
        }
        // The input is the combobox to assistive technology.
        if let Some(access) = ui.ctx.access.iter_mut().rev().find(|a| a.id == input) {
            (access.expanded, access.owner) = (Some(open), Some(id));
        }
        state.matches = matches;
        ui.local_mut((id, "combobox"), State::default, |kept| *kept = state);
        response
    }
}
