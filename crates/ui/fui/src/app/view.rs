//! One window of the app: interface state, the system window and renderer, and event and output
//! syncing. See `runner` for multiple windows.

use std::path::PathBuf;
use std::sync::{Arc, Weak};
use std::time::Duration;

use fui_render::{Font, Rect, Renderer};
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::keyboard::{Key as WinitKey, ModifiersState, NamedKey};
use winit::window::{
    Fullscreen, ResizeDirection, Theme as WinitTheme, Window as WinitWindow, WindowLevel,
};

use super::runner::Event;
use super::touch::Touch;
use super::{App, Appearance, Options, TextScale, Waker};
use crate::context::{Context, FrameOutput, MOMENTUM_HANDOFF};
#[cfg(any(windows, target_os = "macos"))]
use crate::drag_out::drag_image;
use crate::drag_out::{DragEnd, DragOut};
use crate::id::Id;
use crate::input::{CursorIcon, Key, KeyCode, Shortcut};
use crate::locale::Locale;
use crate::platform::{self, Instant, MOBILE, Native, screens};
use crate::theme::Theme;
use crate::window::{Attention, Window};
use crate::wrap;

mod input_events;
mod key_poll;
mod presentation;
mod window_attrs;
mod window_sync;

#[cfg(test)]
mod tests;

/// Whether a window without decorations is resized by its edges here, in [`EDGE`]. macOS does
/// it itself, and the web and mobile have no windows to resize.
const RESIZES_BY_EDGES: bool =
    !MOBILE && cfg!(not(any(target_os = "macos", target_arch = "wasm32")));

/// Logical pixels along the edges of a window without decorations where a press resizes it.
const EDGE: f32 = 5.0;

/// Logical pixels along an edge, from a corner, where a press resizes by that corner.
const CORNER: f32 = 14.0;

/// Android: interval for re-reading the insets.
#[cfg(target_os = "android")]
const INSETS_POLL: Duration = Duration::from_millis(250);

/// Android: keeps re-reading after the input method closes, to cover the keyboard animation.
#[cfg(target_os = "android")]
const INSETS_SETTLE: Duration = Duration::from_secs(1);

fn winit_cursor(cursor: CursorIcon) -> winit::window::CursorIcon {
    use winit::window::CursorIcon as W;
    match cursor {
        CursorIcon::Default => W::Default,
        CursorIcon::Pointer => W::Pointer,
        CursorIcon::Text => W::Text,
        CursorIcon::VerticalText => W::VerticalText,
        CursorIcon::Grab => W::Grab,
        CursorIcon::Grabbing => W::Grabbing,
        CursorIcon::ResizeHorizontal => W::EwResize,
        CursorIcon::ResizeVertical => W::NsResize,
        CursorIcon::ResizeNwse => W::NwseResize,
        CursorIcon::ResizeNesw => W::NeswResize,
        CursorIcon::ResizeColumn => W::ColResize,
        CursorIcon::ResizeRow => W::RowResize,
        CursorIcon::Move => W::Move,
        CursorIcon::AllScroll => W::AllScroll,
        CursorIcon::Crosshair => W::Crosshair,
        CursorIcon::Cell => W::Cell,
        CursorIcon::Progress => W::Progress,
        CursorIcon::Wait => W::Wait,
        CursorIcon::Copy => W::Copy,
        CursorIcon::Alias => W::Alias,
        CursorIcon::ContextMenu => W::ContextMenu,
        CursorIcon::Help => W::Help,
        CursorIcon::ZoomIn => W::ZoomIn,
        CursorIcon::ZoomOut => W::ZoomOut,
        CursorIcon::NotAllowed => W::NotAllowed,
    }
}

/// Title bar theme; `None` follows the system.
fn window_theme(appearance: Appearance) -> Option<WinitTheme> {
    match appearance {
        // winit does not know the system appearance on Linux (X11 treats `None` as dark; Wayland
        // blocks querying the portal at window creation), and on Windows a window created without
        // a theme has the system's title bar restored over a theme set later: pass the value read.
        Appearance::System => platform::system_dark_hint().map(|dark| match dark {
            true => WinitTheme::Dark,
            false => WinitTheme::Light,
        }),
        Appearance::Light => Some(WinitTheme::Light),
        Appearance::Dark => Some(WinitTheme::Dark),
    }
}

