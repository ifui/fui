//! 平台输入相关逻辑：快捷键字符映射、修饰键状态、滚轮步长和屏幕布局。

use super::*;

/// Whether keys follow Apple's conventions. A page in a browser follows the machine it runs on.
pub(crate) fn apple_keys() -> bool {
    #[cfg(target_arch = "wasm32")]
    return web::apple();
    #[cfg(not(target_arch = "wasm32"))]
    cfg!(target_vendor = "apple")
}

/// Command exists only on Apple platforms; the Windows key does not count.
pub(crate) fn mods(modifiers: ModifiersState) -> crate::Mods {
    crate::Mods {
        cmd: apple_keys() && modifiers.super_key(),
        ctrl: modifiers.control_key(),
        alt: modifiers.alt_key(),
        shift: modifiers.shift_key(),
    }
}

/// The key a shortcut names: on a layout whose letters are not Latin, such as Cyrillic or Greek,
/// the Latin letter or digit at the key's place on a US layout, so Control + C copies wherever C
/// is. Only with Control or Command, as keys typed alone keep their own character.
pub(crate) fn shortcut_char(c: char, physical: PhysicalKey, command: bool) -> char {
    if c.is_ascii() || !command {
        return c;
    }
    let PhysicalKey::Code(code) = physical else {
        return c;
    };
    match code {
        KeyCode::KeyA => 'a',
        KeyCode::KeyB => 'b',
        KeyCode::KeyC => 'c',
        KeyCode::KeyD => 'd',
        KeyCode::KeyE => 'e',
        KeyCode::KeyF => 'f',
        KeyCode::KeyG => 'g',
        KeyCode::KeyH => 'h',
        KeyCode::KeyI => 'i',
        KeyCode::KeyJ => 'j',
        KeyCode::KeyK => 'k',
        KeyCode::KeyL => 'l',
        KeyCode::KeyM => 'm',
        KeyCode::KeyN => 'n',
        KeyCode::KeyO => 'o',
        KeyCode::KeyP => 'p',
        KeyCode::KeyQ => 'q',
        KeyCode::KeyR => 'r',
        KeyCode::KeyS => 's',
        KeyCode::KeyT => 't',
        KeyCode::KeyU => 'u',
        KeyCode::KeyV => 'v',
        KeyCode::KeyW => 'w',
        KeyCode::KeyX => 'x',
        KeyCode::KeyY => 'y',
        KeyCode::KeyZ => 'z',
        KeyCode::Digit0 => '0',
        KeyCode::Digit1 => '1',
        KeyCode::Digit2 => '2',
        KeyCode::Digit3 => '3',
        KeyCode::Digit4 => '4',
        KeyCode::Digit5 => '5',
        KeyCode::Digit6 => '6',
        KeyCode::Digit7 => '7',
        KeyCode::Digit8 => '8',
        KeyCode::Digit9 => '9',
        _ => c,
    }
}

/// Lowercase key without modifiers (Option + S on macOS types ß but is still S).
#[cfg(not(any(target_os = "ios", target_os = "android", target_arch = "wasm32")))]
pub(crate) fn shortcut_key(event: &winit::event::KeyEvent) -> Option<char> {
    use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
    match event.key_without_modifiers() {
        winit::keyboard::Key::Character(c) => c.chars().next().map(|c| c.to_ascii_lowercase()),
        _ => None,
    }
}

/// Lowercase key; mobile and the browser have no unmodified character, so use the typed one.
#[cfg(any(target_os = "ios", target_os = "android", target_arch = "wasm32"))]
pub(crate) fn shortcut_key(event: &winit::event::KeyEvent) -> Option<char> {
    match &event.logical_key {
        winit::keyboard::Key::Character(c) => c.chars().next().map(|c| c.to_ascii_lowercase()),
        _ => None,
    }
}

/// The surface is destroyed on suspend: release and rebuild the window and renderer.
pub(crate) const SURFACE_LOST_ON_SUSPEND: bool = cfg!(target_os = "android");

/// The first frame can be drawn without waiting for a redraw request.
///
/// Windows sends no `WM_PAINT` to a hidden window, so it must draw before the window is shown.
pub(crate) const DRAW_ON_CREATE: bool = cfg!(any(target_os = "macos", target_os = "windows"));

/// Windows fill the screen and need safe area insets.
pub(crate) const MOBILE: bool = cfg!(any(target_os = "ios", target_os = "android"));

/// The screens `window` can be on, and the bounds of each in physical pixels; none on the web and
/// mobile.
pub(crate) fn monitors(window: &Window) -> (Vec<Monitor>, Vec<Rect>) {
    if MOBILE || cfg!(target_arch = "wasm32") {
        return (Vec::new(), Vec::new());
    }
    // Where the system does not tell, the work area is the whole screen.
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    let x11 = (!linux::is_wayland(window)).then(linux::work_areas).flatten();
    let work_area = |_monitor: &MonitorHandle, _bounds: Rect| -> Option<Rect> {
        #[cfg(windows)]
        return windows::work_area(_monitor);
        #[cfg(target_os = "macos")]
        return apple::work_area(_monitor);
        #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
        return x11.as_ref().and_then(|areas| areas.within(_bounds));
        #[allow(unreachable_code)]
        None
    };
    let (handles, screens) = screens::read(window.available_monitors(), window.primary_monitor());
    let monitors = handles.iter().zip(&screens).map(|(monitor, screen)| {
        let bounds = screen.physical;
        let work = work_area(monitor, bounds).map(|area| area.intersect(bounds));
        let work = work.filter(|area| area.w > 0.0 && area.h > 0.0);
        Monitor {
            bounds: screen.logical,
            work_area: screen.logical_area(work.unwrap_or(bounds)),
            scale: screen.scale,
            primary: screen.primary,
        }
    });
    (
        monitors.collect(),
        screens.iter().map(|s| s.physical).collect(),
    )
}

/// Whether a wheel delta of `x` and `y` lines is whole notches of a mouse wheel, which glide.
/// On Windows and Linux a notch is a whole line, and a precision touchpad or a finer wheel sends
/// parts of one, which scroll as they come. macOS and browsers also count a wheel in parts.
pub(crate) fn wheel_notches(x: f32, y: f32) -> bool {
    let whole = cfg!(any(
        windows,
        all(
            unix,
            not(any(target_vendor = "apple", target_os = "android"))
        )
    ));
    !whole || (x.fract() == 0.0 && y.fract() == 0.0)
}

/// Logical pixels a wheel delta of one scrolls across and down, given the width of a character
/// and the height of a `line` of text, and a `page`. It stands for lines, or characters across:
/// as many as the user sets for a notch on Windows, or a page; the lines macOS and browsers count,
/// already sped up as the wheel turns faster, macOS's as tall as its own scroll views make them;
/// three for a notch elsewhere, as on Windows by default.
pub(crate) fn wheel_step(char: f32, line: f32, page: (f32, f32)) -> (f32, f32) {
    #[cfg(windows)]
    {
        let (across, down) = windows::wheel_scroll();
        (
            across.map_or(page.0, |n| n * char),
            down.map_or(page.1, |n| n * line),
        )
    }
    #[cfg(target_os = "macos")]
    {
        let _ = (char, line, page);
        let line = apple::wheel_line();
        (line, line)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (char, page);
        let lines = if cfg!(any(target_os = "ios", target_arch = "wasm32")) {
            1.0
        } else {
            3.0
        };
        (lines * line, lines * line)
    }
}
