//! 帧生命周期：触发、绘制、布局与渲染通道的调度。

use super::*;

impl Context {
    /// True in the next pass.
    pub(crate) fn trigger(&mut self, action: ActionKey) {
        if !self.triggering.contains(&action) {
            self.triggering.push(action);
        }
    }

    /// Uses this pass's declaration, else the previous one's.
    pub(crate) fn action_enabled(&self, action: ActionKey) -> bool {
        match self.actions_set.iter().rfind(|(a, _)| *a == action) {
            Some(&(_, on)) => on,
            None => !self.actions_off.contains(&action),
        }
    }

    /// Builds, lays out and draws a frame on the offscreen target `target`.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.button("Hello");
    /// #     }
    /// # }
    /// # fn main() -> Result<(), fui::Error> {
    /// # let mut target = fui::Offscreen::new(200.0, 100.0, 1.0)?;
    /// # let mut ctx = fui::Context::new(fui::Theme::light());
    /// # let mut app = Hello;
    /// # ctx.frame(&mut target, &mut app);
    /// let output = ctx.frame(&mut target, &mut app);
    /// assert!(output.drawn);
    /// assert!(!output.quit);
    /// # Ok(())
    /// # }
    /// ```
    pub fn frame<A: App>(&mut self, target: &mut Offscreen, app: &mut A) -> FrameOutput {
        self.draw(&mut target.renderer, app, false)
    }

    /// Gives the renderer the zoom asked for and takes its scale; whether the zoom changed.
    pub(super) fn sync_zoom(&mut self, renderer: &mut Renderer) -> bool {
        let changed = renderer.zoom() != self.zoom;
        renderer.set_zoom(self.zoom);
        self.scale = renderer.scale();
        changed
    }

    pub(crate) fn draw<A: App>(
        &mut self,
        renderer: &mut Renderer,
        app: &mut A,
        app_frame: bool,
    ) -> FrameOutput {
        let start = self.inspector.timing.then(Instant::now);
        self.sync_zoom(renderer);
        // What moves focus this frame says how, unless the frame says otherwise.
        self.inspector.focus_via = FocusVia::Other;
        let passes = self.inspector.timing.then(Instant::now);
        let (ime_area, input) = self.run_passes(renderer, app);
        self.sync_renderer(renderer);
        self.declare_hints(renderer);
        let damaged = self.declare_damage(renderer);
        self.shrink_images();
        let layout = passes.map(|passes| passes.elapsed().saturating_sub(input));
        if self.inspector.inspect && self.focus != self.inspector.focused_seen {
            self.inspector.focused_seen = self.focus;
            if let Some(id) = self.focus {
                if self.inspector.focus_log.len() >= FOCUS_LOG {
                    self.inspector.focus_log.remove(0);
                }
                self.inspector.focus_log.push(FocusChange {
                    id,
                    via: self.inspector.focus_via,
                });
            }
        }
        let painted = self.inspector.timing.then(Instant::now);
        let drawn = renderer.draw_frame(app_frame, |frame| {
            paint(self, frame, app);
            if self.inspector.inspect {
                crate::paint::inspect(self, frame);
            }
        });
        if drawn {
            self.keep_paints(renderer.logical_size());
        }
        if let (Some(start), Some(layout), Some(painted)) = (start, layout, painted) {
            if self.inspector.timings.len() >= TIMINGS {
                self.inspector.timings.remove(0);
            }
            self.inspector.timings.push(FrameTiming {
                input,
                layout,
                paint: painted.elapsed(),
                total: start.elapsed(),
            });
        }
        self.inspector.inspected = self.inspector.inspect;
        self.finish_output(drawn, ime_area, damaged)
    }

    /// Passes the theme's background, which text is also tuned for, and the text antialiasing to
    /// `renderer`.
    pub(super) fn sync_renderer(&self, renderer: &mut Renderer) {
        renderer.set_background(self.theme.background);
        if let Some(antialias) = self.text_antialias {
            renderer.set_text_antialias(antialias);
        }
    }