/// The edge or corner by which a press at `at` resizes a `size` window, in logical pixels.
fn edge_at(at: (f32, f32), size: (f32, f32)) -> Option<ResizeDirection> {
    use ResizeDirection as To;
    let ((x, y), (w, h)) = (at, size);
    let within = |reach: f32| (x < reach, x >= w - reach, y < reach, y >= h - reach);
    let (left, right, top, bottom) = within(EDGE);
    if !(left || right || top || bottom) || !(0.0..w).contains(&x) || !(0.0..h).contains(&y) {
        return None;
    }
    // Along an edge, the ends reach further than the edge is thick.
    let (left, right, top, bottom) = within(CORNER);
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => To::NorthWest,
        (_, true, true, _) => To::NorthEast,
        (true, _, _, true) => To::SouthWest,
        (_, true, _, true) => To::SouthEast,
        (true, ..) => To::West,
        (_, true, ..) => To::East,
        (_, _, true, _) => To::North,
        _ => To::South,
    })
}

fn window_level(always_on_top: bool) -> WindowLevel {
    if always_on_top {
        WindowLevel::AlwaysOnTop
    } else {
        WindowLevel::Normal
    }
}

/// Light theme, dark theme, appearance, locale, text size and zoom.
pub(super) type Style = (Theme, Theme, Appearance, Locale, TextScale, f32);

pub(super) struct Shared {
    pub(super) proxy: EventLoopProxy<Event>,
    /// Set by `FUI_TRACE`: log events and frames to stderr to find needless redraws.
    pub(super) trace: bool,
    /// Origin of startup logs.
    pub(super) started: Instant,
    /// The application's identity, from the options given to `run`.
    pub(super) app_id: Option<String>,
}

impl Shared {
    pub(super) fn mark(&self, step: &str) {
        if self.trace {
            let ms = self.started.elapsed().as_secs_f64() * 1000.0;
            eprintln!("fui: {step} at {ms:.1} ms");
        }
    }
}

/// Destroyed on mobile suspend and rebuilt on resume.
pub(super) struct Surface {
    pub(super) window: Arc<WinitWindow>,
    pub(super) renderer: Renderer,
    pub(super) native: Native,
    pub(super) access: accesskit_winit::Adapter,
}

pub(super) struct View {
    pub(super) key: Window,
    pub(super) options: Options,
    pub(super) ctx: Context,
    /// Keeps the window the parent of its open file dialog; dropped before the window, declared
    /// before it.
    dialog_parent: platform::DialogParent,
    pub(super) surface: Option<Surface>,
    /// Cursor the interface last asked for, sent to the window unless an [`Self::edge`] shows
    /// its own.
    pub(super) cursor: CursorIcon,
    /// Whether the window keeps alpha: asked for in the options and shown by the system.
    pub(super) transparent: bool,
    /// The decoration setting, initially from the options and then as last requested.
    decorations: bool,
    /// The decoration setting last sent to the window. It trails `decorations` while full
    /// screen, where the change waits for the window to leave.
    applied_decorations: bool,
    /// Whether the pointer goes through the window, as last sent to it.
    click_through: bool,
    /// The edge of a window without decorations under the pointer, which a press resizes by.
    edge: Option<ResizeDirection>,
    dialog_open: Option<Arc<Id>>,
    /// Appearance last sent to the window.
    pub(super) appearance: Appearance,
    pub(super) modifiers: ModifiersState,
    /// Shown on the screen: after the first frame, and again after each frame that ends being
    /// hidden.
    pub(super) shown: bool,
    /// Hidden by the app, or opened so.
    pub(super) hidden: bool,
    /// Not hidden, nor over a window that is: drawn and shown.
    pub(super) visible: bool,
    /// Showing waits for a frame at the size the first one asked for.
    pub(super) held: bool,
    /// Take the keyboard once shown.
    pub(super) focus_on_show: bool,
    /// Move to the middle before it first shows.
    center: bool,
    /// The maximize button of a title bar of the app's own as last sent, in physical pixels.
    maximize_button: Option<Rect>,
    /// Where to show it again, where the system would not keep its place while hidden.
    hidden_at: Option<winit::dpi::Position>,
    /// The window it opened over and stays over, while that is open.
    pub(super) parent: Option<(Window, Weak<WinitWindow>)>,
    /// The bounds of the screen the window was last on, in physical pixels.
    screen: Option<Rect>,
    /// Continuous drawing requested.
    pub(super) animating: bool,
    pub(super) wake: Option<Instant>,
    /// When the last frame started, from which the animation timer counts.
    pub(super) last_frame: Instant,
    /// IME state last sent to the window.
    pub(super) ime: Option<bool>,
    /// Candidate window area last sent, with the scale it was sent at: Windows and X11 turn it into
    /// pixels at once, so a new scale must send it again. Forgotten when the IME is switched, the
    /// window gains focus or the IME starts, as the input method may have moved it.
    pub(super) ime_area: Option<(Rect, f64)>,
    /// IME target of the previous frame.
    pub(super) ime_target: Option<Id>,
    /// Whether the platform handled the IME on the previous frame (iOS, Android, and FUI's XIM
    /// client on X11); false means winit does.
    ime_handled: bool,
    pub(super) touch: Touch,
    /// A finger just lifted: clear the pointer after this frame, as touch has no hover.
    pub(super) lifted: bool,
    /// When a trackpad gesture last ended, where the platform tells.
    wheel_ended: Option<Instant>,
    /// Whether the window is minimized. Keep the layout and scroll positions until it returns.
    minimized: bool,
    /// The scale changed and no frame was drawn since.
    rescaled: bool,
    /// Android: last IME state change and last inset read.
    #[cfg(target_os = "android")]
    pub(super) insets_polled: (Instant, Instant),
    /// Android: whether system bar icons are set for the dark theme.
    #[cfg(target_os = "android")]
    pub(super) bars_dark: Option<bool>,
    /// Android: whether system back is intercepted for an open popup or dialog.
    #[cfg(target_os = "android")]
    pub(super) back_handled: Option<bool>,
    /// Got input that may change app state: redraw the other windows too.
    pub(super) touched: bool,
    attention: Asked,
}

