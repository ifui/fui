//! 单个窗口的平台原生能力：触摸板手势、文件拖放、帧时钟，以及系统文本输入与输入法同步。

use super::*;

/// What a touchpad did between two frames, where the system follows its gestures itself.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct TouchpadMotion {
    /// How far a pan moved what is under the fingers, in physical pixels right and down.
    pub(crate) pan: (f32, f32),
    /// The factor a pinch zoomed by, 1 for none.
    pub(crate) zoom: f32,
    /// A pan began.
    pub(crate) began: bool,
    /// The gesture and its momentum ended.
    pub(crate) ended: bool,
}

impl Default for TouchpadMotion {
    fn default() -> TouchpadMotion {
        TouchpadMotion {
            pan: (0.0, 0.0),
            zoom: 1.0,
            began: false,
            ended: false,
        }
    }
}

/// Platform features of one window.
pub(crate) struct Native {
    /// Pans and pinches of a precision touchpad. `None` where the system does not offer them.
    #[cfg(windows)]
    touchpad: Option<windows::Touchpad>,
    /// What other programs drag over the window and drop on it, with where. `None` where winit
    /// reports files alone, or the window could not take a drop target.
    #[cfg(windows)]
    drops: Option<windows::DropTarget>,
    #[cfg(target_os = "macos")]
    drops: Option<apple::DropTarget>,
    /// Requests a redraw on each display refresh while running. `None` if creation failed.
    #[cfg(any(target_vendor = "apple", target_os = "android"))]
    clock: Option<FrameClock>,
    /// Also wakes the event loop for application timers if DWM is unavailable.
    #[cfg(windows)]
    pub(crate) clock: FrameClock,
}

#[cfg(windows)]
use super::windows::FrameClock;
#[cfg(target_os = "android")]
use android::FrameClock;
#[cfg(target_vendor = "apple")]
use apple::DisplayLink as FrameClock;

impl Native {
    /// The frame clock requests a redraw on each refresh (Apple platforms, Android and Windows).
    #[cfg_attr(
        not(any(target_vendor = "apple", target_os = "android", windows)),
        allow(unused_variables)
    )]
    pub(crate) fn attach(window: &Arc<Window>) -> Native {
        #[cfg(target_os = "macos")]
        {
            apple::capture_inserted_text(window);
            apple::keep_window_drags(window);
        }
        #[cfg(windows)]
        windows::follow_suggested_place(window);
        Native {
            #[cfg(windows)]
            touchpad: windows::Touchpad::attach(window),
            #[cfg(windows)]
            drops: windows::DropTarget::attach(window),
            #[cfg(target_os = "macos")]
            drops: apple::DropTarget::attach(window),
            #[cfg(target_vendor = "apple")]
            clock: {
                let tick = Arc::clone(window);
                FrameClock::new(window, move || tick.request_redraw())
            },
            #[cfg(any(target_os = "android", windows))]
            clock: FrameClock::new(window),
        }
    }

    /// What a touchpad did since the last call (Windows; elsewhere it comes as window events).
    pub(crate) fn touchpad_motion(&self) -> Option<TouchpadMotion> {
        #[cfg(windows)]
        return self.touchpad.as_ref()?.take();
        #[cfg(not(windows))]
        None
    }

    /// What was dragged over the window or dropped on it since the last call (Windows and macOS;
    /// elsewhere winit reports files as window events).
    #[cfg(any(windows, target_os = "macos"))]
    pub(crate) fn take_drops(&self) -> Option<drops::Drops> {
        self.drops.as_ref()?.take()
    }

    /// Whether a touchpad gesture runs, which takes a frame at a time to follow.
    pub(crate) fn touchpad_running(&self) -> bool {
        #[cfg(windows)]
        return self.touchpad.as_ref().is_some_and(windows::Touchpad::running);
        #[cfg(not(windows))]
        false
    }

    /// Without it the caller animates on a timer.
    pub(crate) fn has_frame_clock(&self) -> bool {
        #[cfg(any(target_vendor = "apple", target_os = "android"))]
        return self.clock.is_some();
        #[cfg(windows)]
        return self.clock.works();
        #[cfg(not(any(target_vendor = "apple", target_os = "android", windows)))]
        false
    }

    #[cfg_attr(
        not(any(target_vendor = "apple", target_os = "android", windows)),
        allow(unused_variables)
    )]
    pub(crate) fn set_animating(&mut self, animating: bool) {
        #[cfg(windows)]
        self.clock.set_running(animating);
        #[cfg(any(target_vendor = "apple", target_os = "android"))]
        if let Some(clock) = &mut self.clock {
            clock.set_running(animating);
        }
    }
}

/// Adds text the input method inserted directly to a key event (macOS).
#[cfg(target_os = "macos")]
pub(crate) use apple::with_inserted_text as key_event;

