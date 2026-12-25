//! 杈撳叆浜嬩欢锛氬彲璁块棶鎬с€佽Е鎽告澘銆佹嫋鏀句笌绐楀彛浜嬩欢鍒嗗彂銆?
use super::*;

impl View {
    pub(crate) fn access_event(&mut self, event: accesskit_winit::WindowEvent, trace: bool) {
        match event {
            accesskit_winit::WindowEvent::InitialTreeRequested => {
                if trace {
                    eprintln!("fui: access tree requested");
                }
                self.redraw();
            }
            accesskit_winit::WindowEvent::ActionRequested(request) => {
                let (action, node) = (request.action, request.target_node);
                let supported = self.ctx.accessibility_action(request);
                if trace {
                    eprintln!("fui: access {action:?} on {node:?}, supported={supported}");
                }
                if supported {
                    self.touched = true;
                    self.redraw();
                }
            }
            accesskit_winit::WindowEvent::AccessibilityDeactivated => {
                if trace {
                    eprintln!("fui: access deactivated");
                }
            }
        }
    }

    /// A scroll of `x` and `y`, which Shift turns horizontal.
    pub(crate) fn turned(&self, x: f32, y: f32) -> (f32, f32) {
        if self.modifiers.shift_key() && x == 0.0 {
            (y, 0.0)
        } else {
            (x, y)
        }
    }

    /// Adds what a touchpad did since the last frame to the input, where the system follows its
    /// gestures itself: a pan scrolls, and a pinch zooms about the pointer.
    pub(crate) fn read_touchpad(&mut self) {
        let motion = (self.surface.as_ref()).and_then(|s| s.native.touchpad_motion());
        let Some(motion) = motion else {
            return;
        };
        let scale = self.input_scale() as f32;
        let (x, y) = self.turned(-motion.pan.0 / scale, -motion.pan.1 / scale);
        let input = &mut self.ctx.input;
        input.scroll_began |= motion.began;
        input.scroll_ended |= motion.ended;
        if (x, y) != (0.0, 0.0) {
            input.scroll_x += x;
            input.scroll += y;
            input.scroll_at.get_or_insert(Instant::now());
        }
        if motion.zoom != 1.0
            && let Some(at) = input.pointer
        {
            input.pinch_by(motion.zoom, at);
        }
    }

    /// Adds what other programs dragged over the window or dropped on it since the last frame to
    /// the input, where the window takes drops itself (Windows and macOS). Where the pointer is
    /// while they are over, and where they dropped, is the pointer's place.
    #[cfg(any(windows, target_os = "macos"))]
    pub(crate) fn read_drops(&mut self) {
        let drops = (self.surface.as_ref()).and_then(|s| s.native.take_drops());
        let Some(drops) = drops else {
            return;
        };
        let input = &mut self.ctx.input;
        let (hover, was_over) = (drops.hover, input.file_hover || input.text_hover);
        input.file_hover = hover.is_some_and(|h| h.kinds.files);
        input.text_hover = hover.is_some_and(|h| h.kinds.text);
        match hover.map(|h| h.at).or(drops.at) {
            Some(at) => input.pointer = Some(at),
            // What was over the window has left, and the pointer with it.
            None if was_over => input.pointer = None,
            None => {}
        }
        if !drops.files.is_empty() || drops.text.is_some() {
            input.dropped.extend(drops.files);
            input.dropped_text = drops.text;
            self.touched = true;
        }
    }

