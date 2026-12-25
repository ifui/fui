//! X11 桌面集成：窗口句柄解析、初始位置提示与父窗口关系、工作区查询、屏幕变化监听及合成管理器检测。

use super::is_wayland;
use super::wayland;

use x11rb::NONE;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ConnectionExt as _, EventMask, PropMode, Window,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

/// Makes `window`, created hidden, stay over `parent`: on Wayland as its parent toplevel, on X11
/// as the window it is transient for, which the window manager keeps it above and minimizes it
/// with.
pub(crate) fn set_parent(window: &winit::window::Window, parent: &winit::window::Window) {
    if is_wayland(window) {
        wayland::set_parent(window, parent);
        return;
    }
    if let (Some(window), Some(parent)) = (x11_id(window), x11_id(parent)) {
        transient_for(window, parent);
    }
}

/// The X11 window of `window`, if it is one.
pub(super) fn x11_id(window: &winit::window::Window) -> Option<Window> {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(handle) => u32::try_from(handle.window).ok(),
        RawWindowHandle::Xcb(handle) => Some(handle.window.get()),
        _ => None,
    }
}

/// Marks the place of X11 `window`, not yet shown, as the one to show it at, `(x, y)` in physical
/// pixels, on a connection of its own: window managers place a new window as they see fit unless
/// its hints ask for a place.
pub(crate) fn hint_position(window: &winit::window::Window, (x, y): (i32, i32)) -> Option<()> {
    use x11rb::properties::{WmSizeHints, WmSizeHintsSpecification};
    let id = x11_id(window)?;
    let (conn, _) = RustConnection::connect(None).ok()?;
    let read = WmSizeHints::get_normal_hints(&conn, id).ok()?.reply().ok();
    let mut hints = read.flatten().unwrap_or_default();
    // As `Options::position` sets it at creation.
    hints.position = Some((WmSizeHintsSpecification::UserSpecified, x, y));
    hints.set_normal_hints(&conn, id).ok()?.check().ok()
}

/// Sets X11 `window` transient for `parent`, before it is shown, on a connection of its own.
fn transient_for(window: Window, parent: Window) -> Option<()> {
    let (conn, _) = RustConnection::connect(None).ok()?;
    let (property, kind) = (AtomEnum::WM_TRANSIENT_FOR, AtomEnum::WINDOW);
    let request = conn.change_property32(PropMode::REPLACE, window, property, kind, &[parent]);
    request.ok()?.check().ok()
}

/// Where windows go on the screens of the X desktop, as the window manager tells, in physical
/// pixels.
pub(crate) struct WorkAreas {
    /// One per screen, from GNOME and others: `_GTK_WORKAREAS_D<desktop>`.
    pub(crate) each: Vec<fui_render::Rect>,
    /// One for the whole desktop: `_NET_WORKAREA`.
    pub(crate) all: Option<fui_render::Rect>,
}

impl WorkAreas {
    /// The work area of the screen at `bounds`: its own where listed, else the whole desktop's.
    pub(crate) fn within(&self, bounds: fui_render::Rect) -> Option<fui_render::Rect> {
        let size = |r: fui_render::Rect| r.w * r.h;
        let own = self.each.iter().map(|area| area.intersect(bounds));
        own.max_by(|a, b| size(*a).total_cmp(&size(*b)))
            .filter(|area| size(*area) > 0.0)
            .or(self.all)
    }
}

/// Reads the work areas of the current desktop; `None` without an X server.
pub(crate) fn work_areas() -> Option<WorkAreas> {
    let (conn, screen) = RustConnection::connect(None).ok()?;
    let root = conn.setup().roots.get(screen)?.root;
    let cardinals = |name: &str| -> Option<Vec<u32>> {
        let atom = conn.intern_atom(true, name.as_bytes()).ok()?.reply().ok()?.atom;
        let request = conn.get_property(false, root, atom, AtomEnum::CARDINAL, 0, u32::MAX);
        Some(request.ok()?.reply().ok()?.value32()?.collect())
    };
    let rects = |values: Vec<u32>| -> Vec<fui_render::Rect> {
        let rect = |&[x, y, w, h]: &[u32; 4]| {
            fui_render::Rect::new(x as f32, y as f32, w as f32, h as f32)
        };
        values.as_chunks::<4>().0.iter().map(rect).collect()
    };
    let desktop = cardinals("_NET_CURRENT_DESKTOP").and_then(|v| v.first().copied()).unwrap_or(0);
    let each = cardinals(&format!("_GTK_WORKAREAS_D{desktop}")).map_or_else(Vec::new, rects);
    let all = cardinals("_NET_WORKAREA").map(rects);
    let all = all.and_then(|areas| areas.get(desktop as usize).copied());
    Some(WorkAreas { each, all })
}

/// Calls `changed` when the X screen changes size, as when a screen is connected or removed, or
/// the window manager changes the work areas or the desktop: on a connection and thread of their
/// own. Nothing without an X server.
pub(crate) fn watch_screens(changed: impl Fn() + Send + Sync + 'static) {
    let follow = move || {
        let (conn, screen) = RustConnection::connect(None).ok()?;
        let root = conn.setup().roots.get(screen)?.root;
        let atom = |name: &[u8]| Some(conn.intern_atom(false, name).ok()?.reply().ok()?.atom);
        // The window manager sets the per-screen areas together with these.
        let watched = [atom(b"_NET_WORKAREA")?, atom(b"_NET_CURRENT_DESKTOP")?];
        let events = EventMask::PROPERTY_CHANGE | EventMask::STRUCTURE_NOTIFY;
        let watching = ChangeWindowAttributesAux::new().event_mask(events);
        conn.change_window_attributes(root, &watching).ok()?.check().ok()?;
        loop {
            match conn.wait_for_event().ok()? {
                Event::PropertyNotify(e) if watched.contains(&e.atom) => changed(),
                Event::ConfigureNotify(e) if e.window == root => changed(),
                _ => {}
            }
        }
    };
    let spawned = std::thread::Builder::new().name("fui-screens".into());
    let _ = spawned.spawn(move || -> Option<()> { follow() });
}

/// Whether a compositing manager runs on the default X screen, so that windows show their alpha.
/// It owns the selection `_NET_WM_CM_Sn` of screen `n`.
pub(crate) fn composited() -> bool {
    let owned = || {
        let (conn, screen) = RustConnection::connect(None).ok()?;
        let name = format!("_NET_WM_CM_S{screen}");
        let atom = conn.intern_atom(false, name.as_bytes()).ok()?.reply().ok()?.atom;
        let owner = conn.get_selection_owner(atom).ok()?.reply().ok()?.owner;
        Some(owner != NONE)
    };
    owned().unwrap_or(false)
}
