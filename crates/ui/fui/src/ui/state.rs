//! 本地状态、焦点与交互状态查询。

use super::*;

impl<'a> Ui<'a> {
    /// Returns a copy of the state under `key`, created with `init` the first time.
    ///
    /// Kept while declared each frame. Keys are scoped to the container. See [`Ui::local_mut`].
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Ui;
    ///
    /// /// Text shown only after a click; each spoiler remembers whether it is open.
    /// fn spoiler(ui: &mut Ui<'_>, text: &str) {
    ///     ui.column().gap(4).children(|ui| {
    ///         let open = ui.local("open", || false);
    ///         if ui.button(if open { "Hide" } else { "Show" }).ghost().clicked() {
    ///             ui.local_mut("open", || false, |open| *open = !*open);
    ///         }
    ///         if open {
    ///             ui.text(text);
    ///         }
    ///     });
    /// }
    /// # fui::doctest::show(move |ui| {
    /// spoiler(ui, "The butler did it.");
    /// spoiler(ui, "It was all a dream.");
    /// # });
    /// ```
    pub fn local<T: Clone + 'static>(&mut self, key: impl Hash, init: impl FnOnce() -> T) -> T {
        self.local_mut(key, init, |value| value.clone())
    }

    /// Calls `f` with the state under `key`, created with `init` the first time.
    ///
    /// See [`Ui::local`]. The value need not be `Clone`; it drops once no longer declared.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Rect;
    /// # fui::doctest::show(move |ui| {
    /// // Where the current drag started, kept only while the canvas is shown.
    /// let pad = ui.canvas(200, 80).paint(|_| {});
    /// let pointer = ui.pointer();
    /// let start = ui.local_mut("drag", || None::<(f32, f32)>, |start| {
    ///     if !pad.pressed() {
    ///         *start = None;
    ///     } else if start.is_none() {
    ///         *start = pointer;
    ///     }
    ///     *start
    /// });
    /// if let (Some((x0, _)), Some((x, _))) = (start, pointer) {
    ///     ui.text(format_args!("Dragged {:.0} px", x - x0));
    /// }
    /// # });
    /// ```
    pub fn local_mut<T: 'static, R>(
        &mut self,
        key: impl Hash,
        init: impl FnOnce() -> T,
        f: impl FnOnce(&mut T) -> R,
    ) -> R {
        let id = self.parent.with(("local", key));
        let frame = self.ctx.frames;
        let slot = (self.ctx.locals).entry(id).or_insert_with(|| (Box::new(()), frame));
        slot.1 = frame;
        if let Some(value) = slot.0.downcast_mut::<T>() {
            return f(value);
        }
        // First declaration, or the key changed type.
        let mut value = Box::new(init());
        let result = f(&mut value);
        slot.0 = value;
        result
    }

    pub(super) fn peek_id(&self, kind: Kind) -> Id {
        let k = kind as usize;
        self.parent.with((k as u8, self.counts[k]))
    }

    pub(super) fn next_id(&mut self, kind: Kind) -> Id {
        let id = self.peek_id(kind);
        self.counts[kind as usize] += 1;
        id
    }

    pub(super) fn nested<R>(&mut self, id: Id, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let saved = (self.parent, self.counts);
        (self.parent, self.counts) = (id, [0; KINDS]);
        let result = f(self);
        (self.parent, self.counts) = saved;
        result
    }

    /// Focuses on press (without a ring) and claims `keys` while focused. Returns whether it is
    /// focused, and the strength of its ring, which fades in. Also call [`Self::focus_order`] once
    /// the node exists.
    pub(super) fn take_focus(&mut self, id: Id, keys: KeySet) -> (bool, f32) {
        if self.disabled || self.inert {
            return (false, 0.0);
        }
        let ctx = &mut *self.ctx;
        if ctx.input.pressed && ctx.hot == Some(id) {
            ctx.focus = Some(id);
            ctx.focus_claimed = true;
            ctx.focus_visible = false;
        }
        self.focus_state(id, keys)
    }

    /// The keyboard focus and ring without also taking focus from a pointer press.
    pub(super) fn focus_state(&mut self, id: Id, keys: KeySet) -> (bool, f32) {
        let ctx = &mut *self.ctx;
        let focused = ctx.focus == Some(id);
        if focused {
            ctx.claim_keys(keys);
        }
        let ring = ctx.fade(id, RING_SLOT, focused && ctx.focus_visible, 1.0);
        (focused, ring)
    }

    /// Registers the widget for pointer and Tab focus unless disabled.
    pub(super) fn interactive(&mut self, id: Id, node: u32) {
        if !self.disabled {
            self.ctx.widgets.push((id, node));
        }
        self.focus_order(id, node);
    }

    pub(super) fn describe(&mut self, id: Id, node: u32, role: Role) -> &mut Access {
        let access = &mut self.ctx.access;
        access.push(Access::new(id, node, role));
        let last = access.len() - 1;
        &mut access[last]
    }

    pub(super) fn text_of(&self, node: u32) -> Range<u32> {
        match &self.ctx.elements[node as usize] {
            Content::Text { text, .. } => text.clone(),
            _ => 0..0,
        }
    }

    /// Gives a composite widget the keyboard, the pointer and the press that one of its parts
    /// has. Its parts start at `widgets` and `tab_stops` of this frame's: the second thumb of a
    /// range slider is only the latter. A disabled one has none of them, though the keyboard may
    /// still rest on it.
    pub(super) fn take_from_parts(
        &mut self,
        response: &mut Response,
        (widgets, tab_stops): (usize, usize),
        disabled: bool,
    ) {
        let live = !(disabled || self.disabled);
        let id = response.id;
        // Kept apart from the parts, one of which may have the whole's id.
        let whole = id.with("composite");
        let stops = &self.ctx.focusables[tab_stops..];
        let on_stop = stops.iter().any(|&(stop, _)| Some(stop) == self.ctx.focus);
        self.ctx.parts.extend(stops.iter().map(|&(stop, _)| (id, stop)));
        // The edit menu of a part is declared apart from it, at the end of the frame.
        let in_menu = (self.ctx.text_menu)
            .is_some_and(|menu| self.within(id, widgets, Some(menu.target)))
            && self.ctx.focus_held.contains(&whole);
        let within = on_stop || self.within(id, widgets, self.ctx.focus);
        response.focused = live && (within || in_menu);
        response.lost_focus = !response.focused && self.ctx.focus_held.contains(&whole);
        response.released |= live && self.within(id, widgets, self.ctx.released);
        // For the pointer, only what lies in the widget's box: not its popup, declared with it.
        let area = response.last_rect;
        let on = |target: Option<Id>| {
            let inside = target.and_then(|t| self.ctx.rects_of(t));
            let inside =
                inside.is_some_and(|(_, r)| area.contains(r.x + r.w / 2.0, r.y + r.h / 2.0));
            live && inside && self.within(id, widgets, target)
        };
        response.hovered |= on(self.ctx.hovered());
        response.secondary_clicked |= on(self.ctx.secondary);
        response.middle_clicked |= on(self.ctx.middle_clicked);
        if response.focused {
            self.ctx.focus_holders.push(whole);
        }
    }

    /// Whether `target` is `id` or an inner widget from index `widgets`.
    pub(super) fn within(&self, id: Id, widgets: usize, target: Option<Id>) -> bool {
        target.is_some_and(|t| t == id || self.ctx.widgets[widgets..].iter().any(|&(w, _)| w == t))
    }

    /// Adds a Tab stop. A disabled widget is none, though a [field](Ui::field) still names it.
    pub(super) fn focus_order(&mut self, id: Id, node: u32) {
        self.ctx.first_control.get_or_insert(id);
        if !self.disabled {
            self.ctx.focusables.push((id, node));
        }
    }

    /// As [`focus_order`](Self::focus_order), for an item of a group that Tab enters once: where
    /// not its `stop`, Tab passes over it, though the app, a click and the arrows focus it.
    pub(super) fn focus_item(&mut self, id: Id, node: u32, stop: bool) {
        self.focus_order(id, node);
        if !stop && !self.disabled {
            self.ctx.tab_skipped.insert(id);
        }
    }

    pub(super) fn activated(&mut self, focused: bool) -> bool {
        let activated = focused
            && self
                .ctx
                .input
                .widget_keys()
                .iter()
                .any(|k| matches!(k, Key::Space | Key::Enter));
        if activated {
            self.ctx.keyboard_activation = self.ctx.focus;
        }
        activated
    }

    /// Moves among `len` (> 0) choices, applying keys in the order they arrived. The arrows stop
    /// at the ends and choose the first item from no selection; `ends`, if given, go straight to
    /// the first and last items. Returns the choice and whether it changed.
    pub(super) fn arrow_choice(
        &self,
        (back, forward): (Key, Key),
        ends: Option<(Key, Key)>,
        mut current: Option<usize>,
        len: usize,
        off: (u32, u32),
    ) -> (Option<usize>, bool) {
        let on = |&i: &usize| !self.is_off(off, i);
        let mut changed = false;
        for &key in self.ctx.input.widget_keys() {
            let next = match key {
                _ if ends.is_some_and(|(first, _)| key == first) => (0..len).find(on),
                _ if ends.is_some_and(|(_, last)| key == last) => (0..len).rfind(on),
                _ if key == back => match current {
                    Some(i) => (0..i).rfind(on),
                    None => (0..len).find(on),
                },
                _ if key == forward => (current.map_or(0, |i| i + 1)..len).find(on),
                _ => continue,
            };
            if next.is_some() {
                changed |= next != current;
                current = next;
            }
        }
        (current, changed)
    }

    /// Notes which of `options` have a value among `values`, for [`Self::is_off`].
    pub(super) fn note_off<V: PartialEq, T>(
        &mut self,
        options: &[(V, T)],
        values: &[V],
    ) -> (u32, u32) {
        let items = &mut self.ctx.disabled_items;
        let start = items.len() as u32;
        let off = (options.iter().enumerate()).filter(|(_, (value, _))| values.contains(value));
        items.extend(off.map(|(i, _)| i as u32));
        (start, items.len() as u32)
    }

    /// Whether the option at `index` is among those noted as `off`.
    pub(super) fn is_off(&self, off: (u32, u32), index: usize) -> bool {
        let items = &self.ctx.disabled_items[off.0 as usize..off.1 as usize];
        items.binary_search(&(index as u32)).is_ok()
    }
}
