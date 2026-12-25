//! 上下文共享状态：编辑记录、主题作用域、输入法目标、滚动流、变更文本与焦点请求。

use super::*;

/// Maximum build passes per frame.
pub(super) const MAX_PASSES: u32 = 4;

/// A multiline input's lines, what they were wrapped from, and the frame it was last seen.
pub(crate) type KeptLines = (Wrapped, Vec<(usize, usize)>, u64);

/// An input's caret, where it is drawn, the column a run of vertical moves keeps, and the frame
/// last used.
pub(crate) struct Caret {
    pub(crate) cursor: Cursor,
    /// The caret's rectangle in window logical pixels.
    pub(crate) rect: Rect,
    /// The caret a vertical move left, and the column it keeps in logical pixels; `None` after any
    /// other move or edit.
    pub(crate) goal: Option<(Cursor, f32)>,
    pub(crate) seen: u64,
}

/// Nodes built under a scoped theme.
pub(crate) struct ThemeScope {
    pub(crate) nodes: std::ops::Range<u32>,
    pub(crate) theme: Theme,
    pub(crate) ink: Ink,
}

/// The focused widget that takes input method text. The candidate window opens at `caret`, relative
/// to the content box of `node`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ImeTarget {
    pub(crate) id: Id,
    pub(crate) node: u32,
    pub(crate) caret: Rect,
}

/// The focused text input whose caret blinks, and when its shown half began.
#[derive(Clone, Copy)]
pub(super) struct Blink {
    pub(super) id: Id,
    /// From the start of the half it shows in.
    pub(super) since: Instant,
}

/// How long a focused text input's caret shows, and then how long it hides.
pub(super) const BLINK: Duration = Duration::from_millis(530);

/// Momentum that starts this soon after a finger lifts from a trackpad goes on with its gesture.
pub(crate) const MOMENTUM_HANDOFF: Duration = Duration::from_millis(50);

/// A trackpad gesture whose phases the platform reports: it keeps to the area it began in, down
/// and across, through the momentum that follows the fingers lifting.
#[derive(Clone, Copy, Default)]
pub(super) struct ScrollFlow {
    /// The area the gesture owns on each axis (down, across).
    pub(super) owner: [Option<Id>; 2],
    /// A direct gesture is in progress, or its momentum may still follow.
    pub(super) active: bool,
    /// When the platform last reported the gesture ended; momentum may begin briefly after.
    pub(super) ended: Option<Instant>,
    /// The vertical wheel of the gesture scrolls a horizontal area.
    pub(super) swapped: bool,
}

/// Text the app shows on its window or icon, such as the title: kept, so that setting the same
/// text again, as every frame may, neither allocates nor reaches the system.
#[derive(Debug, Default)]
pub(crate) struct Shown {
    text: Option<String>,
    changed: bool,
}

impl Shown {
    pub(crate) fn set(&mut self, text: impl std::fmt::Display) {
        if !self.text.as_deref().is_some_and(|shown| writes(&text, shown)) {
            self.text = Some(text.to_string());
            self.changed = true;
        }
    }

    pub(crate) fn clear(&mut self) {
        self.changed |= self.text.take().is_some();
    }

    /// The text, if it changed since the last call: `Some(None)` once cleared.
    pub(super) fn take_change(&mut self) -> Option<Option<String>> {
        std::mem::take(&mut self.changed).then(|| self.text.clone())
    }
}

/// Whether `text` writes exactly `shown`, compared as it is written.
fn writes(text: impl std::fmt::Display, shown: &str) -> bool {
    struct Rest<'a>(&'a str);
    impl std::fmt::Write for Rest<'_> {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            self.0 = self.0.strip_prefix(s).ok_or(std::fmt::Error)?;
            Ok(())
        }
    }
    let mut rest = Rest(shown);
    std::fmt::write(&mut rest, format_args!("{text}")).is_ok() && rest.0.is_empty()
}

#[derive(Clone, Copy)]
pub(super) struct FocusRequest {
    pub(super) id: Id,
    pub(super) keyboard: bool,
}

pub(crate) struct DialogState {
    pub(crate) seen: u64,
    /// The click count of the press that opened it: a later click of that double click lands
    /// on the scrim and leaves it open, as `dialog_open` tells.
    pub(crate) clicks: u32,
    /// Keyboard origin while entry focus is still available for this opening.
    pub(crate) opening: Option<bool>,
    /// The previous focus, captured once when the dialog is first declared.
    pub(crate) restore: Option<(Option<Id>, bool)>,
}

pub(crate) struct DialogFocus {
    pub(crate) dialog: Id,
    pub(crate) target: Id,
    pub(crate) scrim: u32,
    pub(crate) panel: u32,
    pub(crate) keyboard: bool,
}
