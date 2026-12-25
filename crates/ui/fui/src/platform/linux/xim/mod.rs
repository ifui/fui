//! X Input Method client for X11 windows.
//!
//! winit places the input method's candidate window with `XSetICValues(XNPreeditAttributes,
//! XNSpotLocation)`. libX11 before 1.8.2 rejects `XNSpotLocation` for an `XIMPreeditCallbacks`
//! context (freedesktop bug 1580), so on those systems the candidate window stays in the corner
//! of the window while composing inline. FUI keeps its own XIM context on X11, sends the spot
//! directly through the XIM protocol, and keeps using preedit callbacks so composition stays
//! inline. Displays without an XIM server, and Wayland, leave the input method to winit.
//!
//! XIM 输入法客户端入口：持有全局连接状态，协调窗口的输入上下文同步、焦点、按键转发、轮询与文本取回；连接与上下文操作在 `client`，协议消息泵在 `protocol`，回调状态机在 `handler`，`COMPOUND_TEXT` 解码在 `compound`。

mod client;
mod compound;
mod handler;
mod protocol;

use client::Xim;

use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use fui_render::Rect;
use winit::window::Window as WinitWindow;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};
use x11rb::rust_connection::RustConnection;
use zed_xim::x11rb::X11rbClient;
use zed_xim::{Attribute, AttributeName, Client, Point};

use crate::platform::TextEvent;

type XimClient = X11rbClient<RustConnection>;

/// How long the input method has to answer a key press before the key goes to the application.
const KEY_TIMEOUT: Duration = Duration::from_millis(200);
/// How long to wait for the input method to open and create its first context.
const OPEN_TIMEOUT: Duration = Duration::from_millis(1000);
/// How long to wait for the input method's reply to creating another context.
const IC_TIMEOUT: Duration = Duration::from_millis(500);
/// How long to wait for the raw key event matching a winit key event.
const RAW_KEY_TIMEOUT: Duration = Duration::from_millis(50);
/// How often a failed connection to an input method is tried again.
const RETRY: Duration = Duration::from_secs(5);
/// How often the event loop checks the input method while a text field is focused, so that
/// commits and preedit changes that arrive without a window event (such as picking a candidate
/// with the pointer) are shown.
pub(crate) const POLL: Duration = Duration::from_millis(50);

/// The XIM connection, made on the first focused text field and dropped when it fails.
static XIM: OnceLock<Mutex<State>> = OnceLock::new();

#[derive(Default)]
struct State {
    xim: Option<Xim>,
    retry_at: Option<Instant>,
}

fn lock() -> MutexGuard<'static, State> {
    XIM.get_or_init(|| Mutex::new(State::default()))
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Enables or disables the input method for an X11 window's focused text field, at `area` in
/// logical pixels. Returns whether this connection handles the window's input; false leaves it to
/// winit.
pub(crate) fn sync(
    window: &WinitWindow,
    enabled: bool,
    area: Option<Rect>,
    switched: bool,
) -> bool {
    let Some(id) = super::x11::x11_id(window) else {
        return false;
    };
    let scale = window.scale_factor();
    let spot = area.map(|area| (physical(area.x, scale), physical(area.y, scale)));
    let mut state = lock();
    if state.xim.is_none() {
        if !enabled {
            return false;
        }
        if state.retry_at.is_some_and(|at| Instant::now() < at) {
            return false;
        }
        match Xim::open(id) {
            Some(xim) => {
                state.xim = Some(xim);
                state.retry_at = None;
                // winit's input method may have been used before, or after a failure.
                window.set_ime_allowed(false);
            }
            None => {
                state.retry_at = Some(Instant::now() + RETRY);
                return false;
            }
        }
    }
    let Some(xim) = state.xim.as_mut() else {
        return false;
    };
    if xim.sync(id, enabled, spot, switched, window.has_focus()).is_err() {
        state.xim = None;
        state.retry_at = Some(Instant::now() + RETRY);
        return false;
    }
    true
}

/// Tells the input method that the window gained or lost the keyboard focus.
pub(crate) fn focus(window: &WinitWindow, focused: bool) {
    let Some(id) = super::x11::x11_id(window) else {
        return;
    };
    let mut state = lock();
    let Some(xim) = state.xim.as_mut() else {
        return;
    };
    if xim.focus(id, focused).is_err() {
        state.xim = None;
        state.retry_at = Some(Instant::now() + RETRY);
    }
}

