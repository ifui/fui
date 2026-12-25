//! 绯荤粺鐘舵€佸悓姝ワ細浣嶇疆銆佺缉鏀句笅闄愩€佹渶澶у寲銆佽楗般€佽竟缂樼缉鏀句笌杈撳叆娉曘€?
use super::*;

impl View {
    /// Tells the interface where the window is; returns whether that changed for an interface
    /// that reads it.
    pub(crate) fn sync_position(&mut self) -> bool {
        let position = self.window().and_then(|window| screens::position_of(window));
        let changed = position != self.ctx.window_position;
        self.ctx.set_window_position(position);
        changed && self.ctx.position_read.get()
    }

    /// The width of a character and the distance between lines of the theme's body text, in
    /// logical pixels: what a wheel scrolls by the character and the line.
    pub(crate) fn text_unit(&self) -> (f32, f32) {
        // Already at the text scale.
        let size = self.ctx.theme.font_size;
        let surface = self.surface.as_ref();
        let metrics = surface.map(|s| s.renderer.font_system().metrics(Font::ui(size)));
        let (char, glyphs) = metrics.map_or((size / 2.0, size), |m| {
            (m.cell, (m.ascent + m.descent).ceil())
        });
        (char, wrap::line_advance(glyphs, size))
    }

    /// Tells the interface whether the window is maximized, which comes with a resize.
    pub(crate) fn sync_maximized(&mut self) {
        let maximized =
            !MOBILE && self.window().is_some_and(|window| platform::is_maximized(window));
        self.ctx.set_window_maximized(maximized);
    }

    /// Sends a decoration change to the window. A window that is full screen takes it when it
    /// leaves, as winit restores the style mask as it exits and would drop the change.
    pub(crate) fn apply_decorations(&mut self, window: &WinitWindow) {
        if self.decorations == self.applied_decorations || platform::is_fullscreen(window) {
            return;
        }
        self.applied_decorations = self.decorations;
        #[cfg(windows)]
        if self.options.resizable {
            platform::set_sizing_frame(window, !self.decorations);
        }
        window.set_decorations(self.decorations);
        if let Some(surface) = &mut self.surface {
            surface.renderer.resize();
        }
        if self.options.integrated_title_bar {
            self.sync_insets();
        }
        window.request_redraw();
    }

    /// Whether a press on an edge resizes the window: one without decorations that the user may
    /// resize, not while it fills the screen or a mouse button is held.
    pub(crate) fn resizes_by_edges(&self) -> bool {
        RESIZES_BY_EDGES
            && !self.decorated(self.transparent)
            && self.options.resizable
            && !self.ctx.input.down
            && !self.ctx.input.middle_down
            && (self.window()).is_some_and(|w| w.fullscreen().is_none() && !w.is_maximized())
    }

    /// Follows the pointer at `at` onto and off the edges that resize the window, which show
    /// their own cursor. Returns whether it is on one: the interface then has no pointer.
    pub(crate) fn track_edge(&mut self, at: Option<(f32, f32)>) -> bool {
        let at = at.filter(|_| self.resizes_by_edges());
        let Some(window) = self.window().filter(|_| at.is_some() || self.edge.is_some()).cloned()
        else {
            return false;
        };
        let scale = self.input_scale();
        // The system's frame has the edges of a window that keeps one, but the top.
        let framed = self.has_sizing_frame(self.transparent);
        let edge = at.and_then(|at| {
            let size = window.inner_size().to_logical::<f32>(scale);
            // A button in a title bar keeps all of itself, as the close button its corner.
            edge_at(at, (size.width, size.height))
                .filter(|_| !framed || at.1 < EDGE)
                .filter(|_| !self.ctx.title_bar_widget_at(at.0, at.1))
        });
        if edge != self.edge {
            self.edge = edge;
            match edge {
                Some(edge) => window.set_cursor(winit::window::CursorIcon::from(edge)),
                None => window.set_cursor(winit_cursor(self.cursor)),
            }
        }
        if edge.is_some() && self.ctx.input.pointer.take().is_some() && self.ctx.hover_changed() {
            self.redraw();
        }
        edge.is_some()
    }

