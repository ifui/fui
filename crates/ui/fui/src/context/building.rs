//! 界面构建：开始、结束与作用域、主题、墨迹查询。

use super::*;

impl Context {
    pub(super) fn begin(&mut self) {
        self.position_read.set(false);
        self.pointer_tracked = false;
        // The framework's text follows the installed translations' language.
        #[cfg(feature = "i18n")]
        if let Some(locale) = crate::i18n::locale_since(&mut self.translations_seen) {
            self.set_locale(locale);
        }
        let now = self.input.time.unwrap_or_else(Instant::now);
        // From the first frame, whose time a host may give: the same in every run of a test.
        if self.last_time.is_none() {
            self.epoch = now;
        }
        // While transitions run, they advance by the time between frames, at most a 15 Hz
        // frame. After an idle spell, such as before a click, by one 60 Hz frame, so that a
        // transition starts at its beginning.
        let longest = if self.repaint { 1.0 / 15.0 } else { 1.0 / 60.0 };
        self.dt = self.last_time.map_or(0.0, |t| {
            now.saturating_duration_since(t).as_secs_f32().min(longest)
        });
        self.frame_dt = self.dt;
        self.last_time = Some(now);
        // Also while a scrolling finger rests.
        self.pointer.touch_scrolling = self.input.touch_scroll
            || (self.input.down && self.inertia.iter().any(|i| i.dragging().is_some()));
        let top = self.topmost(&self.hits);
        let (hot, decoration, tooltip, hot_scroll, hot_edge) = self.under_pointer();
        let moved = (hot, decoration, tooltip) != (self.hot, self.hot_decoration, self.hot_tooltip);
        if moved || self.hot_since.is_none() {
            self.hot_since = Some(now);
        }
        if moved {
            self.tooltip_pressed = false;
        }
        self.tooltip_pressed |= (hot.is_some() || tooltip.is_some()) && self.input.pressed;
        (self.hot, self.hot_decoration, self.hot_tooltip) = (hot, decoration, tooltip);
        (self.hot_scroll, self.hot_edge) = (hot_scroll, hot_edge);
        self.reset_pass();
        self.secondary = self.hot.filter(|_| self.input.secondary);
        self.touch_begin();
        self.repaint = false;
        self.relayout = false;
        self.fade_theme();
        let pointer = self.input.pointer;
        if let (Some(from), Some(to)) = (self.pointer.last_pointer, pointer)
            && from != to
        {
            self.pointer.pointer_move = Some((now, (to.0 - from.0, to.1 - from.1)));
        }
        let input = &self.input;
        let dragged = (input.down || input.middle_down)
            && !self.pointer.touch_scrolling
            && input.pointer != self.pointer.last_pointer;
        self.settle = input.pressed
            || input.secondary
            || input.released
            || input.middle_pressed
            || input.middle_released
            || input.back
            || input.forward
            || input.cancel
            || dragged
            || !input.keys.is_empty()
            || !input.text.is_empty()
            || !input.shortcuts.is_empty()
            || !input.dropped.is_empty()
            || input.dropped_text.is_some()
            || input.drag_ended.is_some()
            || input.file_dialog.is_some()
            || input.file_dialog_unavailable.is_some()
            || input.pinch.is_some();
        self.pointer.pointer_before = self.pointer.last_pointer;
        self.pointer.last_pointer = input.pointer;
        // Press and release in one frame: release first if still held, else it is a full click.
        let release_first = input.pressed && input.released && input.down;
        if release_first {
            self.release();
        }
        // A press lands on what is shown: a wheel glide stops where it is.
        if self.input.pressed || self.input.secondary || self.input.middle_pressed {
            self.inertia.iter_mut().for_each(Inertia::settle);
        }
        if self.input.pressed {
            self.moves_window = false;
            self.count_click(now);
            // A press that stops a fling is not a click.
            let caught = self.catch_fling();
            self.active = self.hot.filter(|_| !caught);
            self.press_started = self.active.filter(|_| !self.input.touch);
        }
        if self.input.cancel {
            self.released = self.active;
            (self.active, self.touched, self.middle_active) = (None, None, None);
        }
        if self.input.released && !release_first {
            self.release();
        }
        self.start_window_drag();
        // The middle button clicks as the primary one does: released on the widget pressed.
        let middle_release_first =
            self.input.middle_pressed && self.input.middle_released && self.input.middle_down;
        if middle_release_first {
            self.middle_clicked = self.middle_active.take().filter(|&a| self.hot == Some(a));
        }
        if self.input.middle_pressed {
            self.middle_active = self.hot;
        }
        if self.input.middle_released && !middle_release_first {
            self.middle_clicked = self.middle_active.take().filter(|&a| self.hot == Some(a));
        }
        self.settle |= self.apply_access_request();
        self.route_pinch(top);
        self.route_scroll(top, now);
        let scroll_motion = self.theme.motion_enabled(MotionEffect::Scroll);
        for inertia in &mut self.inertia {
            if self.input.released {
                inertia.release(now);
            }
            // Turning off scroll motion finishes a glide where it was going, and stops it.
            if !scroll_motion && let Some((id, delta)) = inertia.finish_glide() {
                match self.scroll.get_mut(&id) {
                    Some(state) => {
                        state.offset += delta;
                        state.moved_at = Some(now);
                    }
                    None => inertia.stop(id),
                }
            }
            // At an edge, the layout stops it.
            let glide = scroll_motion.then(|| inertia.glide(self.dt)).flatten();
            let steps = [inertia.step(self.dt), glide];
            for (id, delta) in steps.into_iter().flatten() {
                match self.scroll.get_mut(&id) {
                    Some(state) => {
                        state.offset += delta;
                        state.moved_at = Some(now);
                    }
                    None => inertia.stop(id),
                }
            }
            self.repaint |= inertia.active();
        }
    }

