//! D-Bus 值解码：按签名读取数值、字符串、数组与字典条目，跳过未知字段，并解析嵌套变体与签名长度/对齐。

pub(crate) struct Body<'a> {
    bytes: &'a [u8],
    pub(super) at: usize,
    big: bool,
}

impl<'a> Body<'a> {
    pub(crate) fn new(bytes: &'a [u8], big: bool) -> Body<'a> {
        Body { bytes, at: 0, big }
    }

    pub(super) fn align(&mut self, to: usize) {
        self.at = self.at.next_multiple_of(to);
    }

    pub(super) fn byte(&mut self) -> Option<u8> {
        let byte = *self.bytes.get(self.at)?;
        self.at += 1;
        Some(byte)
    }

    pub(crate) fn u32(&mut self) -> Option<u32> {
        self.align(4);
        let bytes: [u8; 4] = self.bytes.get(self.at..self.at + 4)?.try_into().ok()?;
        self.at += 4;
        Some(if self.big {
            u32::from_be_bytes(bytes)
        } else {
            u32::from_le_bytes(bytes)
        })
    }

    /// `length` bytes followed by a NUL.
    fn text(&mut self, length: usize) -> Option<&'a str> {
        let text = self.bytes.get(self.at..self.at.checked_add(length)?)?;
        self.at += length + 1;
        std::str::from_utf8(text).ok()
    }

    fn f64(&mut self) -> Option<f64> {
        self.align(8);
        let bytes: [u8; 8] = self.bytes.get(self.at..self.at + 8)?.try_into().ok()?;
        self.at += 8;
        Some(f64::from_bits(match self.big {
            true => u64::from_be_bytes(bytes),
            false => u64::from_le_bytes(bytes),
        }))
    }

    pub(crate) fn string(&mut self) -> Option<&'a str> {
        let length = self.u32()? as usize;
        self.text(length)
    }

    pub(crate) fn signature(&mut self) -> Option<&'a str> {
        let length = usize::from(self.byte()?);
        self.text(length)
    }

    /// Starts an array of elements aligned to `alignment`; returns where it ends.
    pub(crate) fn array(&mut self, alignment: usize) -> Option<usize> {
        let length = self.u32()? as usize;
        self.align(alignment);
        let end = self.at.checked_add(length).filter(|&end| end <= self.bytes.len())?;
        Some(end)
    }

    /// Whether reading has reached `end`, as from [`Self::array`].
    pub(crate) fn before(&self, end: usize) -> bool {
        self.at < end
    }

    /// Reads a dictionary of strings to variants, `a{sv}`, passing each key and the variant's
    /// signature to `each`, which reads the value or skips it.
    pub(crate) fn entries(
        &mut self,
        mut each: impl FnMut(&mut Self, &'a str, &'a str) -> Option<()>,
    ) -> Option<()> {
        let end = self.array(8)?;
        while self.before(end) {
            self.align(8);
            let key = self.string()?;
            let signature = self.signature()?;
            each(self, key, signature)?;
        }
        Some(())
    }

    /// Skips values of the complete types in `signature`.
    pub(crate) fn skip(&mut self, signature: &str) -> Option<()> {
        self.skip_types(signature.as_bytes(), 0)
    }

    fn skip_types(&mut self, mut signature: &[u8], depth: u8) -> Option<()> {
        // Signatures nest at most 64 deep; variants could nest without end.
        if depth > 64 {
            return None;
        }
        while let Some(&code) = signature.first() {
            let length = complete_type(signature)?;
            match code {
                b'y' => drop(self.byte()?),
                b'n' | b'q' => {
                    self.align(2);
                    self.at += 2;
                }
                b'b' | b'i' | b'u' | b'h' => drop(self.u32()?),
                b'x' | b't' | b'd' => drop(self.f64()?),
                b's' | b'o' => drop(self.string()?),
                b'g' => drop(self.signature()?),
                b'v' => {
                    let inner = self.signature()?;
                    self.skip_types(inner.as_bytes(), depth + 1)?;
                }
                b'a' => self.at = self.array(alignment(signature[1]))?,
                b'(' | b'{' => {
                    self.align(8);
                    self.skip_types(&signature[1..length - 1], depth + 1)?;
                }
                _ => return None,
            }
            signature = &signature[length..];
        }
        (self.at <= self.bytes.len()).then_some(())
    }

    /// A u32, a double or a string in a variant. Variants nest (the portal's `Read` has two);
    /// stops at depth 4.
    pub(crate) fn variant(&mut self, depth: u8) -> Option<Value<'a>> {
        match self.signature()? {
            "u" => self.u32().map(Value::Number),
            "d" => self.f64().map(Value::Real),
            "s" => self.string().map(Value::Text),
            "v" if depth < 4 => self.variant(depth + 1),
            _ => None,
        }
    }
}

/// A setting's value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Value<'a> {
    Number(u32),
    Real(f64),
    Text(&'a str),
}

impl<'a> Value<'a> {
    pub(crate) fn number(self) -> Option<u32> {
        match self {
            Value::Number(number) => Some(number),
            _ => None,
        }
    }

    pub(crate) fn real(self) -> Option<f64> {
        match self {
            Value::Real(real) => Some(real),
            _ => None,
        }
    }

    pub(crate) fn text(self) -> Option<&'a str> {
        match self {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }
}

/// The length of the first complete type in `signature`.
fn complete_type(signature: &[u8]) -> Option<usize> {
    match *signature.first()? {
        b'a' => Some(1 + complete_type(&signature[1..])?),
        open @ (b'(' | b'{') => {
            let close = if open == b'(' { b')' } else { b'}' };
            let mut at = 1;
            while *signature.get(at)? != close {
                at += complete_type(&signature[at..])?;
            }
            Some(at + 1)
        }
        _ => Some(1),
    }
}

/// The alignment of values of the type starting with `code`.
fn alignment(code: u8) -> usize {
    match code {
        b'y' | b'g' | b'v' => 1,
        b'n' | b'q' => 2,
        b'x' | b't' | b'd' | b'(' | b'{' => 8,
        _ => 4,
    }
}
