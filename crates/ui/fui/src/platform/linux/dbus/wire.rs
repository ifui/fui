//! D-Bus 值编码：按对齐规则写出基本类型、字符串/签名、数组、结构体与字典项，并组装方法调用消息。

/// D-Bus values being written, little endian, aligned from the start of what is written: a
/// message body, which starts aligned in its message.
#[derive(Default)]
pub(crate) struct Writer(Vec<u8>);

impl Writer {
    /// Pads to a multiple of `to`.
    fn align(&mut self, to: usize) {
        while !self.0.len().is_multiple_of(to) {
            self.0.push(0);
        }
    }

    pub(crate) fn u32(&mut self, value: u32) {
        self.align(4);
        self.0.extend(value.to_le_bytes());
    }

    pub(crate) fn bool(&mut self, value: bool) {
        self.u32(u32::from(value));
    }

    /// String or object path: length, bytes, NUL.
    pub(crate) fn string(&mut self, text: &str) {
        self.u32(text.len() as u32);
        self.0.extend(text.as_bytes());
        self.0.push(0);
    }

    /// Signature: one-byte length, bytes, NUL.
    pub(crate) fn signature(&mut self, signature: &str) {
        self.0.push(signature.len() as u8);
        self.0.extend(signature.as_bytes());
        self.0.push(0);
    }

    /// An array of bytes, `ay`.
    pub(crate) fn bytes(&mut self, bytes: &[u8]) {
        self.u32(bytes.len() as u32);
        self.0.extend(bytes);
    }

    /// An array whose elements, aligned to `alignment`, `elements` writes.
    pub(crate) fn array(&mut self, alignment: usize, elements: impl FnOnce(&mut Writer)) {
        self.u32(0);
        let at = self.0.len();
        self.align(alignment);
        let start = self.0.len();
        elements(self);
        let length = (self.0.len() - start) as u32;
        self.0[at - 4..at].copy_from_slice(&length.to_le_bytes());
    }

    /// A struct or dictionary entry, which `fields` writes.
    pub(crate) fn structure(&mut self, fields: impl FnOnce(&mut Writer)) {
        self.align(8);
        fields(self);
    }

    /// An entry of a dictionary of strings to variants, `{sv}`, whose value of type `signature`
    /// `value` writes.
    pub(crate) fn entry(&mut self, key: &str, signature: &str, value: impl FnOnce(&mut Writer)) {
        self.structure(|w| {
            w.string(key);
            w.signature(signature);
            value(w);
        });
    }

    /// A header field: code, type, value.
    fn field(&mut self, code: u8, kind: &str, value: &str) {
        self.align(8);
        self.0.push(code);
        self.signature(kind);
        if kind == "g" {
            self.signature(value);
        } else {
            self.string(value);
        }
    }
}

/// A method call `member` of `interface` on the object `path` of `destination`, with the body
/// `body` of type `signature`.
pub(crate) fn call(
    serial: u32,
    destination: &str,
    path: &str,
    interface: &str,
    member: &str,
    signature: &str,
    body: Writer,
) -> Vec<u8> {
    let mut message = Writer::default();
    // Little endian, method call, no flags, protocol 1.
    message.0.extend([b'l', 1, 0, 1]);
    message.u32(body.0.len() as u32);
    message.u32(serial);
    // Header field array: reserve the length, fill it in later.
    message.u32(0);
    let start = message.0.len();
    message.field(1, "o", path);
    message.field(2, "s", interface);
    message.field(3, "s", member);
    message.field(6, "s", destination);
    if !signature.is_empty() {
        message.field(8, "g", signature);
    }
    let length = (message.0.len() - start) as u32;
    message.0[start - 4..start].copy_from_slice(&length.to_le_bytes());
    message.align(8);
    message.0.extend(body.0);
    message.0
}

/// A body of strings.
pub(crate) fn strings(strings: &[&str]) -> Writer {
    let mut body = Writer::default();
    for string in strings {
        body.string(string);
    }
    body
}
