//! 重叠 I/O 的命名管道与手工重置事件，供单实例的命名管道端点使用。

use super::*;

use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
};
use windows::Win32::System::Threading::{
    CreateEventW, INFINITE, ResetEvent, SetEvent, WaitForMultipleObjects, WaitForSingleObject,
};
use windows::core::PCWSTR;

/// An instance of the pipe `name`, NUL-terminated; the first if `first`, which fails if the pipe
/// exists.
pub(super) fn create(name: &[u16], first: bool) -> io::Result<Pipe> {
    let mut open = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED;
    if first {
        open |= FILE_FLAG_FIRST_PIPE_INSTANCE;
    }
    // SAFETY: `name` is NUL-terminated and outlives the call, and no security attributes are
    // passed, which asks for the default ones.
    let handle = unsafe {
        CreateNamedPipeW(
            PCWSTR(name.as_ptr()),
            open,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_UNLIMITED_INSTANCES,
            BUFFER,
            BUFFER,
            0,
            None,
        )
    };
    if handle.is_invalid() {
        return Err(io::Error::last_os_error());
    }
    Pipe::own(handle)
}

/// A pipe, open until dropped, for overlapped calls: one at a time, each finished before the next.
pub(super) struct Pipe {
    pub(super) handle: HANDLE,
    /// Set by the call in progress when it ends.
    done: Event,
}

// SAFETY: a pipe handle may be used from any thread, and calls on it are made one at a time by
// whoever holds the `Pipe`.
unsafe impl Send for Pipe {}

impl Pipe {
    /// Takes `handle`, which is closed with the pipe, or at once if it cannot be used.
    pub(super) fn own(handle: HANDLE) -> io::Result<Pipe> {
        match Event::new() {
            Ok(done) => Ok(Pipe { handle, done }),
            Err(error) => {
                // SAFETY: `handle` is the caller's, which it gave up.
                let _ = unsafe { CloseHandle(handle) };
                Err(error)
            }
        }
    }

