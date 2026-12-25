//! XIM 连接与窗口输入上下文：打开（及失败后重连）XIM、按窗口创建输入上下文、启用/禁用输入法、同步预编辑光标位置、焦点与按键事件选择，并转发按键等待同步回复；窗口关闭时清理上下文，从已移除窗口取回文本。

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    Atom, ChangeWindowAttributesAux, ConnectionExt as _, EventMask, KEY_PRESS_EVENT,
    KEY_RELEASE_EVENT, KeyPressEvent, Window,
};
use x11rb::rust_connection::RustConnection;
use zed_xim::Client;
use zed_xim::ForwardEventFlag;
use zed_xim::x11rb::{HasConnection, X11rbClient};

use super::handler::Handler;
use super::{
    IC_TIMEOUT, KEY_TIMEOUT, OPEN_TIMEOUT, RAW_KEY_TIMEOUT, XimClient, server_name, spot_attributes,
};
use crate::platform::TextEvent;

/// A connected XIM server and the windows it serves.
pub(super) struct Xim {
    pub(super) client: XimClient,
    pub(super) handler: Handler,
    pub(super) windows: HashMap<Window, WindowState>,
    /// The window whose input context has the input focus.
    pub(super) active: Option<Window>,
    /// Synchronous key events waiting for their `SyncReply`.
    pub(super) pending_sync: u64,
    pub(super) protocol: Atom,
}

#[derive(Default)]
pub(super) struct WindowState {
    /// A text field in the window wants the input method.
    pub(super) enabled: bool,
    /// The window has the keyboard focus.
    pub(super) focused: bool,
    /// Key events are selected on our connection for this window.
    pub(super) selected: bool,
    /// The spot last sent, in physical pixels of the window.
    pub(super) spot: Option<(i16, i16)>,
    /// Raw key events not yet matched with winit's key events.
    pub(super) keys: VecDeque<KeyPressEvent>,
}

impl Xim {
    /// Connects to the XIM server and opens the first input context for `window`.
    pub(super) fn open(window: Window) -> Option<Self> {
        let (conn, screen) = RustConnection::connect(None).ok()?;
        let name = server_name(&conn, screen)?;
        let client = X11rbClient::init(conn, screen, Some(&name)).ok()?;
        let protocol = client.conn().intern_atom(false, b"_XIM_PROTOCOL").ok()?.reply().ok()?.atom;
        let mut xim = Xim {
            client,
            handler: Handler::new(window),
            windows: HashMap::from([(window, WindowState::default())]),
            active: None,
            pending_sync: 0,
            protocol,
        };
        let deadline = Instant::now() + OPEN_TIMEOUT;
        let ready = xim.pump_until(deadline, |xim| xim.handler.ics.contains_key(&window)).ok()?;
        ready.then_some(xim)
    }

    /// Opens an input context for `window` if it has none.
    fn ensure_ic(&mut self, window: Window) -> Result<u16, ()> {
        if let Some(&ic) = self.handler.ics.get(&window) {
            return Ok(ic);
        }
        let im = self.handler.im_id;
        self.handler.create_ic(&mut self.client, im, window).map_err(|_| ())?;
        let deadline = Instant::now() + IC_TIMEOUT;
        if !self.pump_until(deadline, |xim| xim.handler.ics.contains_key(&window))? {
            return Err(());
        }
        self.handler.ics.get(&window).copied().ok_or(())
    }

    pub(super) fn sync(
        &mut self,
        window: Window,
        enabled: bool,
        spot: Option<(i16, i16)>,
        switched: bool,
        focused: bool,
    ) -> Result<(), ()> {
        self.pump()?;
        self.windows.entry(window).or_default().focused = focused;
        if enabled {
            let ic = self.ensure_ic(window)?;
            if switched {
                self.client.reset_ic(self.handler.im_id, ic).map_err(|_| ())?;
                self.handler.clear_preedit(ic);
            }
            let state = self.windows.entry(window).or_default();
            let update = state.spot != spot || !state.enabled;
            state.enabled = true;
            state.spot = spot;
            if update && let Some(spot) = spot {
                self.set_spot(ic, spot)?;
            }
        } else {
            let was_enabled = {
                let state = self.windows.entry(window).or_default();
                std::mem::replace(&mut state.enabled, false)
            };
            if was_enabled && let Some(&ic) = self.handler.ics.get(&window) {
                let _ = self.client.reset_ic(self.handler.im_id, ic);
                self.handler.clear_preedit(ic);
            }
        }
        self.apply_focus()
    }

    pub(super) fn focus(&mut self, window: Window, focused: bool) -> Result<(), ()> {
        self.pump()?;
        let state = self.windows.entry(window).or_default();
        state.focused = focused;
        if !focused {
            state.keys.clear();
        }
        self.apply_focus()
    }