/// No-op: winit provides the text here.
#[cfg(not(target_os = "macos"))]
pub(crate) fn key_event(event: KeyEvent) -> KeyEvent {
    event
}

/// Text input from a system control or FUI's input method (iOS, Android, X11).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    not(any(
        target_os = "ios",
        target_os = "android",
        all(unix, not(any(target_vendor = "apple", target_os = "android")))
    )),
    allow(dead_code)
)]
pub(crate) enum TextEvent {
    Commit(String),
    /// Composing text and the input method's cursor in it (a byte range; `None` is the end);
    /// empty text ends composition.
    Preedit(String, Option<(usize, usize)>),
    /// A key the control leaves to the text input, such as Enter, an arrow, or Backspace with
    /// nothing left in the control.
    #[cfg(any(target_os = "ios", target_os = "android"))]
    Key(crate::input::Key),
}

/// Syncs the system text control and returns true, where one handles input (iOS, `FuiActivity`
/// on Android, and FUI's XIM client on X11). It shows or hides the keyboard by focus and resets
/// when focus switches inputs. On false the caller toggles the IME through winit.
#[cfg_attr(not(target_os = "ios"), allow(unused_variables))]
pub(crate) fn sync_text_field(
    window: &Arc<Window>,
    focused: bool,
    area: Option<Rect>,
    switched: bool,
) -> bool {
    #[cfg(target_os = "ios")]
    {
        apple::focus_text_field(window, focused, area, switched);
        true
    }
    #[cfg(target_os = "android")]
    {
        android::sync_text_input(focused, switched)
    }
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    {
        linux::ime_sync(window, focused, area, switched)
    }
    #[cfg(not(any(
        target_os = "ios",
        target_os = "android",
        all(unix, not(any(target_vendor = "apple", target_os = "android")))
    )))]
    {
        false
    }
}

/// Forwards a key event to the input method FUI owns (X11); returns whether it consumed the key.
pub(crate) fn ime_key(window: &Window, pressed: bool) -> bool {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    return linux::ime_key(window, pressed);
    #[cfg(not(all(unix, not(any(target_vendor = "apple", target_os = "android")))))]
    {
        let _ = (window, pressed);
        false
    }
}

/// Tells the input method FUI owns (X11) that the window gained or lost the keyboard focus.
pub(crate) fn ime_focus(window: &Window, focused: bool) {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    linux::ime_focus(window, focused);
    #[cfg(not(all(unix, not(any(target_vendor = "apple", target_os = "android")))))]
    let _ = (window, focused);
}

/// Removes the input context of a closed window.
pub(crate) fn ime_close(window: &Window) {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    linux::ime_close(window);
    #[cfg(not(all(unix, not(any(target_vendor = "apple", target_os = "android")))))]
    let _ = window;
}

/// How often to check the input method FUI owns (X11) while a text field wants it.
pub(crate) fn ime_polling() -> Option<std::time::Duration> {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    return linux::ime_polling();
    #[cfg(not(all(unix, not(any(target_vendor = "apple", target_os = "android")))))]
    None
}

/// Handles the pending messages of the input method FUI owns (X11) and returns whether any text
/// changed.
pub(crate) fn ime_poll() -> bool {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    return linux::ime_poll();
    #[cfg(not(all(unix, not(any(target_vendor = "apple", target_os = "android")))))]
    false
}

/// Places the composition window of the IME at the caret `area`, in logical pixels, after winit
/// has placed the candidates. Only Windows needs it.
pub(crate) fn place_ime_composition(window: &Window, area: Rect) {
    #[cfg(windows)]
    windows::place_composition(window, area);
    #[cfg(not(windows))]
    let _ = (window, area);
}

/// Merges system control or input method text into `input`; `trace` logs to stderr.
pub(crate) fn take_text(window: Option<&Window>, input: &mut Input, trace: bool) {
    #[cfg(not(all(unix, not(any(target_vendor = "apple", target_os = "android")))))]
    let _ = window;
    #[cfg(target_os = "ios")]
    let events = apple::take_text_events();
    #[cfg(target_os = "android")]
    let events = android::take_text_events();
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    let events = linux::ime_take_text(window);
    #[cfg(not(any(
        target_os = "ios",
        target_os = "android",
        all(unix, not(any(target_vendor = "apple", target_os = "android")))
    )))]
    let events: Vec<TextEvent> = Vec::new();
    for event in events {
        if trace {
            eprintln!("fui: text {event:?}");
        }
        match event {
            TextEvent::Commit(text) => {
                input.preedit.clear();
                input.preedit_cursor = None;
                input.text.push_str(&text);
            }
            TextEvent::Preedit(text, cursor) => {
                (input.preedit, input.preedit_cursor) = (text, cursor);
            }
            #[cfg(any(target_os = "ios", target_os = "android"))]
            TextEvent::Key(key) => input.push_key(key),
        }
    }
}
