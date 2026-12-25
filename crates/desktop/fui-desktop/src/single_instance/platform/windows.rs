//! Windows: a named pipe is both the instance's name and its door. Only its first instance can
//! be made, so the process that makes it is the instance, and the system takes the name back when
//! the process ends, however it ends. Later launches open it and hand over their message.
//!
//! All I/O on the pipe is overlapped, and every wait is also a wait for the endpoint to close or
//! for a deadline, after which the call is cancelled and finished before the wait returns. So
//! dropping the endpoint never waits for a client, and a client never leaves a thread behind. The
//! pipe has many instances: one waits for the next launch while others take a message, so
//! launches that arrive together do not wait for each other.
//!
//! The pipe has the system's default security: the user's processes and administrators can write
//! to it, and others only read it. An elevated instance's pipe is not written to by a process
//! that is not elevated. It refuses clients on other machines.
//!
//! Scope: this module. Every `unsafe` block has a `// SAFETY:` comment.
#![allow(unsafe_code)] // Win32 calls

use std::fs::OpenOptions;
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::IntoRawHandle;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::FILE_FLAG_OVERLAPPED;
use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

use super::{Claim, Sent};
use crate::Error;
use crate::single_instance::message::{self, ACK, HEADER};
use crate::single_instance::{Shared, name};

mod pipe;

use pipe::{Event, Pipe, create};

/// How long either side waits on the other.
const WAIT: Duration = Duration::from_secs(2);
/// The pipe's buffers, in bytes: a command line fits.
const BUFFER: u32 = 64 * 1024;
/// How many launches are read at once; one more is read by the thread that waits for launches.
const WORKERS: usize = 8;
/// `ERROR_ACCESS_DENIED`, which making the first instance of a pipe that exists gives, and
/// opening one this process may not write to, as an elevated instance's from a normal launch.
/// `ERROR_PIPE_BUSY` is what opening one all of whose instances are busy gives.
const DENIED: i32 = 5;
const BUSY: i32 = 231;
/// `ERROR_IO_PENDING`: the call goes on, and the event of its `OVERLAPPED` is set when it ends.
const PENDING: i32 = 997;
/// `ERROR_PIPE_CONNECTED`: the client came between the pipe's making and the call to wait for it.
const CONNECTED: i32 = 535;
/// `ERROR_OPERATION_ABORTED`: what a call that was cancelled ends with.
const ABORTED: i32 = 995;

/// What this process keeps while it is the instance.
#[derive(Debug)]
pub(crate) struct Endpoint {
    /// Set to close the endpoint, which every wait of the thread also waits for.
    stop: Arc<Event>,
    thread: Option<JoinHandle<()>>,
}

pub(crate) fn claim(id: &str, shared: &Arc<Shared>) -> Result<Claim, Error> {
    let name: Vec<u16> = pipe_name(id).encode_utf16().chain([0]).collect();
    let first = match create(&name, true) {
        Ok(pipe) => pipe,
        Err(error) => {
            return match error.raw_os_error() {
                Some(DENIED | BUSY) => Ok(Claim::Taken),
                _ => Err(unavailable(&error)),
            };
        }
    };
    let stop = Arc::new(Event::new().map_err(|error| unavailable(&error))?);
    let thread = {
        let (shared, stop) = (shared.clone(), stop.clone());
        thread::Builder::new()
            .name("fui-single-instance".into())
            .spawn(move || serve(first, &name, &shared, &stop))
            .map_err(|error| unavailable(&error))?
    };
    Ok(Claim::Held(Endpoint {
        stop,
        thread: Some(thread),
    }))
}