    pub(crate) fn input(&mut self, event: WindowEvent, trace: bool) {
        let scale = self.input_scale();
        match event {
            WindowEvent::Resized(_) => self.resized(),
            WindowEvent::ScaleFactorChanged { .. } => {
                // The screens changed, or the window went to another.
                self.ctx.monitors.take();
                self.rescaled = true;
                self.resized();
            }
            WindowEvent::Moved(_) => {
                // An app that keeps the position sees the new one, and one that reads the screens
                // the window's new screen; others draw nothing.
                let screen = self.window().and_then(|w| w.current_monitor());
                let screen = screen.map(|monitor| screens::bounds(&monitor));
                let crossed = std::mem::replace(&mut self.screen, screen) != screen;
                let read = crossed && self.ctx.monitors.get().is_some();
                if self.sync_position() || read {
                    self.redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let p = position.to_logical::<f32>(scale);
                if self.track_edge(Some((p.x, p.y))) {
                    return;
                }
                self.ctx.input.pointer = Some((p.x, p.y));
                self.ctx.pointer_outside = false;
                // A mouse moved after a touch hovers again.
                let was_touch = std::mem::take(&mut self.ctx.input.touch);
                if was_touch || self.ctx.pointer_moved() {
                    self.redraw();
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.track_edge(None);
                self.ctx.pointer_left();
                if self.ctx.hover_changed() || self.ctx.is_dragging() {
                    self.redraw();
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                // The system resizes the window and keeps the release.
                if let Some(edge) = self.edge {
                    if state == ElementState::Pressed
                        && let Some(window) = self.window()
                    {
                        let _ = window.drag_resize_window(edge);
                    }
                    return;
                }
                let input = &mut self.ctx.input;
                input.touch = false;
                match state {
                    ElementState::Pressed => (input.pressed, input.down) = (true, true),
                    ElementState::Released => (input.released, input.down) = (true, false),
                }
                self.touched = true;
                self.redraw();
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => {
                (self.ctx.input.secondary, self.ctx.input.touch) = (true, false);
                if trace {
                    eprintln!("fui: secondary press at {:?}", self.ctx.input.pointer);
                }
                self.touched = true;
                self.redraw();
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Middle,
                ..
            } => {
                if state == ElementState::Pressed {
                    self.track_edge(None);
                }
                let input = &mut self.ctx.input;
                input.touch = false;
                match state {
                    ElementState::Pressed => {
                        (input.middle_pressed, input.middle_down) = (true, true);
                    }
                    ElementState::Released => {
                        (input.middle_released, input.middle_down) = (true, false);
                    }
                }
                self.touched = true;
                self.redraw();
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: button @ (MouseButton::Back | MouseButton::Forward),
                ..
            } => {
                let input = &mut self.ctx.input;
                match button {
                    MouseButton::Back => input.back = true,
                    _ => input.forward = true,
                }
                input.touch = false;
                self.touched = true;
                self.redraw();
            }
            WindowEvent::Touch(touch) => {
                let p = touch.location.to_logical::<f32>(scale);
                let (id, at) = (touch.id, (p.x, p.y));
                self.ctx.input.touch = true;
                match touch.phase {
                    TouchPhase::Started => self.touch.start(id, at, Instant::now(), &mut self.ctx),
                    TouchPhase::Moved => self.touch.moved(id, at, &mut self.ctx.input),
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        let cancelled = touch.phase == TouchPhase::Cancelled;
                        let now = Instant::now();
                        self.lifted |= self.touch.end(id, at, cancelled, now, &mut self.ctx);
                    }
                }
                self.touched = true;
                self.redraw();
            }
            WindowEvent::PinchGesture { delta, .. } => {
                // Reported for macOS trackpads; elsewhere pinches come as touches, from
                // `read_touchpad`, or as Control with the wheel.
                if let Some(at) = self.ctx.input.pointer {
                    self.ctx.input.pinch_by(1.0 + delta as f32, at);
                    self.redraw();
                }
            }
            WindowEvent::MouseWheel { delta, phase, .. } => {
                let (x, y) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => {
                        // A page keeps an eighth of the last in view, as browsers do.
                        let size = self.window().map(|w| w.inner_size().to_logical::<f32>(scale));
                        let size = size.map_or((0.0, 0.0), |s| (s.width, s.height));
                        let page = (size.0 * 0.875, size.1 * 0.875);
                        let (char, line) = self.text_unit();
                        let (across, down) = platform::wheel_step(char, line, page);
                        (-x * across, -y * down)
                    }
                    MouseScrollDelta::PixelDelta(p) => {
                        let p = p.to_logical::<f32>(scale);
                        (-p.x, -p.y)
                    }
                };
                let (x, y) = self.turned(x, y);
                // A finger touching a trackpad starts a gesture, where the platform tells; the
                // momentum that starts as it lifts goes on with it.
                let now = Instant::now();
                let handoff = phase == TouchPhase::Started
                    && (self.wheel_ended)
                        .is_some_and(|at| now.saturating_duration_since(at) < MOMENTUM_HANDOFF);
                self.ctx.input.scroll_began |= phase == TouchPhase::Started && !handoff;
                self.ctx.input.scroll_ended |=
                    matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled);
                if phase == TouchPhase::Ended {
                    self.wheel_ended = Some(now);
                }
                self.ctx.input.scroll_at.get_or_insert(now);
                self.ctx.input.scroll_x += x;
                self.ctx.input.scroll += y;
                self.ctx.input.scroll_notches |= matches!(
                    delta,
                    MouseScrollDelta::LineDelta(x, y) if platform::wheel_notches(x, y)
                );
                self.ctx.input.wheel_control |= platform::wheel_control();
                self.redraw();
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
                let command = match platform::apple_keys() {
                    true => self.modifiers.super_key(),
                    false => self.modifiers.control_key(),
                };
                let held = (self.modifiers.shift_key(), command);
                // What is shown may follow them, such as a hint while Shift is held.
                let input = &mut self.ctx.input;
                if (input.shift, input.command) != held {
                    (input.shift, input.command) = held;
                    self.redraw();
                }
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                let event = platform::key_event(event);
                // The input method FUI owns (X11) sees the key first and may consume it.
                if !is_synthetic
                    && let Some(window) = self.window().cloned()
                    && platform::ime_key(&window, event.state == ElementState::Pressed)
                {
                    self.touched = true;
                    self.redraw();
                    return;
                }
                // Alt + Space shows the window menu, which winit keeps from the system (Windows).
                let space = winit::keyboard::PhysicalKey::Code(winit::keyboard::KeyCode::Space);
                let window_menu = cfg!(windows)
                    && self.modifiers == ModifiersState::ALT
                    && event.physical_key == space;
                if window_menu && event.state == ElementState::Pressed {
                    if let Some(window) = self.window() {
                        platform::show_window_menu(window, (0.0, 0.0));
                    }
                    return;
                }
                // On gaining focus winit reports keys still held as presses (Windows, X11), before
                // their modifiers: the Enter that closed a file dialog would act again, and the W
                // of the Ctrl + W that closed another window would be typed.
                if event.state == ElementState::Pressed && !is_synthetic {
                    self.key(&event);
                    self.touched = true;
                    self.redraw();
                }
            }
            WindowEvent::Ime(ime) => {
                match ime {
                    Ime::Preedit(text, cursor) => {
                        (self.ctx.input.preedit, self.ctx.input.preedit_cursor) = (text, cursor);
                    }
                    Ime::Commit(text) => {
                        self.ctx.input.preedit.clear();
                        self.ctx.input.text.push_str(&text);
                        self.touched = true;
                    }
                    Ime::Disabled => self.ctx.input.preedit.clear(),
                    // The IME starts, for a composition or on focus: place the candidates again,
                    // as another window may have moved them.
                    Ime::Enabled => self.ime_area = None,
                }
                self.redraw();
            }
            WindowEvent::Focused(focused) => {
                // winit 0.30 on macOS may send `Focused(true)` before the queued creation-time
                // `Focused(false)` and no `true` after it: ask the window instead.
                #[cfg(target_os = "macos")]
                let focused = self.window().map_or(focused, |window| window.has_focus());
                self.attention.focus(focused);
                // Screens may have changed unannounced, as on Wayland, while it was in the back.
                self.ctx.monitors.take();
                if focused != self.ctx.window_focused {
                    // Losing it drops a press or drag the window may never see the end of.
                    self.ctx.set_window_focused(focused);
                    self.redraw();
                }
                if let Some(window) = self.window().cloned() {
                    platform::ime_focus(&window, focused);
                }
                // Activated while a file dialog is open (taskbar, Alt+Tab): raise the dialog.
                #[cfg(windows)]
                if focused && let Some(window) = self.window() {
                    platform::raise_file_dialog(window);
                }
                if let Some(surface) = &mut self.surface {
                    surface.renderer.set_foreground(focused);
                }
                // The text size is changed in the Settings app, so it is read again on return.
                #[cfg(any(target_os = "ios", target_os = "android"))]
                if focused && let Some(window) = self.window() {
                    let scale = platform::text_scale(window);
                    self.ctx.set_system_text_scale(scale);
                    self.redraw();
                }
                // On Windows all windows of a thread share one input context: place the
                // candidates again, as another window may have moved them.
                if focused && self.ime_area.take().is_some() {
                    self.redraw();
                }
            }
            WindowEvent::Occluded(occluded) => {
                if let Some(surface) = &mut self.surface {
                    surface.renderer.set_occluded(occluded || !self.visible);
                }
                if !occluded {
                    self.redraw();
                }
            }
            WindowEvent::HoveredFile(_) => {
                self.ctx.input.file_hover = true;
                self.redraw();
            }
            WindowEvent::HoveredFileCancelled => {
                self.ctx.input.file_hover = false;
                self.redraw();
            }
            WindowEvent::DroppedFile(path) => {
                self.ctx.input.file_hover = false;
                self.ctx.input.dropped.push(path);
                self.touched = true;
                self.redraw();
            }
            WindowEvent::ThemeChanged(theme) => {
                self.ctx.set_system_dark(theme == WinitTheme::Dark);
                self.redraw();
            }
            _ => {}
        }
    }
}
