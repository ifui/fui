//! 系统外观、文字缩放、桌面字体设置、深浅色监听，以及窗口焦点与通知、徽章和应用事件。

use super::*;

pub(crate) fn system_dark(window: &Window) -> bool {
    #[cfg(target_os = "android")]
    {
        let _ = window;
        android::night_mode()
    }
    // winit does not know it on X11, and on Wayland only what the app set: ask the portal.
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    {
        let asked = linux::portal::dark();
        asked.unwrap_or_else(|| window.theme() == Some(winit::window::Theme::Dark))
    }
    // winit's value goes stale once a theme is set: read the registry.
    #[cfg(windows)]
    {
        let _ = window;
        windows::appearance::dark()
    }
    // In a browser winit reads `prefers-color-scheme`.
    #[cfg(any(target_vendor = "apple", target_arch = "wasm32"))]
    {
        window.theme() == Some(winit::window::Theme::Dark)
    }
}

/// The system's text size as a scale of the platform's sizes: Windows' text size, GNOME's text
/// scaling factor on Wayland, Android's font size and the text size of iOS. 1 elsewhere: macOS has
/// none, and on X11 and the web it is already in the display scale that winit reports.
pub(crate) fn text_scale(window: &Window) -> f32 {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    {
        match linux::is_wayland(window) {
            true => linux::portal::text_scale().unwrap_or(1.0),
            false => 1.0,
        }
    }
    #[cfg(windows)]
    {
        let _ = window;
        windows::appearance::text_scale()
    }
    #[cfg(target_os = "android")]
    {
        let _ = window;
        android::font_scale()
    }
    #[cfg(target_os = "ios")]
    {
        let _ = window;
        apple::text_scale()
    }
    #[cfg(any(target_os = "macos", target_arch = "wasm32"))]
    {
        let _ = window;
        1.0
    }
}

/// Appearance known without a window: the desktop portal on Linux and other Unix desktops, and
/// the registry on Windows.
pub(crate) fn system_dark_hint() -> Option<bool> {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    {
        linux::portal::dark()
    }
    #[cfg(windows)]
    {
        Some(windows::appearance::dark())
    }
    #[cfg(not(any(
        windows,
        all(unix, not(any(target_vendor = "apple", target_os = "android")))
    )))]
    {
        None
    }
}

/// Follows appearance changes where winit does not report them (Linux and other Unix desktops,
/// and Windows, where windows are given a theme).
#[cfg_attr(
    not(any(
        windows,
        all(unix, not(any(target_vendor = "apple", target_os = "android")))
    )),
    allow(unused_variables)
)]
pub(crate) fn watch_appearance(changed: impl Fn() + Send + 'static) {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    linux::portal::watch(changed);
    #[cfg(windows)]
    windows::appearance::watch(changed);
}

/// The desktop's text settings for `window`, as the desktop's own applications read them: on
/// Linux and other Unix desktops, GNOME's from the portal on Wayland, and XSETTINGS or the X
/// resources on X11; on Windows, font smoothing. None elsewhere.
#[cfg_attr(
    not(all(unix, not(any(target_vendor = "apple", target_os = "android")))),
    allow(unused_variables)
)]
pub(crate) fn desktop_text(window: &Window) -> DesktopTextSettings {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    {
        let settings = match linux::is_wayland(window) {
            true => linux::portal::fonts(),
            false => linux::xsettings::fonts(),
        };
        settings.unwrap_or_default()
    }
    #[cfg(windows)]
    {
        windows::appearance::text()
    }
    #[cfg(not(any(
        windows,
        all(unix, not(any(target_vendor = "apple", target_os = "android")))
    )))]
    {
        DesktopTextSettings::default()
    }
}

/// The desktop's `ClearType` text contrast (`1000..=2200`) on Windows, or `None` elsewhere.
pub(crate) fn desktop_text_contrast() -> Option<u16> {
    #[cfg(windows)]
    {
        windows::appearance::text_contrast()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Calls `changed` when screens are connected, removed or rearranged, or their work areas change:
/// on macOS, Windows and X11. Call once, on the main thread.
#[cfg_attr(
    not(any(
        windows,
        target_os = "macos",
        all(unix, not(any(target_vendor = "apple", target_os = "android")))
    )),
    allow(unused_variables)
)]
pub(crate) fn watch_screens(changed: impl Fn() + Send + Sync + 'static) {
    #[cfg(target_os = "macos")]
    apple::watch_screens(changed);
    #[cfg(windows)]
    windows::watch_screens(changed);
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    linux::watch_screens(changed);
}

/// Follows the X11 text settings once an X11 `window` exists; the portal's come with the
/// appearance. Connecting to X from Wayland could start `XWayland` for nothing.
#[cfg_attr(
    not(all(unix, not(any(target_vendor = "apple", target_os = "android")))),
    allow(unused_variables)
)]
pub(crate) fn watch_desktop_text(window: &Window, changed: impl Fn() + Send + 'static) {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    if !linux::is_wayland(window) {
        linux::xsettings::watch(changed);
    }
}

