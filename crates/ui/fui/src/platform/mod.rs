//! Platform features winit lacks, behind one interface for the event loop.

#[cfg(target_os = "android")]
pub(crate) mod android;
#[cfg(target_vendor = "apple")]
mod apple;
#[cfg(any(windows, test))]
mod badge_icon;
#[cfg(any(windows, target_os = "macos"))]
pub(crate) mod drops;
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
mod linux;
pub(crate) mod screens;
mod time;
#[cfg(target_arch = "wasm32")]
pub(crate) mod web;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(crate) use windows::set_sizing_frame;
mod appearance;
mod clipboard;
mod input;
mod native;
mod window_ops;

pub(crate) use time::Instant;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use time::local_date;
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
pub(crate) use time::user_id;
#[cfg(target_arch = "wasm32")]
pub(crate) use web::local_date;

// System clipboard text, with newlines unchanged.
#[cfg(target_os = "android")]
use android::{clipboard_text as system_text, set_clipboard_text as set_system_text};
#[cfg(target_vendor = "apple")]
use apple::{clipboard_text as system_text, set_clipboard_text as set_system_text};
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
use linux::{set_text as set_system_text, text as system_text};
#[cfg(target_arch = "wasm32")]
use web::{clipboard_text as system_text, set_clipboard_text as set_system_text};
#[cfg(windows)]
use windows::{set_text as set_system_text, text as system_text};

#[cfg(windows)]
pub(crate) use windows::raise_file_dialog;

/// Prepares the event loop: on Windows, to read the flags of wheel messages.
#[cfg(not(target_os = "android"))]
pub(crate) fn prepare_event_loop<T>(builder: &mut winit::event_loop::EventLoopBuilder<T>) {
    #[cfg(windows)]
    winit::platform::windows::EventLoopBuilderExtWindows::with_msg_hook(
        builder,
        windows::watch_wheel,
    );
    #[cfg(not(windows))]
    let _ = builder;
}

/// Whether the wheel event being handled came with Control held by its own account, as a
/// precision touchpad's pinch does on Windows though the key may not be reported down. Elsewhere
/// the key state tells.
pub(crate) fn wheel_control() -> bool {
    #[cfg(windows)]
    return windows::wheel_control();
    #[cfg(not(windows))]
    false
}

use std::path::PathBuf;
use std::sync::Arc;

use fui_render::{Color, DesktopTextSettings, Rect};
use winit::dpi::LogicalSize;
#[cfg(not(target_os = "macos"))]
use winit::event::KeyEvent;
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};
use winit::monitor::MonitorHandle;
use winit::window::{Window, WindowAttributes, WindowButtons};

use crate::clipboard::ClipboardImage;
use crate::file_dialog::FileDialog;
use crate::input::Input;
use crate::window::{Attention, Monitor};

pub(crate) use appearance::*;
pub(crate) use clipboard::*;
pub(crate) use input::*;
pub(crate) use native::*;
pub(crate) use window_ops::*;

#[cfg(test)]
use clipboard::{unix_newlines, windows_newlines};

#[cfg(test)]
mod tests;