    /// Keeps what a drawn frame of logical `size` painted, to compare the next frame with.
    pub(super) fn keep_paints(&mut self, size: (f32, f32)) {
        std::mem::swap(&mut self.paint.paints, &mut self.paint.painted);
        std::mem::swap(&mut self.paint.scrolled, &mut self.paint.scrolled_before);
        self.paint.painted_with = Some((self.theme, size, self.scale));
    }

    /// Rebuilds the interface until it is stable, and returns the input method area with how
    /// long routing the input took.
    pub(super) fn run_passes<A: App>(
        &mut self,
        renderer: &mut Renderer,
        app: &mut A,
    ) -> (Option<Rect>, Duration) {
        // Input that has to follow a key's effect waits for a later pass, as do requests from
        // assistive technology after the first.
        self.input.hold_later();
        // The input that ends a press is gone after the first pass; the menu it held is not.
        let ends_press = self.input.released || self.input.cancel;
        let beginning = self.inspector.timing.then(Instant::now);
        self.begin();
        self.drag_begin(renderer.logical_size());
        let input = beginning.map_or(Duration::ZERO, |beginning| beginning.elapsed());
        let mut ime_area = self.pass(renderer, app);
        // Rebuild until stable. A clicked action is true only in the next pass, so three is common.
        let mut passes = 1;
        while (self.input.has_held() || self.unsettled() || !self.access_requests.is_empty())
            && passes < MAX_PASSES
        {
            self.input.end_frame();
            self.resume();
            let waiting_for_focus = self.input.has_held_focus()
                && self
                    .focus_requests
                    .last()
                    .is_some_and(|request| self.sought_focus == Some(request.id));
            if !waiting_for_focus && self.input.release_held() {
                self.input.hold_later();
                self.settle = true;
            }
            self.settle |= self.apply_access_request();
            self.sync_zoom(renderer);
            ime_area = self.pass(renderer, app);
            passes += 1;
        }
        self.repaint |= self.sync_zoom(renderer);
        if ends_press {
            self.menu_held = None;
        }
        // A row, end or offset request for an area that was not declared expires with the frame.
        self.rows.row_requests.clear();
        // One that did not arrive was moved by something else, one that did is settled.
        self.rows
            .row_goals
            .retain(|goal| self.inertia[0].left_of(goal.list()).is_some());
        self.end_requests.clear();
        self.offset_requests.clear();
        self.focus_offsets.clear();
        self.text_requests.clear();
        // Not stable at the limit, input or requests still waiting or a theme still fading:
        // continue next frame.
        self.repaint |= self.input.has_held()
            || self.unsettled()
            || !self.access_requests.is_empty()
            || self.theme_fade.is_some();
        (ime_area, input)
    }

    /// Collects the output of a drawn frame and clears the per-frame input.
    pub(super) fn finish_output(
        &mut self,
        drawn: bool,
        ime_area: Option<Rect>,
        damaged: f32,
    ) -> FrameOutput {
        let ime = self.ime.is_some();
        let output = FrameOutput {
            drawn,
            repaint: self.repaint,
            ime,
            ime_area,
            damaged,
            wake: self.wake,
            // Over whatever it passes, a drag shows the closed hand.
            cursor: match self.drag.as_ref().is_some_and(|d| !d.dropped) {
                true => CursorIcon::Grabbing,
                false => self.cursor,
            },
            clipboard: self.clipboard.take(),
            clipboard_image: self.clipboard_image.take(),
            title: self.title.take_change().flatten(),
            fullscreen: self.fullscreen.take(),
            always_on_top: self.always_on_top.take(),
            decorations: self.window_decorations.take(),
            click_through: self.click_through.take(),
            window_position: self.move_window.take(),
            window_size: self.resize_window.take(),
            minimize_window: std::mem::take(&mut self.minimize_window),
            window_maximized: self.maximize_window.take(),
            focus_window: std::mem::take(&mut self.focus_window),
            attention: self.attention.take(),
            badge: self.badge.take_change(),
            drag_window: std::mem::take(&mut self.drag_window),
            drag_out: self.drag_out.take(),
            window_menu: self.window_menu.take(),
            title_bar_double_click: std::mem::take(&mut self.title_bar_double_click),
            quit: std::mem::take(&mut self.quit),
            file_dialog: self.file_dialog.take(),
            open_windows: std::mem::take(&mut self.open_windows),
            close_window: std::mem::take(&mut self.close_window),
            request_close: std::mem::take(&mut self.request_close),
            hide_window: std::mem::take(&mut self.hide_window),
        };
        self.drag_end_frame();
        self.input.finish_frame();
        output
    }

