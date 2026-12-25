//! 閿洏浜嬩欢涓庝簨浠跺惊鐜疆璇€?
use super::*;

impl View {
    pub(crate) fn key(&mut self, event: &winit::event::KeyEvent) {
        let modifiers = self.modifiers;
        let input = &mut self.ctx.input;
        match event.logical_key {
            WinitKey::Named(NamedKey::BrowserBack) => input.back = true,
            WinitKey::Named(NamedKey::BrowserForward) => input.forward = true,
            _ => {}
        }
        let code = match &event.logical_key {
            WinitKey::Named(named) => named_key(*named).map(KeyCode::Named),
            WinitKey::Character(_) => platform::shortcut_key(event).map(|c| {
                let command = modifiers.control_key() || modifiers.super_key();
                KeyCode::Char(platform::shortcut_char(c, event.physical_key, command))
            }),
            _ => None,
        };
        if let Some(key) = code {
            let shortcut = Shortcut {
                mods: platform::mods(modifiers),
                key,
            };
            input.push_shortcut(shortcut);
            if shortcut.pastes() {
                if let Some(text) = platform::clipboard_text() {
                    input.text.push_str(&text);
                }
                return;
            }
            if shortcut.editing().is_some() {
                return;
            }
        }
        if code.is_none_or(|code| matches!(code, KeyCode::Char(_)))
            && !(modifiers.control_key() || modifiers.super_key())
            && let Some(text) = &event.text
            && !text.chars().any(char::is_control)
        {
            // IME composed text arrives through `Ime::Commit`.
            input.text.push_str(text);
        }
    }

    /// Runs due timed work and returns the next wake time.
    pub(crate) fn poll(&mut self, now: Instant) -> Option<Instant> {
        let mut wake: Option<Instant> = None;
        let mut at = |time: Instant| wake = Some(wake.map_or(time, |w: Instant| w.min(time)));
        // Release idle presentation buffers without waiting for a frame.
        if let Some(surface) = &mut self.surface
            && let Some(time) = surface.renderer.purgeable_at()
        {
            if now >= time {
                surface.renderer.make_idle_purgeable();
            } else {
                at(time);
            }
        }
        // A hidden window draws nothing, so it needs no timer for it.
        if !self.visible {
            return wake;
        }
        // The Android IME delivers text from the UI thread.
        #[cfg(target_os = "android")]
        if platform::android::text_pending() {
            self.redraw();
        }
        // `FuiActivity` pushes the insets, such as when the keyboard shows or hides.
        #[cfg(target_os = "android")]
        if platform::android::take_insets_changed() && self.sync_insets() {
            self.redraw();
        }
        // A resting finger, a long press and the end of a tap.
        let (changed, check) = self.touch.poll(now, &mut self.ctx);
        if changed {
            self.redraw();
        }
        if let Some(time) = check {
            at(time);
        }
        // Without `FuiActivity`, Android does not report keyboard show or hide: poll the insets
        // while an input is focused and briefly after.
        #[cfg(target_os = "android")]
        if !platform::android::fui_activity() {
            let (changed, polled) = self.insets_polled;
            if self.ime == Some(true) || now < changed + INSETS_SETTLE {
                let next = polled + INSETS_POLL;
                if now >= next {
                    self.insets_polled.1 = now;
                    if self.sync_insets() {
                        self.redraw();
                    }
                    at(now + INSETS_POLL);
                } else {
                    at(next);
                }
            }
        }
        let mut timer_due = self.wake.take_if(|time| now >= *time).is_some();
        if let Some(time) = self.wake {
            at(time);
        }
        // A browser draws a requested redraw with its next frame, in step with the display; a
        // timer there would only add its wait to the frame's.
        #[cfg(target_arch = "wasm32")]
        if self.animating {
            self.redraw();
            return wake;
        }
        // Without a display link, animate on a timer at the refresh rate. Not while minimized:
        // frames are skipped then, so the timer would only ask for frames that draw nothing.
        if self.animating && !self.minimized && !self.has_frame_clock() {
            let rate = (self.window())
                .and_then(|w| w.current_monitor())
                .and_then(|m| m.refresh_rate_millihertz());
            let next = self.last_frame + frame_interval(rate);
            if now >= next {
                timer_due = true;
            } else {
                at(next);
            }
        }
        if timer_due {
            #[cfg(windows)]
            if let Some(surface) = &self.surface {
                surface.native.clock.request_frame(&surface.window);
            }
            #[cfg(not(windows))]
            self.redraw();
        }
        wake
    }
}