/// Forwards a key event of an X11 window to the input method; returns whether it consumed the
/// key, in which case the application must not handle it.
pub(crate) fn key(window: &WinitWindow, pressed: bool) -> bool {
    let Some(id) = super::x11::x11_id(window) else {
        return false;
    };
    let mut state = lock();
    let Some(xim) = state.xim.as_mut() else {
        return false;
    };
    match xim.key(id, pressed) {
        Ok(consumed) => consumed,
        Err(()) => {
            state.xim = None;
            state.retry_at = Some(Instant::now() + RETRY);
            false
        }
    }
}

/// Removes the input context of a closed window.
pub(crate) fn close(window: &WinitWindow) {
    let Some(id) = super::x11::x11_id(window) else {
        return;
    };
    let mut state = lock();
    let Some(xim) = state.xim.as_mut() else {
        return;
    };
    if xim.close(id).is_err() {
        state.xim = None;
        state.retry_at = Some(Instant::now() + RETRY);
    }
}

/// Whether a text field wants the input method on some window.
pub(crate) fn active() -> bool {
    lock()
        .xim
        .as_ref()
        .is_some_and(|xim| xim.windows.values().any(|window| window.enabled && window.focused))
}

/// Handles the input method's pending messages and returns whether any text changed.
pub(crate) fn poll() -> bool {
    let mut state = lock();
    let Some(xim) = state.xim.as_mut() else {
        return false;
    };
    if xim.pump().is_err() {
        state.xim = None;
        state.retry_at = Some(Instant::now() + RETRY);
        return false;
    }
    !xim.handler.events.is_empty()
}

/// Takes the text the input method produced for `window`.
pub(crate) fn take_text(window: Option<&WinitWindow>) -> Vec<TextEvent> {
    let Some(id) = window.and_then(super::x11::x11_id) else {
        return Vec::new();
    };
    let mut state = lock();
    let Some(xim) = state.xim.as_mut() else {
        return Vec::new();
    };
    if xim.pump().is_err() {
        state.xim = None;
        state.retry_at = Some(Instant::now() + RETRY);
        return Vec::new();
    }
    xim.take_text(id)
}

fn physical(value: f32, scale: f64) -> i16 {
    (f64::from(value) * scale)
        .round()
        .clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16
}

/// The locale the input method is opened with, as Xlib passes the current locale.
fn locale() -> String {
    ["LC_ALL", "LC_CTYPE", "LANG"]
        .into_iter()
        .find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
        .unwrap_or_else(|| "C".to_owned())
}

/// The XIM server named by `XMODIFIERS`, or the first one in `XIM_SERVERS`.
fn server_name(conn: &RustConnection, screen: usize) -> Option<String> {
    if let Some(name) = std::env::var("XMODIFIERS")
        .ok()
        .and_then(|value| value.strip_prefix("@im=").map(str::to_owned))
        .filter(|name| !name.is_empty())
    {
        return Some(name);
    }
    let root = conn.setup().roots.get(screen)?.root;
    let servers = conn.intern_atom(false, b"XIM_SERVERS").ok()?.reply().ok()?.atom;
    let reply = conn
        .get_property(false, root, servers, AtomEnum::ATOM, 0, u32::MAX)
        .ok()?
        .reply()
        .ok()?;
    for atom in reply.value32()? {
        let Ok(cookie) = conn.get_atom_name(atom) else {
            continue;
        };
        let Ok(reply) = cookie.reply() else {
            continue;
        };
        let Ok(name) = String::from_utf8(reply.name) else {
            continue;
        };
        if let Some(name) = name.strip_prefix("@server=") {
            return Some(name.to_owned());
        }
    }
    None
}

/// The spot of the input method's caret inside one input context.
fn spot_attributes(client: &XimClient, (x, y): (i16, i16)) -> Vec<Attribute> {
    client
        .build_ic_attributes()
        .nested_list(AttributeName::PreeditAttributes, |list| {
            list.push(AttributeName::SpotLocation, Point { x, y });
        })
        .build()
}