    /// Gives the input focus and the key events to the window that wants both, and takes them
    /// from any other.
    fn apply_focus(&mut self) -> Result<(), ()> {
        let desired = self
            .windows
            .iter()
            .find_map(|(&window, state)| (state.enabled && state.focused).then_some(window));
        if desired == self.active {
            return Ok(());
        }
        let im = self.handler.im_id;
        if let Some(old) = self.active {
            if let Some(&ic) = self.handler.ics.get(&old) {
                let _ = self.client.unset_focus(im, ic);
            }
            if let Some(state) = self.windows.get_mut(&old) {
                state.selected = false;
                state.keys.clear();
            }
            let _ = self.select_keys(old, false);
        }
        if let Some(new) = desired {
            if let Some(&ic) = self.handler.ics.get(&new) {
                self.client.set_focus(im, ic).map_err(|_| ())?;
                if let Some(spot) = self.windows.get(&new).and_then(|state| state.spot) {
                    self.set_spot(ic, spot)?;
                }
            }
            if let Some(state) = self.windows.get_mut(&new) {
                state.selected = true;
                state.keys.clear();
            }
            self.select_keys(new, true)?;
        }
        self.active = desired;
        Ok(())
    }

    /// Selects or clears the key events our connection receives for `window`, leaving winit's
    /// selection alone.
    fn select_keys(&self, window: Window, on: bool) -> Result<(), ()> {
        let mask = if on {
            EventMask::KEY_PRESS | EventMask::KEY_RELEASE
        } else {
            EventMask::NO_EVENT
        };
        let aux = ChangeWindowAttributesAux::new().event_mask(mask);
        let conn = self.client.conn();
        conn.change_window_attributes(window, &aux).map_err(|_| ())?;
        conn.flush().map_err(|_| ())?;
        Ok(())
    }

    fn set_spot(&mut self, ic: u16, spot: (i16, i16)) -> Result<(), ()> {
        let attributes = spot_attributes(&self.client, spot);
        if !attributes.is_empty() {
            self.client.set_ic_values(self.handler.im_id, ic, attributes).map_err(|_| ())?;
        }
        self.handler.spots.insert(ic, spot);
        Ok(())
    }

    pub(super) fn key(&mut self, window: Window, pressed: bool) -> Result<bool, ()> {
        if self.active != Some(window) {
            return Ok(false);
        }
        let Some(&ic) = self.handler.ics.get(&window) else {
            return Ok(false);
        };
        let want = if pressed {
            KEY_PRESS_EVENT
        } else {
            KEY_RELEASE_EVENT
        };
        let Some(raw) = self.raw_key(window, want)? else {
            return Ok(false);
        };
        if !pressed {
            self.client
                .forward_event(self.handler.im_id, ic, ForwardEventFlag::empty(), &raw)
                .map_err(|_| ())?;
            return Ok(false);
        }
        self.handler.expected = Some((raw.detail, raw.response_type));
        self.handler.forwarded = false;
        self.pending_sync = self.pending_sync.saturating_add(1);
        self.client
            .forward_event(self.handler.im_id, ic, ForwardEventFlag::SYNCHRONOUS, &raw)
            .map_err(|_| ())?;
        let deadline = Instant::now() + KEY_TIMEOUT;
        let result = loop {
            self.pump()?;
            if self.pending_sync == 0 {
                // The server may forward an unconsumed event just after the reply.
                self.pump()?;
                break Ok(!self.handler.forwarded);
            }
            let now = Instant::now();
            if now >= deadline {
                break Err(());
            }
            std::thread::sleep((deadline - now).min(Duration::from_millis(1)));
        };
        self.handler.expected = None;
        result
    }

    /// The raw X key event matching the next winit key event of `window`.
    fn raw_key(&mut self, window: Window, want: u8) -> Result<Option<KeyPressEvent>, ()> {
        let deadline = Instant::now() + RAW_KEY_TIMEOUT;
        loop {
            self.pump()?;
            if let Some(state) = self.windows.get_mut(&window) {
                while let Some(front) = state.keys.front() {
                    if front.response_type == want {
                        return Ok(state.keys.pop_front());
                    }
                    // A release or press winit did not report: drop it to stay in step.
                    state.keys.pop_front();
                }
            }
            let now = Instant::now();
            if now >= deadline {
                return Ok(None);
            }
            std::thread::sleep((deadline - now).min(Duration::from_millis(1)));
        }
    }

    pub(super) fn close(&mut self, window: Window) -> Result<(), ()> {
        self.pump()?;
        let Some(state) = self.windows.remove(&window) else {
            return Ok(());
        };
        if let Some(ic) = self.handler.ics.remove(&window) {
            self.handler.windows_by_ic.remove(&ic);
            self.handler.spots.remove(&ic);
            self.handler.preedit.remove(&ic);
            let _ = self.client.destroy_ic(self.handler.im_id, ic);
        }
        if state.selected {
            let _ = self.select_keys(window, false);
        }
        self.handler.events.retain(|(at, _)| *at != window);
        if self.active == Some(window) {
            self.active = None;
        }
        self.apply_focus()
    }

    pub(super) fn take_text(&mut self, window: Window) -> Vec<TextEvent> {
        let mut taken = Vec::new();
        let mut kept = Vec::with_capacity(self.handler.events.len());
        for (at, event) in self.handler.events.drain(..) {
            if at == window {
                taken.push(event);
            } else {
                kept.push((at, event));
            }
        }
        self.handler.events = kept;
        taken
    }
}