/// The attention a window asked the system for, so that asking again every frame does not
/// restart the request.
#[derive(Debug, Default)]
struct Asked {
    /// Asked for and not yet ended by focus.
    on: Option<Attention>,
    focused: bool,
}

impl Asked {
    /// What to ask the system after a frame that asked for `wanted`, if anything. A focused
    /// window does not ask.
    fn ask(&mut self, wanted: Option<Attention>) -> Option<Option<Attention>> {
        if wanted == self.on || (wanted.is_some() && self.focused) {
            return None;
        }
        self.on = wanted;
        Some(wanted)
    }

    /// Focus ends a request.
    fn focus(&mut self, focused: bool) {
        self.focused = focused;
        if focused {
            self.on = None;
        }
    }
}

/// Filters repeated requests and windows whose decorations cannot change.
fn decoration_change(current: bool, wanted: Option<bool>, transparent: bool) -> Option<bool> {
    wanted.filter(|&value| {
        !(value == current
            || MOBILE
            || cfg!(target_arch = "wasm32")
            || (cfg!(windows) && transparent))
    })
}

/// Where a window of `size` goes to be in the middle of `area`, with its top left corner kept in
/// `within` and as much of the rest as fits.
fn middle(area: Rect, (w, h): (f32, f32), within: Rect) -> (f32, f32) {
    let x = (area.x + (area.w - w) / 2.0).min(within.right() - w).max(within.x);
    let y = (area.y + (area.h - h) / 2.0).min(within.bottom() - h).max(within.y);
    (x, y)
}

/// A late answer can arrive after another window took the same name and opened the same dialog.
fn finish_file_dialog(pending: &mut Option<Arc<Id>>, request: &Arc<Id>) -> Option<Id> {
    pending.take_if(|current| Arc::ptr_eq(current, request)).map(|id| *id)
}

/// Time between frames at a refresh rate in millihertz. Windows reports 0 or 1 Hz for the
/// hardware default and Wayland 0 for an unknown rate: use 60 Hz below 20 Hz.
fn frame_interval(millihertz: Option<u32>) -> Duration {
    let rate = millihertz.filter(|&mhz| mhz >= 20_000).unwrap_or(60_000);
    Duration::from_micros(1_000_000_000 / u64::from(rate))
}

fn named_key(key: NamedKey) -> Option<Key> {
    Some(match key {
        NamedKey::Backspace => Key::Backspace,
        NamedKey::Delete => Key::Delete,
        NamedKey::Insert => Key::Insert,
        NamedKey::ArrowLeft => Key::Left,
        NamedKey::ArrowRight => Key::Right,
        NamedKey::ArrowUp => Key::Up,
        NamedKey::ArrowDown => Key::Down,
        NamedKey::Home => Key::Home,
        NamedKey::End => Key::End,
        NamedKey::Enter => Key::Enter,
        NamedKey::Tab => Key::Tab,
        NamedKey::Space => Key::Space,
        NamedKey::Escape => Key::Escape,
        NamedKey::PageUp => Key::PageUp,
        NamedKey::PageDown => Key::PageDown,
        NamedKey::F1 => Key::F1,
        NamedKey::F2 => Key::F2,
        NamedKey::F3 => Key::F3,
        NamedKey::F4 => Key::F4,
        NamedKey::F5 => Key::F5,
        NamedKey::F6 => Key::F6,
        NamedKey::F7 => Key::F7,
        NamedKey::F8 => Key::F8,
        NamedKey::F9 => Key::F9,
        NamedKey::F10 => Key::F10,
        NamedKey::F11 => Key::F11,
        NamedKey::F12 => Key::F12,
        _ => return None,
    })
}