    /// Returns the input method candidate area.
    pub(super) fn pass<A: App>(&mut self, renderer: &Renderer, app: &mut A) -> Option<Rect> {
        self.frames += 1;
        self.labels.begin(renderer.font_system().revision(), self.frames);
        self.handled = std::mem::take(&mut self.handling);
        std::mem::swap(&mut self.triggered, &mut self.triggering);
        self.triggering.clear();
        // Delivered actions may change widgets declared before them.
        self.settle |= !self.triggered.is_empty();
        self.actions_off.clear();
        let off = self.actions_set.iter().filter(|(_, on)| !on);
        self.actions_off.extend(off.map(|&(action, _)| action));
        self.actions_set.clear();
        let size = renderer.logical_size();
        self.relayout |= self.pointer.built_size != Some(size);
        self.pointer.built_size = Some(size);
        std::mem::swap(&mut self.focus_held, &mut self.focus_holders);
        self.focus_holders.clear();
        std::mem::swap(&mut self.parts, &mut self.parts_before);
        self.parts.clear();
        let focus = self.focus;
        self.build(renderer, app);
        self.tree.layout_widths();
        self.wrap_texts(renderer);
        self.tree.layout_heights(self.scale);
        let ime_area = self.after_layout();
        self.select_text(renderer);
        self.touch_end_pass();
        // Another pass tells a widget that it lost the keyboard, and what follows from that.
        let holders = &self.focus_holders;
        self.settle |=
            self.focus != focus || self.focus_held.iter().any(|id| !holders.contains(id));
        ime_area
    }

    pub(super) fn unsettled(&self) -> bool {
        self.settle || self.relayout || self.hover_changed() || !self.triggering.is_empty()
    }

    /// Forgets what the pass before reported: every pass finds these anew.
    pub(super) fn reset_pass(&mut self) {
        self.wake = None;
        self.cursor = CursorIcon::Default;
        (self.clicked, self.released) = (None, None);
        self.dismissed.clear();
        self.press_started = None;
        self.access_value = None;
        self.middle_clicked = None;
        self.focus_claimed = false;
        self.ime = None;
        self.keyboard_activation = None;
    }

    /// Later passes: input is consumed, hover is recomputed, transitions do not advance.
    pub(super) fn resume(&mut self) {
        let (hot, decoration, tooltip, hot_scroll, hot_edge) = self.under_pointer();
        if (hot, decoration, tooltip) != (self.hot, self.hot_decoration, self.hot_tooltip) {
            self.hot_since = self.last_time;
            self.tooltip_pressed = false;
        }
        (self.hot, self.hot_decoration, self.hot_tooltip) = (hot, decoration, tooltip);
        (self.hot_scroll, self.hot_edge) = (hot_scroll, hot_edge);
        self.dt = 0.0;
        self.reset_pass();
        self.secondary = None;
        // Scrolling by a drag at an edge goes on, as a fling does.
        self.repaint = self.inertia.iter().any(Inertia::active)
            || self.drag.as_ref().is_some_and(|d| d.scrolls);
        (self.settle, self.relayout) = (false, false);
    }
}
