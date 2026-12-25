//! `Widget` 实现：绘制文本输入的框、文本、占位符、图标、光标与选区，并处理焦点、指针、拖拽与键盘交互。

use super::*;

impl Widget for TextInput<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        let TextInput {
            value,
            placeholder,
            width,
            height: tall,
            rows,
            max_rows,
            mono,
            no_wrap,
            autofocus,
            bare,
            unframed,
            password,
            revealable,
            read_only,
            max_length,
            icon,
            icon_end,
            clearable,
            size: control,
            min_text,
            highlights,
        } = self;
        let rows = if password { None } else { rows };
        let id = ui.next_id(Kind::Input);
        let disabled = ui.disabled;
        if autofocus && !disabled && ui.ctx.full_rect_of(id).is_none() {
            ui.ctx.request_autofocus(id);
        }
        let mut response = ui.respond(id);
        let theme = ui.ctx.theme;
        let size = control.font(&theme);
        let face = if mono {
            Font::mono(size)
        } else {
            Font::ui(size)
        };
        let metrics = ui.renderer.font_system().metrics(face);
        let line = (metrics.ascent + metrics.descent).ceil();
        let pad = (
            control.padding(&theme) * 10.0 / 14.0,
            ((control.height(&theme) - line) / 2.0).max(2.0),
        );
        let pad = if unframed { (0.0, 0.0) } else { pad };
        let multiline = rows.is_some();
        // A height set by the app replaces the growing; a single line has none to set.
        let tall = tall.filter(|_| multiline);
        let max_rows = max_rows.filter(|_| tall.is_none());
        // Icons or a clear button move the border to the outer row and drop the side padding.
        let revealable = password && revealable;
        let grouped =
            !multiline && (icon.is_some() || icon_end.is_some() || clearable || revealable);
        let inset = if grouped { 0.0 } else { pad.0 };
        let (group, clear) = (id.with("group"), id.with("clear"));
        let clear_response = ui.respond(clear);
        let cleared = clearable && !read_only && clear_response.clicked;
        let focus_group = grouped && (cleared || ui.respond(group).clicked);
        let clear_hover = grouped && clear_response.hovered;
        // Shown as typed while its button is on; hidden again when the input goes away.
        let reveal = id.with("reveal");
        let frame = ui.ctx.frames;
        let mut revealed = revealable && ui.ctx.toggles.get(&reveal).is_some_and(|&(on, _)| on);
        let reveal_response = revealable.then(|| ui.respond(reveal));
        if reveal_response.is_some_and(|r| r.clicked) {
            revealed = !revealed;
        }
        if revealable {
            ui.ctx.toggles.insert(reveal, (revealed, frame));
        }
        let focus_group = focus_group || reveal_response.is_some_and(|r| r.clicked);
        let reveal_hover = reveal_response.is_some_and(|r| r.hovered);
        let transform = ui.ctx.widget_transform(id);
        let last = ui.ctx.local_rect_of(id).unwrap_or(response.last_rect);
        let view = (last.w - 2.0 * inset, last.h - 2.0 * pad.1);
        // Without a width, a multiline input cannot wrap, nor a focused one show its caret;
        // rebuild after layout.
        if (multiline || autofocus) && last.w <= 0.0 {
            ui.ctx.relayout = true;
        }

        // Its text scrolls as a scroll area does, down a multiline input, across another, and both
        // ways where lines are kept whole, following the caret when it moves.
        let sideways = (multiline && no_wrap).then(|| across(id));
        let corner = sideways.is_some() && ui.has_corner(id);
        let state = ui.scroll_state(id, corner);
        let x_state = sideways.map(|x| ui.scroll_state(x, corner));
        let offset = state.metrics().offset;
        let scroll = if multiline {
            (x_state.map_or(0.0, |x| x.metrics().offset), offset)
        } else {
            (offset, 0.0)
        };

        // The text and its caret, as the pointer, touch and keys change them this frame.
        let ctx = &mut *ui.ctx;
        let (kept, stored_goal) = ctx
            .carets
            .get(&id)
            .map_or((None, None), |caret| (Some(caret.cursor), caret.goal));
        let (wrapped, lines) = match multiline {
            true => ctx.wraps.remove(&id).map(|(w, l, _)| (w, l)).unwrap_or_default(),
            false => (Default::default(), std::mem::take(&mut ctx.scratch_lines)),
        };
        let cursor = match kept {
            Some(cursor) => cursor.clamp(value),
            None => Cursor::at(value.len()),
        };
        // A vertical run keeps its column only while the caret stays where that run left it.
        let goal = stored_goal.filter(|(at, _)| *at == cursor).map(|(_, x)| x);
        let before = cursor;
        // The text shown while an input method composes.
        let mut composed = std::mem::take(&mut ctx.composed);
        let mut editor = Editor {
            id,
            value,
            cursor,
            goal,
            lines,
            wrapped,
            layout: Layout {
                renderer: ui.renderer,
                size,
                advance: match multiline {
                    true => crate::wrap::line_advance(line, size),
                    false => line,
                },
                // Where a right-to-left line is placed within the text area.
                area_width: view.0,
                password: password && !revealed,
                mono,
            },
            // Before the width is known, only paragraphs break: a pixel would put every
            // character on a line of its own.
            wrap: multiline.then_some(if last.w > 0.0 && !no_wrap {
                view.0.max(1.0)
            } else {
                f32::INFINITY
            }),
            multiline,
            across: !multiline || no_wrap,
            read_only,
            max_length,
        };
        if let Some(history) = ctx.histories.get_mut(&id) {
            history.1 = ctx.frames;
        }
        let set_by_access = ctx.access_value.take_if(|(target, _)| *target == id);
        if let Some((_, text)) = set_by_access.filter(|_| !read_only) {
            response.changed |= editor.set(ctx, text);
        }
        if cleared && !editor.value.is_empty() {
            editor.replace(ctx, 0..editor.value.len(), "", Join::Never);
            response.changed = true;
        }
        // Edits the app asked for, in order, each replacement an undo step of its own.
        while let Some(at) = ctx.text_requests.iter().position(|(target, _)| *target == id) {
            // Inside the text, and on its characters' boundaries.
            let within = |range: Range<usize>| Cursor::span(range.start, range.end);
            match ctx.text_requests.remove(at).1 {
                TextRequest::Replace(range, text) => {
                    let range = within(range).clamp(editor.value).selection();
                    editor.replace(ctx, range, &text, Join::Never);
                    response.changed = true;
                }
                TextRequest::Select(range) => {
                    editor.cursor = within(range).clamp(editor.value);
                    editor.goal = None;
                }
            }
        }
        if focus_group && !disabled {
            (ctx.focus, ctx.focus_claimed) = (Some(id), true);
        }
        editor.relayout();
        let to_text = |p: (f32, f32)| {
            let (x, y) = transform.inverse_point(p);
            (x - last.x - inset + scroll.0, y - last.y - pad.1 + scroll.1)
        };
        let focused = editor.events(ctx, &mut response, multiline, disabled, read_only, to_text);

        let advance = editor.layout.advance;
        let shown_frame = editor.frame(
            ctx,
            &mut response,
            Frame {
                focused,
                highlights: highlights.clone(),
                before,
                kept,
                line,
                least_rows: rows,
                max_rows,
                view,
                scroll,
                sideways,
                last,
                inset,
                pad_bottom: pad.1,
                transform,
            },
            &mut composed,
        );

        // The frame: its border follows hover and focus, and icons sit in an outer row.
        if response.hovered || response.pressed {
            ui.ctx.cursor = CursorIcon::Text;
        }
        // Hovered over its scrollbars too, which lie on top of it.
        let mut bars = [Some(id), sideways].into_iter().flatten();
        let over_bar = !disabled && bars.any(|bar| ui.ctx.hot == Some(thumb_id(bar)));
        let hover = ui.ctx.animate(id, 0, f32::from(response.hovered || over_bar));
        let ring = ui.ctx.animate(id, 1, if focused { 1.0 } else { 0.0 });
        let invalid = ui.invalid;
        let height = line + advance * (shown_frame.rows - 1) as f32;
        // With the caret after the text.
        let min_width = match min_text > 0.0 {
            true => min_text + 2.0 * pad.0 + 2.0,
            false => 0.0,
        };
        let framed = |base: Style| {
            let base = base.w(width).min_w(min_width).px(pad.0);
            let base = base.h(tall.unwrap_or(Sizing::Fixed(height + 2.0 * pad.1)));
            let base = match unframed {
                true => base,
                false => (base.rounded(theme.radius).bg(theme.surface)).field_frame(
                    &theme,
                    (hover, ring, ring),
                    invalid,
                ),
            };
            base.dimmed(&theme, disabled)
        };
        let style = if bare {
            Style::default().w(width).h(height)
        } else if grouped {
            Style::default().w(Sizing::FILL).h(height + 2.0 * pad.1).py(pad.1)
        } else {
            framed(Style::default()).py(pad.1)
        };
        // Drawn by whole physical pixels, as scroll areas are: by fractions, characters of different
        // widths round apart from each other and their spacing shifts as the text scrolls.
        let scale = ui.effective_scale();
        let px = (
            scroll_px(shown_frame.scroll.0, scale),
            scroll_px(shown_frame.scroll.1, scale),
        );
        let scroll = (px.0 as f32 / scale, px.1 as f32 / scale);
        // Before the lines go back to the context with the element.
        let extent = editor.extent();
        // Candidates open where the composition starts, not along with its caret.
        let start = shown_frame.composition.as_ref().map(|c| editor.point(c.range.start));
        let shown = (
            focused,
            shown_frame.caret_shown,
            shown_frame.composition.as_ref(),
        );
        let (element, text, placeholder_shown, caret) = editor.element(
            ui,
            (placeholder, highlights),
            shown,
            shown_frame.caret_point,
            scroll,
        );
        let caret = start.map_or(caret, |(x, y)| {
            let (x, y) = ((x - scroll.0).max(0.0), (y - scroll.1).max(0.0));
            Rect::new(x, y, caret.w, caret.h)
        });
        ui.ctx.composed = composed;
        let muted = theme.muted_foreground;
        let glyph = size + 2.0;
        if grouped {
            let outer = ui.open(framed(Style::row().gap(theme.spacing * 0.75)), Content::Box);
            if !disabled {
                ui.ctx.widgets.push((group, outer));
            }
            if let Some(icon) = icon {
                ui.icon_slot(&icon, glyph, muted);
            }
        }
        let node = ui.open(style, element);
        let n = &mut ui.ctx.tree.nodes[node as usize];
        n.extent = extent;
        n.scroll = px;
        ui.ctx.scrollers.push((id, node, !multiline));
        if let Some(x) = sideways {
            ui.ctx.scrollers.push((x, node, true));
        }
        // Before its scrollbars, which lie over it and take their own presses.
        ui.interactive(id, node);
        if multiline {
            ui.scrollbar(id, state, corner, Scrollbar::Hover);
        }
        if let (Some(x), Some(x_state)) = (sideways, x_state) {
            ui.scrollbar(x, x_state, corner, Scrollbar::Hover);
        }
        ui.ctx.tree.close();
        // Only an editable input asks for the IME and soft keyboard; read-only text is still
        // selected and copied through keys and touch.
        if focused && !read_only {
            ui.ctx.ime = Some(ImeTarget { id, node, caret });
        }
        // Sets the first baseline so the text aligns with labels in a row.
        ui.ctx.tree.set_baseline(node, crate::paint::baseline_in(&metrics, line));
        if grouped {
            if clearable && !read_only && shown_frame.filled {
                let color = if clear_hover { theme.foreground } else { muted };
                let button = ui.icon_leaf(IconName::Close, glyph, color);
                if !disabled {
                    ui.ctx.widgets.push((clear, button));
                    if clear_hover {
                        ui.ctx.cursor = CursorIcon::Pointer;
                    }
                }
                let label = ui.push_text(ui.ctx.locale().clear);
                let access = ui.describe(clear, button, accesskit::Role::Button);
                (access.label, access.disabled) = (label, disabled);
            }
            if revealable {
                let color = if reveal_hover {
                    theme.foreground
                } else {
                    muted
                };
                let icon = if revealed {
                    IconName::EyeOff
                } else {
                    IconName::Eye
                };
                let button = ui.icon_leaf(icon, glyph, color);
                if !disabled {
                    ui.ctx.widgets.push((reveal, button));
                    if reveal_hover {
                        ui.ctx.cursor = CursorIcon::Pointer;
                    }
                }
                let locale = ui.ctx.locale();
                let label = if revealed {
                    locale.hide_password
                } else {
                    locale.show_password
                };
                let label = ui.push_text(label);
                let access = ui.describe(reveal, button, accesskit::Role::Button);
                (access.label, access.disabled) = (label, disabled);
                access.toggled = Some(revealed);
            }
            if let Some(icon) = icon_end {
                ui.icon_slot(&icon, glyph, muted);
            }
            ui.ctx.tree.close();
        }
        let role = if bare {
            accesskit::Role::ComboBox
        } else if password {
            accesskit::Role::PasswordInput
        } else if multiline {
            accesskit::Role::MultilineTextInput
        } else {
            accesskit::Role::TextInput
        };
        let access = ui.describe(id, node, role);
        if placeholder_shown {
            access.placeholder = text;
        } else {
            access.value = shown_frame.committed.unwrap_or(text);
        }
        (access.disabled, access.read_only) = (disabled, read_only);
        response
    }
}
