//! 系统剪贴板（文本与图片）、文件对话框、拖出和对话框父窗口句柄。

use super::*;

/// Clipboard text with `\n` newlines; a pasted `\r` would stay invisible in inputs.
pub(crate) fn clipboard_text() -> Option<String> {
    system_text().map(unix_newlines)
}

/// Writes `\r\n` newlines on Windows.
pub(crate) fn set_clipboard_text(text: &str) {
    if cfg!(windows) {
        set_system_text(&windows_newlines(text));
    } else {
        set_system_text(text);
    }
}

pub(super) fn unix_newlines(text: String) -> String {
    if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text
    }
}

pub(super) fn windows_newlines(text: &str) -> String {
    unix_newlines(text.to_owned()).replace('\n', "\r\n")
}

/// The clipboard's image as PNG, on Windows, Apple platforms and the X11 clipboard.
pub(crate) fn clipboard_image() -> Option<ClipboardImage> {
    #[cfg(windows)]
    let image = windows::image();
    #[cfg(target_vendor = "apple")]
    let image = apple::clipboard_image().and_then(ClipboardImage::from_png);
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    let image = linux::image().and_then(ClipboardImage::from_png);
    #[cfg(any(target_os = "android", target_arch = "wasm32"))]
    let image = None;
    image
}

/// Writes `image` to the clipboard, on Windows, Apple platforms and the X11 clipboard.
#[cfg_attr(
    any(target_os = "android", target_arch = "wasm32"),
    allow(unused_variables)
)]
pub(crate) fn set_clipboard_image(image: &ClipboardImage) {
    #[cfg(windows)]
    windows::set_image(image);
    #[cfg(target_vendor = "apple")]
    apple::set_clipboard_image(image.png());
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    linux::set_image(image.png());
}

/// Receives the chosen paths of a file dialog, empty if cancelled, or `None` if it could not be
/// shown.
pub(crate) type Done = Box<dyn FnOnce(Option<Vec<PathBuf>>) + Send>;

/// What keeps a window the parent of the file dialog it shows, until dropped before the window: the
/// export of a Wayland window.
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
pub(crate) type DialogParent = Option<linux::Exported>;
#[cfg(not(all(unix, not(any(target_vendor = "apple", target_os = "android")))))]
pub(crate) type DialogParent = ();

/// Starts dragging `out` from `window`, from `at` in logical pixels of the window, to other
/// programs, and calls `done` when the drag ends: before this returns where the system runs it to
/// its end (Windows), later where it hands it back (macOS). Returns `false`, without calling
/// `done`, where it cannot start one.
#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn drag_out(
    window: &Arc<Window>,
    out: &crate::drag_out::DragOut,
    image: Option<&crate::drag_out::DragImage>,
    at: (f32, f32),
    done: Box<dyn FnOnce(crate::drag_out::DragEnd)>,
) -> bool {
    #[cfg(windows)]
    {
        let _ = (window, at);
        done(windows::drag_out(out, image));
        true
    }
    #[cfg(target_os = "macos")]
    apple::drag_out(window, out, image, at, done)
}

/// Shows a file dialog without blocking. Unsupported platforms report `None` at once.
#[cfg_attr(
    not(any(
        windows,
        all(unix, not(any(target_vendor = "apple", target_os = "android")))
    )),
    allow(unused_variables)
)]
pub(crate) fn show_file_dialog(window: &Window, dialog: FileDialog, done: Done) -> DialogParent {
    #[cfg(target_os = "macos")]
    apple::show_file_dialog(dialog, done);
    #[cfg(windows)]
    windows::show_file_dialog(window, dialog, done);
    #[cfg(any(target_os = "ios", target_os = "android", target_arch = "wasm32"))]
    done(None);
    #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
    {
        linux::show_file_dialog(window, dialog, done)
    }
}