    /// Enables the IME for a focused target and places the candidate window.
    pub(crate) fn sync_ime(&mut self, output: &FrameOutput, tapped: bool, trace: bool) {
        let Some(window) = self.window().map(Arc::clone) else {
            return;
        };
        let changed = self.ime != Some(output.ime);
        // Focus moved between targets: reset the IME so preedit does not carry over.
        let target = self.ctx.ime.map(|target| target.id);
        let switched = output.ime && !changed && target != self.ime_target;
        self.ime_target = target;
        if switched && !self.ctx.input.preedit.is_empty() {
            self.ctx.input.preedit.clear();
            window.request_redraw();
        }
        // Android: tapping the focused input reopens a keyboard closed by the back key.
        #[cfg(target_os = "android")]
        if tapped && output.ime && !changed {
            platform::android::show_keyboard();
        }
        #[cfg(not(target_os = "android"))]
        let _ = tapped;
        if changed {
            if trace {
                eprintln!("fui: ime allowed={}", output.ime);
            }
            self.ime = Some(output.ime);
            #[cfg(target_os = "android")]
            {
                self.insets_polled.0 = Instant::now();
            }
            self.ime_area = None;
        }
        if !output.ime {
            self.ctx.input.preedit.clear();
        }
        let zoom = self.ctx.zoom();
        let ime_area = output
            .ime_area
            .map(|a| Rect::new(a.x * zoom, a.y * zoom, a.w * zoom, a.h * zoom));
        let handled = platform::sync_text_field(&window, output.ime, ime_area, switched);
        // The platform stopped handling the IME (for example, FUI's XIM connection failed):
        // winit may still have it disabled, so sync it again.
        let resumed = std::mem::replace(&mut self.ime_handled, handled) && !handled;
        if handled {
            return;
        }
        if changed || switched || resumed {
            if trace && switched {
                eprintln!("fui: ime reset");
            }
            if switched {
                window.set_ime_allowed(false);
                self.ime_area = None;
            }
            if resumed {
                self.ime_area = None;
            }
            window.set_ime_allowed(output.ime);
        }
        if let Some(area) = ime_area {
            let sent = Some((area, self.input_scale()));
            if self.ime_area != sent {
                window.set_ime_cursor_area(
                    LogicalPosition::new(area.x, area.y),
                    LogicalSize::new(area.w, area.h),
                );
                platform::place_ime_composition(&window, area);
                self.ime_area = sent;
            }
            // Place the composition window on every frame that the IME is active: a keyboard
            // layout switch does not change `ime_area`, so the cache above would skip it.
            platform::place_ime_composition(&window, area);
        }
    }

    /// Applies the mobile safe area and integrated title-bar insets, returning whether they
    /// changed.
    pub(crate) fn sync_insets(&mut self) -> bool {
        let Some(window) = self.window().cloned() else {
            return false;
        };
        let mut changed = false;
        let zoom = self.ctx.zoom();
        if self.options.integrated_title_bar {
            let bar = if self.integrated() {
                platform::title_bar_insets(&window)
            } else {
                Default::default()
            };
            let bar = if zoom != 1.0 {
                crate::window::TitleBarInsets::new(
                    bar.left / zoom,
                    bar.right / zoom,
                    bar.height / zoom,
                )
            } else {
                bar
            };
            if self.ctx.title_bar_insets != bar {
                self.ctx.set_title_bar_insets(bar);
                changed = true;
            }
        }
        if !MOBILE {
            return changed;
        }
        let scale = self.input_scale();
        let px = |v: i64| (v.max(0) as f64 / scale) as f32;
        #[cfg(target_os = "android")]
        let sides = platform::android::insets().map(|s| s.map(i64::from));
        #[cfg(not(target_os = "android"))]
        let sides = (window.inner_position().ok()).zip(window.outer_position().ok()).map(
            |(inner, outer)| {
                let (size, full) = (window.inner_size(), window.outer_size());
                let (left, top) = (i64::from(inner.x - outer.x), i64::from(inner.y - outer.y));
                let right = i64::from(full.width) - i64::from(size.width) - left;
                let bottom = i64::from(full.height) - i64::from(size.height) - top;
                [left, top, right, bottom]
            },
        );
        let Some([left, top, right, bottom]) = sides else {
            return changed;
        };
        let insets = crate::style::Edges {
            left: px(left),
            right: px(right),
            top: px(top),
            bottom: px(bottom),
        };
        if self.ctx.insets != insets {
            self.ctx.set_insets(insets);
            changed = true;
        }
        changed
    }
}
