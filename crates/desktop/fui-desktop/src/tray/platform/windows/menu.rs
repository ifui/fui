//! 把托盘菜单转换为 Win32 弹出菜单。

use super::*;

use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, HMENU, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING,
};
use windows::core::PCWSTR;

use crate::tray::menu::Entry;

/// The menu as a Win32 popup menu, whose commands are numbered from 1 in the order of `ids`. A
/// menu with nothing in it has no popup.
pub(super) fn popup(menu: &TrayMenu) -> Option<Popup> {
    fn fill(menu: &TrayMenu, handle: HMENU, ids: &mut Vec<String>) {
        for entry in menu.entries() {
            // SAFETY: `handle` is a menu made here; the text is null-terminated and copied.
            unsafe {
                match entry {
                    Entry::Separator => {
                        let _ = AppendMenuW(handle, MF_SEPARATOR, 0, PCWSTR::null());
                    }
                    Entry::Item(item) => {
                        ids.push(item.id.clone());
                        let mut flags = MF_STRING;
                        if item.disabled {
                            flags |= MF_GRAYED;
                        }
                        if item.checked == Some(true) {
                            flags |= MF_CHECKED;
                        }
                        let text = wide(&item.label);
                        let _ = AppendMenuW(handle, flags, ids.len(), PCWSTR(text.as_ptr()));
                    }
                    Entry::Submenu { label, menu } => {
                        if let Ok(sub) = CreatePopupMenu() {
                            fill(menu, sub, ids);
                            let text = wide(label);
                            let _ = AppendMenuW(
                                handle,
                                MF_POPUP | MF_STRING,
                                sub.0 as usize,
                                PCWSTR(text.as_ptr()),
                            );
                        }
                    }
                }
            }
        }
    }
    if menu.entries().is_empty() {
        return None;
    }
    // SAFETY: makes a menu, which `Popup` owns, with its submenus, until it is destroyed.
    let handle = unsafe { CreatePopupMenu() }.ok()?;
    let mut ids = Vec::new();
    fill(menu, handle, &mut ids);
    Some(Popup { handle, ids })
}

/// `text` as a null-terminated UTF-16 label, in which `&` would mark a key, so it is doubled.
fn wide(text: &str) -> Vec<u16> {
    text.replace('&', "&&").encode_utf16().chain(Some(0)).collect()
}
