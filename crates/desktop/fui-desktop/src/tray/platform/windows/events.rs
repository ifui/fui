//! 隐藏窗口的消息过程：通知图标事件、菜单命令与任务栏重建。

use super::*;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{NIM_DELETE, NIM_MODIFY, Shell_NotifyIconW};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DestroyIcon, DestroyMenu, DestroyWindow, EndMenu, GWLP_USERDATA,
    GetWindowLongPtrW, PostMessageW, PostQuitMessage, SetForegroundWindow, SetWindowLongPtrW,
    TPM_BOTTOMALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenuEx, WM_CONTEXTMENU, WM_DESTROY,
    WM_NCCREATE, WM_NULL,
};

/// What the window does with its messages.
pub(super) extern "system" fn procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        // SAFETY: the creation parameter of this window is the pointer `create` passed.
        unsafe {
            let create = lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*create).lpCreateParams as isize);
        }
    }
    // SAFETY: the user data is the box `create` made, or 0 before the first message, which a
    // null pointer stands for; the box is freed in `WM_DESTROY`, after which no message comes.
    let window = unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Window).as_mut() };
    let Some(window) = window else {
        // SAFETY: the default handling of a message of this window.
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    };
    match message {
        NOTIFY => notified(hwnd, window, wparam, lparam),
        COMMAND => {
            // SAFETY: the pointer is the `Box` that `send` made and posted, taken once.
            let command = *unsafe { Box::from_raw(lparam.0 as *mut Command) };
            if window.open {
                // The open menu is the one in use, and a closed window cannot be waited on.
                if matches!(command, Command::Stop) {
                    // SAFETY: closes the menu that this thread has open.
                    let _ = unsafe { EndMenu() };
                }
                window.waiting.push(command);
            } else {
                command_received(hwnd, window, command);
            }
        }
        WM_DESTROY => {
            let data = notify_data(hwnd, window);
            // SAFETY: the icon is this window's, and nothing uses the handles after this.
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &data);
                let _ = DestroyIcon(window.icon);
                if let Some(menu) = window.menu.take() {
                    let _ = DestroyMenu(menu.handle);
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(std::ptr::from_mut(window)));
                PostQuitMessage(0);
            }
        }
        _ if message == window.taskbar_created => {
            // The taskbar was made again, and has none of the icons: add it again, with the size
            // the new taskbar asks for.
            window.added = false;
            // SAFETY: the old icon is this window's, and is replaced at once.
            unsafe {
                let _ = DestroyIcon(window.icon);
            }
            window.icon = make_icon(&window.source);
            let _ = add(hwnd, window);
        }
        _ => {
            // SAFETY: the default handling of a message of this window.
            return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
        }
    }
    LRESULT(0)
}

fn notified(hwnd: HWND, window: &mut Window, wparam: WPARAM, lparam: LPARAM) {
    let event = (lparam.0 & 0xffff) as u32;
    if event == NIN_SELECT || event == NIN_KEYSELECT {
        window.inbox.push(TrayEvent::Clicked);
    } else if event == WM_CONTEXTMENU {
        // The point of the icon is in the word of `wparam`, as signed 16-bit numbers.
        let x = i32::from((wparam.0 & 0xffff) as u16 as i16);
        let y = i32::from(((wparam.0 >> 16) & 0xffff) as u16 as i16);
        if window.open {
            return;
        }
        if let Some(menu) = window.menu.take() {
            window.open = true;
            // SAFETY: the menu is this window's, and taken out of it, so that nothing but this
            // call has it while it is open. The window must be in front for the menu to close when
            // the user clicks elsewhere, and a message after it makes the next menu open and stay
            // open.
            let picked = unsafe {
                let _ = SetForegroundWindow(hwnd);
                let picked = TrackPopupMenuEx(
                    menu.handle,
                    (TPM_BOTTOMALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD).0,
                    x,
                    y,
                    hwnd,
                    None,
                );
                let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
                picked
            };
            let id = usize::try_from(picked.0).ok().and_then(|n| menu.ids.get(n.checked_sub(1)?));
            if let Some(id) = id {
                window.inbox.push(TrayEvent::Menu(id.clone()));
            }
            window.open = false;
            // A menu asked for while this one was open is the one to keep.
            let waiting = std::mem::take(&mut window.waiting);
            if waiting.iter().any(|command| matches!(command, Command::Menu(_))) {
                // SAFETY: the menu is this window's, and is closed.
                let _ = unsafe { DestroyMenu(menu.handle) };
            } else {
                window.menu = Some(menu);
            }
            for command in waiting {
                command_received(hwnd, window, command);
            }
        }
    }
}

fn command_received(hwnd: HWND, window: &mut Window, command: Command) {
    match command {
        Command::Icon(icon) => {
            // SAFETY: the old icon is this window's, and is replaced before it is drawn again.
            unsafe {
                let _ = DestroyIcon(window.icon);
            }
            window.icon = make_icon(&icon);
            window.source = icon;
            modify(hwnd, window);
        }
        Command::Tooltip(tip) => {
            window.tip = tip;
            modify(hwnd, window);
        }
        Command::Menu(menu) => {
            if let Some(old) = window.menu.take() {
                // SAFETY: the menu is this window's, and is not open: while one is open, the
                // commands wait, and the open menu is not in `window.menu`.
                unsafe {
                    let _ = DestroyMenu(old.handle);
                }
            }
            window.menu = popup(&menu);
        }
        Command::Stop => {
            // SAFETY: the window is ours; `WM_DESTROY` takes the icon off and frees the data.
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
        }
    }
}

fn modify(hwnd: HWND, window: &Window) {
    if window.added {
        let data = notify_data(hwnd, window);
        // SAFETY: `data` is a live `NOTIFYICONDATAW` of this window.
        let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
    }
}
