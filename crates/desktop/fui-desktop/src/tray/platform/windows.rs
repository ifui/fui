//! Windows: an icon in the notification area, by `Shell_NotifyIconW` with the version 4 messages,
//! which also tell of a choice made with the keyboard.
//!
//! The area sends its messages to a window, so the icon has a hidden one, on a thread of its own
//! with the message loop that reads them: the application's loop is not the one to ask, and a
//! menu that is open does not hold it up. That window is a plain one, not a message-only window,
//! since only a plain window is told that the taskbar was made again, as when Explorer restarts,
//! which loses the icon and has it added again.
//!
//! Scope: this module. Every `unsafe` block has a `// SAFETY:` comment.
#![allow(unsafe_code)] // Win32 calls

use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Once};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use fui::Bitmap;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::StationsAndDesktops::{
    GetProcessWindowStation, GetUserObjectInformationW, UOI_FLAGS, USEROBJECTFLAGS,
};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_SETVERSION, NIN_SELECT,
    NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CW_USEDEFAULT, ChangeWindowMessageFilterEx, CreateWindowExW, DestroyWindow, DispatchMessageW,
    FindWindowW, GetMessageW, HICON, HMENU, MSG, MSGFLT_ALLOW, PostMessageW, RegisterClassW,
    RegisterWindowMessageW, TranslateMessage, WM_APP, WNDCLASSW, WS_EX_TOOLWINDOW, WS_OVERLAPPED,
};
use windows::core::{PCWSTR, w};

use crate::mailbox::Mailbox;
use crate::{Error, TrayEvent, TrayMenu};

mod events;
mod icon;
mod menu;

use events::procedure;
use icon::make_icon;
use menu::popup;

/// `NIN_KEYSELECT`: the icon was chosen with the keyboard, which is `NIN_SELECT` with `NINF_KEY`.
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;
/// `WSF_VISIBLE`: the window station of the process is the one the user sees.
const WSF_VISIBLE: u32 = 1;
/// The message the area sends the window, whose low word is what the user did.
const NOTIFY: u32 = WM_APP;
/// The message that carries a `Box<Command>` to the window.
const COMMAND: u32 = WM_APP + 1;
/// The window of the taskbar, which there is none of until Explorer has made it.
const TASKBAR: PCWSTR = w!("Shell_TrayWnd");
const CLASS: PCWSTR = w!("FuiTrayWindow");
/// A tip holds 128 UTF-16 units, the last of them the terminator.
const TIP_LEN: usize = 128;
/// How long a caller waits for the thread to make the icon.
const WAIT: Duration = Duration::from_secs(10);

/// What the window is asked to do, by a message that carries a pointer to it.
enum Command {
    Icon(Bitmap),
    Tooltip(String),
    Menu(TrayMenu),
    Stop,
}

/// What the window keeps, behind its `GWLP_USERDATA`.
struct Window {
    inbox: Arc<Mailbox<TrayEvent>>,
    /// The message that the taskbar was made again.
    taskbar_created: u32,
    /// The icon as given, to be made again at the size of a new taskbar.
    source: Bitmap,
    icon: HICON,
    tip: String,
    menu: Option<Popup>,
    added: bool,
    /// Whether the menu is open, which runs a loop of its own that hands this window the messages
    /// that are not its.
    open: bool,
    /// What was asked while the menu was open, done once it is closed.
    waiting: Vec<Command>,
}

/// A menu made for `TrackPopupMenuEx`, and what each of its commands is.
struct Popup {
    handle: HMENU,
    ids: Vec<String>,
}

#[derive(Debug)]
pub(crate) struct Backend {
    window: isize,
    thread: Option<JoinHandle<()>>,
}

impl Backend {
    pub(crate) fn new(
        inbox: &Arc<Mailbox<TrayEvent>>,
        _app_id: &str,
        icon: &Bitmap,
    ) -> Result<Backend, Error> {
        if !interactive() {
            return Err(Error::Unavailable(
                "the process has no interactive desktop, so no notification area".into(),
            ));
        }
        let (ready, made) = mpsc::channel();
        let (inbox, icon) = (inbox.clone(), icon.clone());
        let thread = thread::Builder::new()
            .name("fui-tray".into())
            .spawn(move || run(inbox, &icon, &ready))
            .map_err(unavailable)?;
        match made.recv_timeout(WAIT) {
            Ok(Ok(window)) => Ok(Backend {
                window,
                thread: Some(thread),
            }),
            Ok(Err(error)) => {
                let _ = thread.join();
                Err(error)
            }
            Err(error) => Err(unavailable(error)),
        }
    }

    pub(crate) fn set_icon(&self, icon: &Bitmap) {
        self.send(Command::Icon(icon.clone()));
    }

    pub(crate) fn set_tooltip(&self, tooltip: &str) {
        self.send(Command::Tooltip(tooltip.to_owned()));
    }

    pub(crate) fn set_menu(&self, menu: &TrayMenu) {
        self.send(Command::Menu(menu.clone()));
    }

    fn send(&self, command: Command) {
        let command = Box::into_raw(Box::new(command));
        // SAFETY: posts a message carrying `command`, which the window takes back with
        // `Box::from_raw`; if the post fails, nobody has it and it is taken back here.
        let posted = unsafe {
            PostMessageW(
                Some(HWND(self.window as *mut _)),
                COMMAND,
                WPARAM(0),
                LPARAM(command as isize),
            )
        };
        if posted.is_err() {
            // SAFETY: the message did not go, so `command` is still ours.
            drop(unsafe { Box::from_raw(command) });
        }
    }
}