    pub(super) fn build<A: App>(&mut self, renderer: &Renderer, app: &mut A) {
        self.tree.clear();
        self.elements.clear();
        self.strings.clear();
        self.widgets.clear();
        self.overlay_anchors.clear();
        self.decorations.clear();
        self.tooltip_labels.clear();
        self.passive.clear();
        self.selectables.clear();
        self.editables.clear();
        std::mem::swap(&mut self.menu_items, &mut self.menu_items_before);
        self.menu_items.clear();
        self.measured.clear();
        self.culled.clear();
        self.row_scopes.clear();
        self.closers.clear();
        std::mem::swap(&mut self.tree_lines, &mut self.last_tree_lines);
        self.tree_lines.clear();
        self.grabbers.clear();
        self.title_bar_widgets.clear();
        self.maximize_button = None;
        self.pinchers.clear();
        self.scrollers.clear();
        self.followers.clear();
        self.snaps.clear();
        self.sticky.clear();
        self.opaque.clear();
        self.cmds.clear();
        self.paths.clear();
        self.runs.clear();
        self.links.clear();
        self.input_lines.clear();
        self.input_highlights.clear();
        self.disabled_items.clear();
        self.disabled_days.clear();
        self.focusables.clear();
        self.tab_skipped.clear();
        self.reveal_on_focus.clear();
        self.context_menu_targets.clear();
        self.modal_before = self.modal.is_some();
        self.modal = None;
        self.entry_focus = None;
        self.access.clear();
        self.keys.clear();
        self.theme_scopes.clear();
        // A build that panicked within a scoped theme left it in place.
        if let Some(app) = self.app_theme.take() {
            self.theme = app;
        }
        let (w, h) = renderer.logical_size();
        self.tree.open(Style::column().w(w).h(h).padding(self.insets));
        self.elements.push(Content::Box);
        app.ui(&mut Ui::new(self, renderer));
        Ui::new(self, renderer).toasts();
        Ui::new(self, renderer).touch_selection();
        Ui::new(self, renderer).text_menu();
        if self.input.pressed && !self.focus_claimed {
            self.focus = None;
        }
        self.scope_nodes();
    }

    /// Gives each node the innermost scoped theme it was built under.
    pub(super) fn scope_nodes(&mut self) {
        self.app_ink = Ink::of(&self.theme);
        self.node_scopes.clear();
        if self.theme_scopes.is_empty() {
            return;
        }
        self.node_scopes.resize(self.tree.nodes.len(), 0);
        for (k, scope) in self.theme_scopes.iter().enumerate() {
            let nodes = scope.nodes.start as usize..scope.nodes.end as usize;
            self.node_scopes[nodes].fill(k as u32 + 1);
        }
    }

    /// The scoped theme node `i` was built under, if any.
    pub(super) fn scope_of(&self, i: usize) -> Option<&ThemeScope> {
        let k = *self.node_scopes.get(i)?;
        k.checked_sub(1).map(|k| &self.theme_scopes[k as usize])
    }

    /// The theme node `i` was built under.
    pub(crate) fn theme_of(&self, i: usize) -> Theme {
        self.scope_of(i).map_or(self.theme, |s| s.theme)
    }

    /// What painting reads from the theme node `i` was built under.
    pub(crate) fn ink(&self, i: usize) -> &Ink {
        self.scope_of(i).map_or(&self.app_ink, |s| &s.ink)
    }

    /// What painting reads from the scoped theme node `i` was built under, if any.
    pub(crate) fn scoped_ink(&self, i: usize) -> Option<&Ink> {
        self.scope_of(i).map(|s| &s.ink)
    }

    /// Whether the branch `id` of a tree was not declared because a branch around it is closed:
    /// it then keeps whether it is open for when that one opens again.
    pub(super) fn inside_closed_branch(&self, mut id: Id, frame: u64) -> bool {
        while let Some(&outer) = self.inside.get(&id) {
            match self.toggles.get(&outer) {
                Some(&(open, seen)) if seen == frame => return !open,
                Some(_) => id = outer,
                None => break,
            }
        }
        false
    }
}