    /// Waits for a client to open the pipe, until `stop` is set.
    pub(super) fn connect(&self, stop: &Event) -> io::Result<()> {
        // SAFETY: the handle is the pipe's, and `run` gives the `OVERLAPPED` of the call.
        match self.run(Some(stop), None, |ov| unsafe {
            ConnectNamedPipe(self.handle, Some(ov))
        }) {
            Ok(_) => Ok(()),
            Err(error) if error.raw_os_error() == Some(CONNECTED) => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// Fills `buf` from the pipe by `deadline`, or until `stop` is set.
    pub(super) fn read_exact(
        &self,
        buf: &mut [u8],
        stop: Option<&Event>,
        deadline: Instant,
    ) -> io::Result<()> {
        let mut done = 0;
        while done < buf.len() {
            let rest = &mut buf[done..];
            // SAFETY: the handle is the pipe's, `rest` stays borrowed until the call ends, which
            // `run` waits for, and `run` gives the `OVERLAPPED` of the call.
            let read = self.run(stop, Some(deadline), |ov| unsafe {
                ReadFile(self.handle, Some(rest), None, Some(ov))
            })?;
            if read == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            done += read as usize;
        }
        Ok(())
    }

    /// Writes all of `buf` to the pipe by `deadline`, or until `stop` is set.
    pub(super) fn write_all(
        &self,
        buf: &[u8],
        stop: Option<&Event>,
        deadline: Instant,
    ) -> io::Result<()> {
        let mut done = 0;
        while done < buf.len() {
            let rest = &buf[done..];
            // SAFETY: as in `read_exact`.
            let written = self.run(stop, Some(deadline), |ov| unsafe {
                WriteFile(self.handle, Some(rest), None, Some(ov))
            })?;
            if written == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            done += written as usize;
        }
        Ok(())
    }

    /// Starts a call with `start`, which is given its `OVERLAPPED`, and waits until it ends, `stop`
    /// is set or `deadline`, if any, passes; then cancels it, and returns only once it has ended, so that
    /// nothing it was given is used later. The bytes it moved.
    fn run(
        &self,
        stop: Option<&Event>,
        deadline: Option<Instant>,
        start: impl FnOnce(*mut OVERLAPPED) -> windows::core::Result<()>,
    ) -> io::Result<u32> {
        let mut overlapped = OVERLAPPED {
            hEvent: self.done.0,
            ..OVERLAPPED::default()
        };
        self.done.reset();
        let pending = match start(&raw mut overlapped) {
            Ok(()) => false,
            Err(error) => match win32(&error) {
                error if error.raw_os_error() == Some(PENDING) => true,
                error => return Err(error),
            },
        };
        let mut cancelled = false;
        if pending {
            let mut events = [self.done.0; 2];
            let count = match stop {
                Some(stop) => {
                    events[1] = stop.0;
                    2
                }
                None => 1,
            };
            let wait = deadline.map_or(INFINITE, |deadline| {
                millis(deadline.saturating_duration_since(Instant::now()))
            });
            // SAFETY: the handles are events that stay open through the call.
            let waited = unsafe { WaitForMultipleObjects(&events[..count], false, wait) };
            if waited != WAIT_OBJECT_0 {
                // SAFETY: the handle is the pipe's, and `overlapped` is that of the call.
                let _ = unsafe { CancelIoEx(self.handle, Some(&raw const overlapped)) };
                cancelled = true;
            }
        }
        let mut moved = 0_u32;
        // SAFETY: the handle is the pipe's, `overlapped` is that of the call, and `moved` is live.
        // Waiting is for the end of a call that has finished, or that was cancelled.
        let result = unsafe {
            GetOverlappedResult(self.handle, &raw const overlapped, &raw mut moved, true)
        };
        match result {
            Ok(()) => Ok(moved),
            Err(error) => {
                let error = win32(&error);
                match cancelled && error.raw_os_error() == Some(ABORTED) {
                    true => Err(io::ErrorKind::TimedOut.into()),
                    false => Err(error),
                }
            }
        }
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        // SAFETY: the pipe's own handle, which no call is using: each ends before `run` returns.
        let _ = unsafe { CloseHandle(self.handle) };
    }
}

/// A manual-reset event, which stays set once it is.
#[derive(Debug)]
pub(super) struct Event(HANDLE);

// SAFETY: an event may be set, reset and waited for from any thread.
unsafe impl Send for Event {}
// SAFETY: as above.
unsafe impl Sync for Event {}

impl Event {
    pub(super) fn new() -> io::Result<Event> {
        // SAFETY: no security attributes and no name are passed.
        let handle = unsafe { CreateEventW(None, true, false, PCWSTR::null()) };
        handle.map(Event).map_err(|error| win32(&error))
    }

    pub(super) fn set(&self) {
        // SAFETY: the handle is this event's, open until it drops.
        let _ = unsafe { SetEvent(self.0) };
    }

    fn reset(&self) {
        // SAFETY: as above.
        let _ = unsafe { ResetEvent(self.0) };
    }

    pub(super) fn is_set(&self) -> bool {
        self.wait(Duration::ZERO)
    }

    /// Waits up to `timeout` for the event to be set; whether it is.
    pub(super) fn wait(&self, timeout: Duration) -> bool {
        // SAFETY: as above.
        unsafe { WaitForSingleObject(self.0, millis(timeout)) == WAIT_OBJECT_0 }
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        // SAFETY: as above.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// `time` in milliseconds, kept short of the value that means forever.
fn millis(time: Duration) -> u32 {
    u32::try_from(time.as_millis()).map_or(u32::MAX - 1, |ms| ms.min(u32::MAX - 1))
}

/// The error of a Win32 call: its code is the error made an `HRESULT`.
fn win32(error: &windows::core::Error) -> io::Error {
    io::Error::from_raw_os_error(error.code().0 & 0xffff)
}