impl Drop for Backend {
    fn drop(&mut self) {
        self.send(Command::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Makes the window and the icon, tells `ready` how that went, and reads the window's messages
/// until it is told to stop.
fn run(inbox: Arc<Mailbox<TrayEvent>>, icon: &Bitmap, ready: &Sender<Result<isize, Error>>) {
    let window = match create(inbox, icon) {
        Ok(window) => window,
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    let _ = ready.send(Ok(window.0 as isize));
    let mut message = MSG::default();
    // SAFETY: `message` is a live `MSG`; the call is 0 on `WM_QUIT` and -1 on failure.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        // SAFETY: a message that `GetMessageW` filled in.
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

fn create(inbox: Arc<Mailbox<TrayEvent>>, icon: &Bitmap) -> Result<HWND, Error> {
    static CLASS_MADE: Once = Once::new();
    // SAFETY: a null name asks for the module of this process.
    let instance = unsafe { GetModuleHandleW(None) }.map_err(unavailable)?;
    CLASS_MADE.call_once(|| {
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: instance.into(),
            lpszClassName: CLASS,
            ..WNDCLASSW::default()
        };
        // SAFETY: `class` is a live `WNDCLASSW` whose name lives for the program.
        unsafe { RegisterClassW(&class) };
    });
    let window = Box::new(Window {
        inbox,
        // SAFETY: a static, null-terminated name.
        taskbar_created: unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) },
        source: icon.clone(),
        icon: make_icon(icon),
        tip: String::new(),
        menu: None,
        added: false,
        open: false,
        waiting: Vec::new(),
    });
    let pointer = Box::into_raw(window);
    // SAFETY: the class is ours, and the pointer reaches `procedure` as the creation parameter,
    // which keeps it in the window's user data until the window is destroyed. A plain window, not
    // a message-only one, which would not hear that the taskbar was made again.
    let handle = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            CLASS,
            w!(""),
            WS_OVERLAPPED,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            Some(pointer.cast()),
        )
    };
    let hwnd = match handle {
        Ok(hwnd) => hwnd,
        Err(error) => {
            // SAFETY: the window was not made, so nothing else has the pointer.
            drop(unsafe { Box::from_raw(pointer) });
            return Err(unavailable(error));
        }
    };
    // A process that runs elevated is told of the taskbar only if it lets that message through.
    // SAFETY: the window is ours, and the message is one the system registered.
    unsafe {
        let _ = ChangeWindowMessageFilterEx(hwnd, (*pointer).taskbar_created, MSGFLT_ALLOW, None);
    }
    // SAFETY: the window is ours, and its data is the box made above.
    let window = unsafe { &mut *pointer };
    if let Err(error) = add(hwnd, window) {
        // SAFETY: the window is ours; destroying it frees its data.
        let _ = unsafe { DestroyWindow(hwnd) };
        return Err(error);
    }
    Ok(hwnd)
}

/// Puts the icon in the area. With no taskbar yet, as when Explorer has not started, that is left
/// to the message that it was made, and it is no failure.
fn add(hwnd: HWND, window: &mut Window) -> Result<(), Error> {
    let mut data = notify_data(hwnd, window);
    // SAFETY: `data` is a live `NOTIFYICONDATAW` of this window.
    if unsafe { Shell_NotifyIconW(NIM_ADD, &data) }.as_bool() {
        data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        // SAFETY: as above.
        let _ = unsafe { Shell_NotifyIconW(NIM_SETVERSION, &data) };
        window.added = true;
        return Ok(());
    }
    // SAFETY: a static, null-terminated class name.
    let taskbar = unsafe { FindWindowW(TASKBAR, PCWSTR::null()) };
    if taskbar.is_ok() {
        Err(Error::Unavailable(
            "the notification area refused the icon".into(),
        ))
    } else {
        Ok(())
    }
}

fn notify_data(hwnd: HWND, window: &Window) -> NOTIFYICONDATAW {
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP,
        uCallbackMessage: NOTIFY,
        hIcon: window.icon,
        ..NOTIFYICONDATAW::default()
    };
    for (to, unit) in data.szTip.iter_mut().zip(window.tip.encode_utf16().take(TIP_LEN - 1)) {
        *to = unit;
    }
    data
}

/// Whether the process runs on a desktop the user sees, not in a service or a remote shell, which
/// the notification area does not reach.
fn interactive() -> bool {
    let mut flags = USEROBJECTFLAGS::default();
    // SAFETY: the station is the process's own, and `flags` is a live `USEROBJECTFLAGS` of the size
    // given, which the call fills in.
    unsafe {
        let Ok(station) = GetProcessWindowStation() else {
            return false;
        };
        GetUserObjectInformationW(
            HANDLE(station.0),
            UOI_FLAGS,
            Some(std::ptr::from_mut(&mut flags).cast()),
            std::mem::size_of::<USEROBJECTFLAGS>() as u32,
            None,
        )
        .is_ok()
            && flags.dwFlags & WSF_VISIBLE != 0
    }
}

fn unavailable(error: impl std::fmt::Display) -> Error {
    Error::Unavailable(error.to_string())
}
