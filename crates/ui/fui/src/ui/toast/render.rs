//! Toast 队列的渲染：定位、进场与退场动画、卡片及关闭按钮。

use super::*;

impl Ui<'_> {
    /// Advances the timers and declares the toasts. Runs after the application's UI.
    pub(crate) fn toasts(&mut self) {
        if self.ctx.toasts.is_empty() {
            return;
        }
        let now = self.ctx.now();
        let pointer = self.ctx.input.pointer;
        let focus = self.ctx.focus;
        let focused = |t: &Entry| focus.is_some() && t.buttons.contains(&focus);
        // The pointer on the stack, or focus in it, opens it and stops the timers. The stack is
        // the toasts and the gaps between them.
        let around =
            (self.ctx.toasts.iter())
                .filter_map(|t| self.ctx.full_rect_of(t.id))
                .reduce(|a, b| {
                    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
                    Rect::new(
                        x,
                        y,
                        a.right().max(b.right()) - x,
                        a.bottom().max(b.bottom()) - y,
                    )
                });
        let on_stack = pointer.zip(around).is_some_and(|((x, y), r)| r.contains(x, y));
        let paused = on_stack || self.ctx.toasts.iter().any(focused);
        // Escape closes the toast holding focus.
        if self.ctx.input.keys.contains(&Key::Escape)
            && let Some(t) = self.ctx.toasts.iter_mut().find(|t| focused(t))
        {
            t.closing = true;
            self.ctx.input.keys.retain(|&k| k != Key::Escape);
        }
        // Older toasts past the limit, at the front of the queue.
        let hidden = self.ctx.toasts.len().saturating_sub(VISIBLE);
        let mut wake: Option<Instant> = None;
        for t in self.ctx.toasts.iter_mut() {
            if t.closing || t.duration.is_none() {
                continue;
            }
            if paused {
                if let Some(deadline) = t.deadline.take() {
                    t.left = deadline.saturating_duration_since(now);
                }
                continue;
            }
            let deadline = *t.deadline.get_or_insert(now + t.left);
            if deadline <= now {
                t.closing = true;
            } else {
                wake = Some(wake.map_or(deadline, |w| w.min(deadline)));
            }
        }
        if let Some(at) = wake {
            self.ctx.wake_at(at);
        }
        // Hidden toasts close without fading.
        let mut i = 0;
        self.ctx.toasts.retain(|t| {
            let keep = !(t.closing && i < hidden);
            i += 1;
            keep
        });
        self.build_toasts(paused);
    }

    /// Declares the toasts in a full-window, pointer-transparent overlay: the newest three, and
    /// those on their way in or out.
    ///
    /// Closed, the stack shows the newest toast with the edges of two older ones behind it;
    /// `open`, each one in full, the newest nearest the window's edge. Every toast eases to
    /// where it belongs, whatever changed: a new toast, one closing, or the stack opening.
    pub(super) fn build_toasts(&mut self, open: bool) {
        let t = self.ctx.theme;
        let (safe, own) = (self.ctx.insets, self.ctx.toast_insets);
        let bar = self.ctx.title_bar_insets.height;
        let (window, height) = self.renderer.logical_size();
        let narrow = window < NARROW;
        let position = self.ctx.toast_position;
        // The safe area, a title bar and the app's own bars overlap at an edge: the deepest counts.
        let padding = Edges {
            left: safe.left.max(own.left) + MARGIN,
            top: safe.top.max(bar).max(own.top) + MARGIN,
            right: safe.right.max(own.right) + MARGIN,
            bottom: safe.bottom.max(own.bottom) + MARGIN,
        };
        let inner = (
            (window - padding.left - padding.right).max(0.0),
            (height - padding.top - padding.bottom).max(0.0),
        );
        let width = if narrow {
            inner.0
        } else {
            t.wider(WIDTH).min(inner.0)
        };
        use ToastPosition::*;
        let left = match position {
            TopLeft | BottomLeft => 0.0,
            TopCenter | BottomCenter => (inner.0 - width) / 2.0,
            TopRight | BottomRight => inner.0 - width,
        };
        let mut entries = std::mem::take(&mut self.ctx.toasts);
        // From the newest: how many are in front of each, and how tall those are together.
        // Closed, all are as tall as the newest one that has been measured.
        let front = entries.iter().rev().find(|e| !e.closing && e.natural > 0.0);
        let front = front.map_or(0.0, |e| e.natural);
        let (mut depth, mut before) = (0, 0.0);
        for entry in entries.iter_mut().rev() {
            if entry.closing {
                continue;
            }
            let behind = depth.min(VISIBLE - 1) as f32;
            entry.place = match open {
                true => (before, entry.natural, 0.0),
                false => (behind * PEEK, front, behind * INSET),
            };
            entry.shows = depth < VISIBLE;
            entry.leads = open || depth == 0;
            depth += 1;
            before += entry.natural + t.spacing;
        }
        let viewport = Style::stack().padding(padding);
        let place = crate::layout::Place::Fill;
        self.float_layer(place, viewport, false, |ui| {
            // Oldest first, so that newer ones lie over them.
            for entry in &mut entries {
                let show = !entry.closing && entry.shows;
                let target = if show { 1.0 } else { 0.0 };
                let shown =
                    ui.ctx.animate_slower_effect(entry.id, 0, target, REVEAL, MotionEffect::Popup);
                entry.opacity = shown;
                if shown <= 0.0 && !show {
                    continue;
                }
                let measured = entry.natural > 0.0;
                // Before it is measured it is not seen, and waits outside the edge to come in.
                let (offset, height, inset) = match measured {
                    true => entry.place,
                    false => (-ENTER, 0.0, entry.place.2),
                };
                let offset =
                    ui.ctx.animate_length_effect(entry.id, 1, offset, REVEAL, MotionEffect::Popup);
                let inset =
                    ui.ctx.animate_length_effect(entry.id, 3, inset, REVEAL, MotionEffect::Popup);
                let height = match measured {
                    true => ui.ctx.animate_length_effect(
                        entry.id,
                        2,
                        height,
                        REVEAL,
                        MotionEffect::Popup,
                    ),
                    false => 0.0,
                };
                let content = ui.ctx.animate_slower_effect(
                    entry.id,
                    4,
                    f32::from(entry.leads),
                    REVEAL,
                    MotionEffect::Popup,
                );
                let y = match position.top() {
                    true => offset,
                    false => inner.1 - offset - height,
                };
                let card = Card {
                    rect: Rect::new(left + inset, y, width - 2.0 * inset, height),
                    opacity: if measured { shown } else { 0.0 },
                    content,
                };
                ui.toast_card(entry, card);
            }
        });
        entries.retain(|e| !(e.closing && e.opacity <= 0.0));
        self.ctx.toasts = entries;
    }

    pub(super) fn toast_card(&mut self, entry: &mut Entry, card: Card) {
        let t = self.ctx.theme;
        let Rect { x, y, w, h } = card.rect;
        // A box of the height the stack gives it; the content keeps its own, and shows only
        // while the toast leads or the stack is open.
        let style = Style::stack()
            .w(w)
            .h(h)
            .offset(x, y)
            .bg(t.surface)
            .border(1, t.border)
            .rounded(t.radius_lg)
            .shadow(16, 4, t.shadow)
            .opacity(card.opacity);
        let node = self.open(style, crate::element::Content::Box);
        self.ctx.widgets.push((entry.id, node));
        let inside = entry.id.with("content");
        if let Some(rect) = self.ctx.full_rect_of(inside) {
            entry.natural = rect.h;
        }
        let pointer = self.ctx.input.pointer;
        let over = self.ctx.full_rect_of(entry.id).zip(pointer);
        let over = over.is_some_and(|(r, (x, y))| r.contains(x, y));
        let focus = self.ctx.focus;
        let focused = focus.is_some() && entry.buttons.contains(&focus);
        let style = Style::row()
            .w(w)
            .items_center()
            .p(t.spacing * 1.5)
            .gap(t.spacing * 1.5)
            .opacity(card.content);
        let content = self.open(style, crate::element::Content::Box);
        self.ctx.widgets.push((inside, content));
        let within = (self.ctx.widgets.len(), self.ctx.focusables.len());
        let icon = entry.icon.clone().or(match entry.tone {
            Tone::Neutral => None,
            tone => Some(tone.icon().into()),
        });
        let title = self.push_text(&entry.title);
        let description =
            (!entry.description.is_empty()).then(|| self.push_text(&entry.description));
        let action = entry.action.as_ref().map(|(label, key)| (self.push_text(label), *key));
        let fg = entry.tone.colors(&t).1;
        entry.buttons = [None; 2];
        self.nested(entry.id, |ui| {
            if let Some(icon) = icon {
                ui.icon_slot(&icon, t.font_size + 2.0, fg);
            }
            ui.column().w_fill().gap(2).children(|ui| {
                ui.text_from(title.clone());
                if let Some(d) = description.clone() {
                    ui.text_from(d).text_sm().muted();
                }
            });
            if let Some((label, key)) = action {
                let enabled = ui.ctx.action_enabled(key);
                let button = ui.button_from(label).small().disabled(!enabled);
                let response = button.response();
                entry.buttons[0] = Some(response.id());
                if response.clicked() {
                    ui.ctx.trigger(key);
                    entry.closing = true;
                }
            }
        });
        self.ctx.tree.close();
        // The close button sits on the corner, and shows while the pointer or focus is on the
        // toast.
        let leads = card.content >= 0.5;
        let reveal = self.ctx.animate(entry.id, 5, f32::from(leads && (over || focused)));
        let corner = Style::default().offset(w - CLOSE + CLOSE_OUT, -CLOSE_OUT).opacity(reveal);
        self.open(corner, crate::element::Content::Box);
        // A small round button of its own: a regular one would be too heavy on a corner. An id of
        // its own keeps it apart from the action button, with or without an action.
        let id = entry.id.with("close");
        let response = self.respond(id);
        let (focused, ring) = self.take_focus(id, KeySet::ACTIVATE);
        let hover = self.ctx.animate(id, 0, f32::from(response.hovered));
        let style = Style::row()
            .size(CLOSE, CLOSE)
            .center()
            .rounded(CLOSE / 2.0)
            .bg(t.surface)
            .border(1, t.border.mix(t.border_strong, hover))
            .focus_ring(&t, ring);
        let button = self.open(style, crate::element::Content::Box);
        self.interactive(id, button);
        if leads && !entry.closing {
            self.ctx.reveal_on_focus.push((id, node));
        }
        let color = t.muted_foreground.mix(t.foreground, hover);
        self.icon_leaf(IconName::Close, 10.0, color);
        self.ctx.tree.close();
        let label = self.push_text(self.ctx.locale.close);
        self.describe(id, button, accesskit::Role::Button).label = label;
        entry.buttons[1] = Some(id);
        if response.clicked || self.activated(focused) {
            entry.closing = true;
        }
        self.ctx.tree.close();
        self.ctx.tree.close();
        if !leads {
            // Behind another toast: nothing in it can be pointed at or focused.
            self.ctx.widgets.truncate(within.0);
            self.ctx.focusables.truncate(within.1);
        }
        let role = accesskit::Role::Status;
        let access = self.describe(entry.id, node, role);
        access.label = title;
        if let Some(d) = description {
            access.description = d;
        }
        access.live = Some(if entry.tone == Tone::Danger {
            accesskit::Live::Assertive
        } else {
            accesskit::Live::Polite
        });
    }
}
