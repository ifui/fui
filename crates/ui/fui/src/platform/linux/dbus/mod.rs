//! A connection to the D-Bus session bus, with messages encoded and decoded here: the desktop
//! portal's settings and file chooser need only a few calls and signals, too few for a library.
//!
//! 模块装配：本文件保留连接与认证（会话总线地址解析）、`hello`/`add_match` 与消息头解析；值编码在 `wire`，值解码在 `body`。

mod body;
mod wire;

pub(super) use body::{Body, Value};
pub(super) use wire::{Writer, call, strings};

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// The bus itself.
pub(super) const BUS: &str = "org.freedesktop.DBus";
pub(super) const BUS_PATH: &str = "/org/freedesktop/DBus";

/// Read and write timeout while connecting and authenticating.
const HANDSHAKE: Duration = Duration::from_secs(2);
/// Limit for a message's header fields and body: the longest array the specification allows, far
/// above the paths of a large selection of files.
const MAX_PART: usize = 64 << 20;

/// Connects to the session bus and authenticates; `None` without one.
pub(super) fn connect() -> Option<UnixStream> {
    let uid = crate::platform::user_id();
    let address = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_default();
    let mut bus = match socket_of(&address) {
        Some(Socket::Path(path)) => UnixStream::connect(path).ok()?,
        Some(Socket::Abstract(name)) => connect_abstract(&name)?,
        // systemd's default address.
        None => UnixStream::connect(format!("/run/user/{uid}/bus")).ok()?,
    };
    bus.set_read_timeout(Some(HANDSHAKE)).ok()?;
    bus.set_write_timeout(Some(HANDSHAKE)).ok()?;
    // Auth: a zero byte, then the decimal user id in hex.
    let id: String = uid.to_string().bytes().map(|b| format!("{b:02x}")).collect();
    bus.write_all(format!("\0AUTH EXTERNAL {id}\r\n").as_bytes()).ok()?;
    let mut reply = Vec::new();
    let mut byte = [0];
    while !reply.ends_with(b"\r\n") && reply.len() < 256 {
        bus.read_exact(&mut byte).ok()?;
        reply.push(byte[0]);
    }
    if !reply.starts_with(b"OK") {
        return None;
    }
    bus.write_all(b"BEGIN\r\n").ok()?;
    Some(bus)
}

#[derive(Debug, PartialEq, Eq)]
enum Socket {
    Path(String),
    /// Abstract namespace name (Linux only).
    Abstract(String),
}

/// First Unix socket in a `DBUS_SESSION_BUS_ADDRESS`: `;`-separated `unix:key=value,...`.
fn socket_of(address: &str) -> Option<Socket> {
    address.split(';').find_map(|entry| {
        let options = entry.strip_prefix("unix:")?;
        options.split(',').find_map(|option| {
            let (key, value) = option.split_once('=')?;
            match key {
                "path" => Some(Socket::Path(lossy(unescape(value)))),
                "abstract" => Some(Socket::Abstract(lossy(unescape(value)))),
                _ => None,
            }
        })
    })
}

/// Decodes `%XX` escapes, as in bus addresses and file URIs.
pub(super) fn unescape(value: &str) -> Vec<u8> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok());
        match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
            Some(byte) if bytes[i] == b'%' => {
                out.push(byte);
                i += 3;
            }
            _ => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    out
}

fn lossy(bytes: Vec<u8>) -> String {
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(target_os = "linux")]
fn connect_abstract(name: &str) -> Option<UnixStream> {
    use std::os::linux::net::SocketAddrExt;
    let address = std::os::unix::net::SocketAddr::from_abstract_name(name).ok()?;
    UnixStream::connect_addr(&address).ok()
}

/// No abstract namespace on other Unix.
#[cfg(not(target_os = "linux"))]
fn connect_abstract(_: &str) -> Option<UnixStream> {
    None
}

/// Sends `Hello`, as the bus requires first, and waits for the unique name it gives this
/// connection.
pub(super) fn hello(bus: &mut UnixStream) -> Option<String> {
    let hello = call(1, BUS, BUS_PATH, BUS, "Hello", "", Writer::default());
    bus.write_all(&hello).ok()?;
    loop {
        let message = Message::read(bus)?;
        if message.reply_to == Some(1) {
            let name = Body::new(&message.body, message.big).string();
            return name.filter(|_| message.kind == Kind::Return).map(str::to_owned);
        }
    }
}

/// Asks the bus for the signals that match `rule`.
pub(super) fn add_match(bus: &mut impl Write, serial: u32, rule: &str) -> Option<()> {
    let add = call(
        serial,
        BUS,
        BUS_PATH,
        BUS,
        "AddMatch",
        "s",
        strings(&[rule]),
    );
    bus.write_all(&add).ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Return,
    Error,
    Signal,
    Other,
}

/// The parts of a received message used here.
#[derive(Debug)]
pub(super) struct Message {
    pub(super) kind: Kind,
    pub(super) big: bool,
    /// Serial of the call this replies to.
    pub(super) reply_to: Option<u32>,
    /// The object a signal comes from, and its name.
    pub(super) path: Option<String>,
    pub(super) member: Option<String>,
    /// The unique name of the connection that sent it.
    pub(super) sender: Option<String>,
    pub(super) body: Vec<u8>,
}

impl Message {
    /// `None` on disconnect, bad format or a part over [`MAX_PART`].
    pub(super) fn read(bus: &mut impl Read) -> Option<Message> {
        let mut fixed = [0; 16];
        bus.read_exact(&mut fixed).ok()?;
        let big = match fixed[0] {
            b'l' => false,
            b'B' => true,
            _ => return None,
        };
        let word = |at: usize| {
            let bytes = [fixed[at], fixed[at + 1], fixed[at + 2], fixed[at + 3]];
            if big {
                u32::from_be_bytes(bytes)
            } else {
                u32::from_le_bytes(bytes)
            }
        };
        let (body_length, fields_length) = (word(4) as usize, word(12) as usize);
        if body_length > MAX_PART || fields_length > MAX_PART {
            return None;
        }
        // Fields are padded to 8; the 16-byte fixed header keeps alignment unchanged.
        let mut fields = vec![0; fields_length.next_multiple_of(8)];
        bus.read_exact(&mut fields).ok()?;
        let mut body = vec![0; body_length];
        bus.read_exact(&mut body).ok()?;
        let kind = match fixed[1] {
            2 => Kind::Return,
            3 => Kind::Error,
            4 => Kind::Signal,
            _ => Kind::Other,
        };
        let mut message = Message {
            kind,
            big,
            reply_to: None,
            path: None,
            member: None,
            sender: None,
            body,
        };
        message.fields(&fields[..fields_length])?;
        Some(message)
    }

    /// Reads the header fields used here: the path (1), the member (3), the reply serial (5) and
    /// the sender (7).
    fn fields(&mut self, fields: &[u8]) -> Option<()> {
        let mut reader = Body::new(fields, self.big);
        while reader.at < fields.len() {
            reader.align(8);
            let code = reader.byte()?;
            let kind = reader.signature()?;
            match (code, kind) {
                (5, "u") => self.reply_to = Some(reader.u32()?),
                (1, "o") => self.path = Some(reader.string()?.to_owned()),
                (3, "s") => self.member = Some(reader.string()?.to_owned()),
                (7, "s") => self.sender = Some(reader.string()?.to_owned()),
                _ => reader.skip(kind)?,
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests;