impl Drop for Endpoint {
    fn drop(&mut self) {
        self.stop.set();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Takes what launches hand over until `stop` is set, and returns once every pipe is closed, so
/// that the name is free again.
fn serve(first: Pipe, name: &[u16], shared: &Shared, stop: &Event) {
    let busy = AtomicUsize::new(0);
    let busy = &busy;
    thread::scope(|scope| {
        let mut next = Some(first);
        loop {
            // The next instance is made as soon as the one before has a client, so that the
            // name has one waiting for the launches that follow.
            let made = match next.take() {
                Some(pipe) => Ok(pipe),
                None => create(name, false),
            };
            let pipe = match made {
                Ok(pipe) => pipe,
                // Out of memory or handles: wait for some to come back.
                Err(_) if stop.wait(Duration::from_millis(50)) => return,
                Err(_) => continue,
            };
            if pipe.connect(stop).is_err() || stop.is_set() {
                if stop.is_set() {
                    return;
                }
                stop.wait(Duration::from_millis(50));
                continue;
            }
            if busy.load(Ordering::Acquire) >= WORKERS {
                // Too many at once: this one waits for its turn, and the rest for this thread.
                receive(&pipe, shared, stop);
                continue;
            }
            busy.fetch_add(1, Ordering::AcqRel);
            let spawned = thread::Builder::new()
                .name("fui-single-instance-launch".into())
                .spawn_scoped(scope, move || {
                    receive(&pipe, shared, stop);
                    busy.fetch_sub(1, Ordering::AcqRel);
                });
            if spawned.is_err() {
                // The closure, and with it the pipe, is gone: the launch is let go.
                busy.fetch_sub(1, Ordering::AcqRel);
            }
        }
    });
}

/// Reads one message from the client, queues it and answers. Anything else is let go.
fn receive(pipe: &Pipe, shared: &Shared, stop: &Event) {
    let deadline = Instant::now() + WAIT;
    let mut header = [0; HEADER];
    if pipe.read_exact(&mut header, Some(stop), deadline).is_err() {
        return;
    }
    let Some(len) = message::body_len(&header) else {
        return;
    };
    let mut body = vec![0; len];
    if pipe.read_exact(&mut body, Some(stop), deadline).is_err() {
        return;
    }
    if let Some(activation) = message::decode(&body)
        && !stop.is_set()
    {
        shared.push(activation);
        if pipe.write_all(&[ACK], Some(stop), deadline).is_ok() {
            // The client hangs up once it has read the answer, which closing sooner would drop. One
            // that does not is let go after `WAIT`.
            let _ = pipe.read_exact(&mut [0], Some(stop), Instant::now() + WAIT);
        }
    }
}

pub(crate) fn forward(id: &str, message: &[u8]) -> Result<Sent, Error> {
    let name = pipe_name(id);
    let deadline = Instant::now() + WAIT;
    let pipe = loop {
        // Overlapped, so that the exchange can be given up on without leaving a call behind.
        let opened = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(FILE_FLAG_OVERLAPPED.0)
            .open(&name);
        match opened {
            Ok(file) => match Pipe::own(HANDLE(file.into_raw_handle())) {
                Ok(pipe) => break pipe,
                Err(error) => return Err(unavailable(&error)),
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Sent::Gone),
            // Every instance is busy handing over, or has not yet been followed by another: wait
            // for one to be free.
            Err(error) if error.raw_os_error() == Some(BUSY) => {
                if Instant::now() >= deadline {
                    return Err(Error::Unreachable);
                }
                thread::sleep(Duration::from_millis(10));
            }
            // The instance runs with rights this process lacks: it is there, and cannot be told.
            Err(error) if error.raw_os_error() == Some(DENIED) => return Err(Error::Unreachable),
            Err(error) => return Err(unavailable(&error)),
        }
    };
    // The window the instance brings forward may only come to the front for a process this
    // launch has allowed; this one has the user's last input, and the instance does not.
    let mut server = 0_u32;
    // SAFETY: the handle is the pipe's, and the pointer is to a live `u32`.
    let known = unsafe { GetNamedPipeServerProcessId(pipe.handle, &raw mut server) };
    if known.is_ok() {
        // SAFETY: takes a process id and touches no memory.
        let _ = unsafe { AllowSetForegroundWindow(server) };
    }
    let deadline = Instant::now() + WAIT;
    let mut answer = [0];
    let sent = pipe
        .write_all(message, None, deadline)
        .and_then(|()| pipe.read_exact(&mut answer, None, deadline));
    match sent {
        Ok(()) if answer[0] == ACK => Ok(Sent::Done),
        _ => Err(Error::Unreachable),
    }
}

/// The pipe of `id`: pipes are shared by every user of the machine, so the user is in the name.
fn pipe_name(id: &str) -> String {
    let user = std::env::var_os("USERNAME").unwrap_or_default();
    format!(r"\\.\pipe\{}", name(id, &user))
}

fn unavailable(error: &io::Error) -> Error {
    Error::Unavailable(error.to_string())
}