/// Brings `window` to the front with the keyboard, restoring it if minimized. Wayland lets a
/// window take focus only from the user's own action, so there it asks for attention instead,
/// unless the `token` the desktop gave that action says it is the user's.
#[cfg_attr(
    not(all(unix, not(any(target_vendor = "apple", target_os = "android")))),
    allow(unused_variables)
)]
pub(crate) fn focus_window(window: &Window, token: Option<&str>) {
    #[cfg(not(any(target_os = "ios", target_os = "android", target_arch = "wasm32")))]
    {
        window.set_minimized(false);
        // A window comes forward only in the active application.
        #[cfg(target_os = "macos")]
        apple::dock::activate();
        window.focus_window();
        #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
        if linux::is_wayland(window) && !token.is_some_and(|token| linux::activate(window, token)) {
            window.request_user_attention(Some(winit::window::UserAttentionType::Informational));
        }
    }
}

/// Whether a window created transparent shows what is behind it: on macOS, Windows, Wayland on
/// Linux, and X11 with a compositing manager; not on X11 without one, on Wayland elsewhere, on
/// the web or on mobile.
#[cfg_attr(
    not(all(unix, not(any(target_vendor = "apple", target_os = "android")))),
    allow(unused_variables)
)]
pub(crate) fn shows_alpha(event_loop: &winit::event_loop::ActiveEventLoop) -> bool {
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    {
        use winit::platform::wayland::ActiveEventLoopExtWayland;
        if event_loop.is_wayland() {
            cfg!(target_os = "linux")
        } else {
            linux::composited()
        }
    }
    #[cfg(not(all(unix, not(any(target_vendor = "apple", target_os = "android")))))]
    {
        cfg!(any(windows, target_os = "macos"))
    }
}

/// Lets the pointer through `window` to what is behind it, or stops doing so. `transparent`
/// tells whether the window keeps alpha.
#[cfg_attr(not(windows), allow(unused_variables))]
pub(crate) fn set_click_through(window: &Window, click_through: bool, transparent: bool) {
    // Unsupported on the web and mobile, where the error is the answer.
    let _ = window.set_cursor_hittest(!click_through);
    #[cfg(windows)]
    if click_through && !transparent {
        windows::show_layered(window);
    }
}

/// Asks for attention for `window`, or stops asking (except on Wayland, where only focus ends a
/// request).
#[cfg_attr(
    any(target_vendor = "apple", target_os = "android", target_arch = "wasm32"),
    allow(unused_variables)
)]
pub(crate) fn request_attention(window: &Window, attention: Option<Attention>) {
    // winit cannot cancel a request on macOS.
    #[cfg(target_os = "macos")]
    apple::dock::request_attention(attention);
    #[cfg(not(any(target_vendor = "apple", target_os = "android", target_arch = "wasm32")))]
    window.request_user_attention(attention.map(|attention| match attention {
        Attention::Informational => winit::window::UserAttentionType::Informational,
        Attention::Critical => winit::window::UserAttentionType::Critical,
    }));
}

/// Gives the process the application's identity where windows do not carry it (Windows).
#[cfg_attr(not(windows), allow(unused_variables))]
pub(crate) fn set_app_id(id: &str) {
    #[cfg(windows)]
    windows::set_app_id(id);
}

/// Shows `text` as the application badge, on its icon or on the taskbar buttons of `targets`,
/// drawn in `ink` on `fill` where FUI draws it (Windows); `None` removes it.
#[cfg_attr(not(windows), allow(unused_variables))]
pub(crate) fn set_badge<'a>(
    targets: impl Iterator<Item = &'a Window>,
    text: Option<&str>,
    fill: Color,
    ink: Color,
) {
    #[cfg(target_os = "macos")]
    apple::dock::set_badge(text);
    #[cfg(windows)]
    windows::badge::set(
        targets,
        text.map(|text| windows::badge::Badge {
            text: text.to_owned(),
            fill,
            ink,
        }),
    );
}

/// Prepares a new window to show the application badge.
#[cfg_attr(not(windows), allow(unused_variables))]
pub(crate) fn attach_badge(window: &Window) {
    #[cfg(windows)]
    windows::badge::attach(window);
}

/// Calls `quit` when the user quits the application rather than closing a window: the Quit menu
/// item, Command + Q or the Dock; and `reopen` when the user opens the running application again,
/// such as from the Dock (macOS). Elsewhere quitting closes the windows.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
pub(crate) fn handle_app_events(
    quit: impl Fn() + Send + Sync + 'static,
    reopen: impl Fn() + Send + Sync + 'static,
) {
    #[cfg(target_os = "macos")]
    apple::handle_app_events(quit, reopen);
}
