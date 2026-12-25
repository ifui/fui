//! 延迟求值的翻译消息与参数：可在当前语言下格式化，支持数字、文本与复数。

use super::*;

/// A message to display: what [`t!`](crate::t) returns. It looks the text up when displayed,
/// in the current language, so widgets show it without an intermediate `String`.
pub struct Message<'a> {
    id: &'a str,
    args: Option<FluentArgs<'a>>,
}

/// The value of a message argument: a number, which also selects plural forms, or text.
pub struct Arg<'a>(FluentValue<'a>);

macro_rules! numbers {
    ($($n:ty),*) => {$(
        impl From<$n> for Arg<'_> {
            fn from(n: $n) -> Self {
                Arg(FluentValue::from(n))
            }
        }
    )*};
}
numbers!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);

impl<'a> From<&'a str> for Arg<'a> {
    fn from(text: &'a str) -> Self {
        Arg(FluentValue::from(text))
    }
}

impl<'a> From<&'a String> for Arg<'a> {
    fn from(text: &'a String) -> Self {
        Arg(FluentValue::from(text.as_str()))
    }
}

impl From<String> for Arg<'_> {
    fn from(text: String) -> Self {
        Arg(FluentValue::from(text))
    }
}

impl<'a> Message<'a> {
    /// The message `id`; `"message.attribute"` selects an attribute.
    pub fn new(id: &'a str) -> Message<'a> {
        Message { id, args: None }
    }

    /// Adds the argument `$name`.
    pub fn arg(mut self, name: &'a str, value: impl Into<Arg<'a>>) -> Message<'a> {
        self.args.get_or_insert_with(FluentArgs::new).set(name, value.into().0);
        self
    }
}

impl fmt::Display for Message<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let catalog = CATALOG.read().unwrap_or_else(PoisonError::into_inner);
        let Some(catalog) = catalog.as_ref() else {
            return f.write_str(self.id);
        };
        let (name, attribute) = match self.id.split_once('.') {
            Some((name, attribute)) => (name, Some(attribute)),
            None => (self.id, None),
        };
        let current = CURRENT.load(Ordering::Relaxed);
        // The current language, then the source language.
        for language in [current, 0].map(|i| catalog.languages.get(i)) {
            let Some(bundle) = language.map(|l| &l.bundle) else {
                continue;
            };
            let Some(message) = bundle.get_message(name) else {
                continue;
            };
            let pattern = match attribute {
                Some(attribute) => message.get_attribute(attribute).map(|a| a.value()),
                None => message.value(),
            };
            if let Some(pattern) = pattern {
                // Errors, such as a missing argument, leave a placeholder in the text.
                let mut errors = Vec::new();
                return bundle.write_pattern(f, pattern, self.args.as_ref(), &mut errors);
            }
        }
        f.write_str(self.id)
    }
}

impl fmt::Debug for Message<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Message").field("id", &self.id).finish_non_exhaustive()
    }
}
