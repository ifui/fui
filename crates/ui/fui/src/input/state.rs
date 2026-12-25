//! 逐帧输入状态：指针、滚轮、键盘、文本与输入法事件，以及焦点切换时的输入暂存。

use super::keys::Key;
use super::{KeySet, Pinch, Shortcut};

/// The input of one frame. Cleared at the end of the frame.
///
/// # Examples
///
/// ```
/// use fui::{Context, Key, Theme};
///
/// let mut ctx = Context::new(Theme::light());
/// ctx.input.pointer = Some((120.0, 40.0));
/// ctx.input.scroll = -24.0;
/// ctx.input.text.push_str("hello");
/// ctx.input.push_key(Key::Enter);
/// ```
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct Input {
    /// Pointer position in logical pixels, `None` outside the window.
    pub pointer: Option<(f32, f32)>,
    /// Primary button pressed.
    pub pressed: bool,
    /// Primary button released.
    pub released: bool,
    /// Primary button held.
    pub down: bool,
    /// Secondary button pressed.
    pub secondary: bool,
    /// Middle button pressed.
    pub middle_pressed: bool,
    /// Middle button released.
    pub middle_released: bool,
    /// Middle button held.
    pub middle_down: bool,
    /// The Back button of a mouse or a keyboard pressed.
    pub back: bool,
    /// The Forward button of a mouse or a keyboard pressed.
    pub forward: bool,
    /// The press was cancelled (a touch became a drag). Its release is not a click.
    pub cancel: bool,
    /// Vertical scroll in logical pixels, positive downwards.
    pub scroll: f32,
    /// Horizontal scroll in logical pixels, positive rightwards.
    pub scroll_x: f32,
    /// The scroll comes from the notches of a mouse wheel, whole lines at a time, and eases over
    /// a moment instead of jumping. Scrolls from a trackpad or another precise device do not.
    pub scroll_notches: bool,
    /// A trackpad gesture began this frame: a finger touched it, where the platform tells. The
    /// scroll that follows starts in the innermost area that can move, and keeps to it. Without
    /// it, a pause between scrolls starts a gesture.
    pub scroll_began: bool,
    /// A trackpad gesture or its momentum ended this frame, where the platform tells. Momentum
    /// that starts just after still belongs to its gesture; the next direct gesture starts afresh.
    pub scroll_ended: bool,
    /// When the first scroll of this frame arrived, `None` for the frame time. A wheel's glide
    /// starts from it, not from when the frame reads it.
    pub scroll_at: Option<crate::platform::Instant>,
    /// A pinch of two fingers on a touch screen or a macOS or Windows trackpad this frame, about a
    /// point in logical pixels from the window's top left. Widgets read it with
    /// [`Ui::pinch_on`](crate::Ui::pinch_on), which also takes Command (Control outside Apple
    /// platforms) with the wheel as a pinch.
    pub pinch: Option<Pinch>,
    /// The scroll is a finger drag. Content keeps scrolling after release.
    pub touch_scroll: bool,
    /// The pointer is a touch, which does not hover: a long press sets
    /// [`secondary`](Input::secondary), or selects a word.
    pub touch: bool,
    /// Editing keys pressed.
    pub keys: Vec<Key>,
    /// Shift held, which extends the selection.
    pub shift: bool,
    /// Command (macOS) or Control held, which toggles rows in a multiple selection.
    pub command: bool,
    /// Key presses, including those also in `keys` and `text`.
    pub shortcuts: Vec<Shortcut>,
    /// Typed or committed text.
    pub text: String,
    /// Composing text of the input method.
    pub preedit: String,
    /// Input method cursor, a byte range in `preedit`: empty for a caret, otherwise the segment
    /// being converted. `None` is the end.
    pub preedit_cursor: Option<(usize, usize)>,
    /// Files dropped onto the window.
    pub dropped: Vec<std::path::PathBuf>,
    /// Files are being dragged over the window.
    pub file_hover: bool,
    /// Text, such as a selection or a link, dropped onto the window from another program.
    pub dropped_text: Option<String>,
    /// Text is being dragged over the window.
    pub text_hover: bool,
    /// How a drag out of the window to another program ended, from
    /// [`FrameOutput::drag_out`](crate::FrameOutput::drag_out).
    pub drag_ended: Option<crate::DragEnd>,
    /// The [`FrameOutput::file_dialog`](crate::FrameOutput::file_dialog) id and chosen paths of a
    /// closed file dialog. The paths are empty if it was cancelled.
    pub file_dialog: Option<(crate::Id, Vec<std::path::PathBuf>)>,
    /// The [`FrameOutput::file_dialog`](crate::FrameOutput::file_dialog) id of a file dialog the
    /// system could not show, or that failed.
    pub file_dialog_unavailable: Option<crate::Id>,
    /// Frame time, `None` for now. Fix it in tests for reproducible transitions.
    pub time: Option<crate::platform::Instant>,
    /// The wheel came with Control held by its own account, as a Windows touchpad pinch does.
    pub(crate) wheel_control: bool,
    /// The keys added with [`push_key`](Input::push_key), each with the length `text` had then.
    key_text: Vec<(Key, usize)>,
    /// Text and keys held back for a later pass, as in `text` and `key_text`.
    held_text: String,
    held_keys: Vec<(Key, usize)>,
    /// The current keyboard input held while a programmatic focus request is validated.
    held_focus: HeldFocusInput,
}

#[derive(Debug, Default)]
struct HeldFocusInput {
    text: String,
    keys: Vec<Key>,
    paste: bool,
    phase: FocusInputPhase,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum FocusInputPhase {
    #[default]
    Ready,
    Held,
    Replaying,
    Spent,
}

impl FocusInputPhase {
    fn for_widget<T>(self, live: T, held: T) -> T {
        if self == Self::Replaying { held } else { live }
    }
}

impl Input {
    /// Adds an editing key pressed after the text typed so far.
    ///
    /// Keys and text apply in the order they arrived: Backspace and then `x` replace the
    /// character before the caret, and text typed after Tab goes to the next widget. Text that
    /// follows a key is taken in a later pass of the frame, once the key has taken effect. A key
    /// pushed onto [`keys`](Input::keys) directly comes after the text typed before the first
    /// key added with this method.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Key, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.input.push_key(Key::Backspace);
    /// ctx.input.text.push('x');
    /// assert_eq!(ctx.input.keys, [Key::Backspace]);
    /// ```
    pub fn push_key(&mut self, key: Key) {
        self.keys.push(key);
        self.key_text.push((key, self.text.len()));
    }

    /// Adds a key pressed with the modifier keys held, as a window delivers it: the shortcut
    /// itself, the editing key it stands for, as Command or Control with Z stands for
    /// [`Key::Undo`], and the space the Space key types.
    ///
    /// Other text is not added: what a character key types, or what a shortcut that pastes puts
    /// in, comes in [`text`](Input::text). Shift and the command key held past the press are
    /// [`shift`](Input::shift) and [`command`](Input::command).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Key, Shortcut, Theme};
    ///
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.input.push_shortcut(Shortcut::command('z'));
    /// assert_eq!(ctx.input.shortcuts, [Shortcut::command('z')]);
    /// assert_eq!(ctx.input.keys, [Key::Undo]);
    /// ```
    pub fn push_shortcut(&mut self, shortcut: Shortcut) {
        self.shortcuts.push(shortcut);
        if shortcut.pastes() {
            return;
        }
        if let Some(key) = shortcut.editing() {
            self.push_key(key);
            if key == Key::Space {
                self.text.push(' ');
            }
        }
    }

    /// Holds back what arrived after the first key that later input has to follow: a key with
    /// text after it, or Tab with anything after it. Space is not one, as its text comes with it.
    pub(crate) fn hold_later(&mut self) {
        let (text, recorded) = (&self.text, &self.key_text);
        let split = recorded.iter().enumerate().position(|(n, &(key, at))| {
            if key == Key::Space {
                return false;
            }
            let later = &recorded[n + 1..];
            let next = (later.iter().find(|&&(k, _)| k != Key::Space)).map_or(text.len(), |k| k.1);
            next > at || (key == Key::Tab && (!later.is_empty() || at < text.len()))
        });
        let Some(n) = split else {
            return;
        };
        let at = self.key_text[n].1;
        let later = &self.key_text[n + 1..];
        // The held keys are the last of `keys` that match them; keys pushed directly stay.
        let mut end = self.keys.len();
        for &(key, _) in later.iter().rev() {
            if let Some(i) = self.keys[..end].iter().rposition(|&k| k == key) {
                self.keys.remove(i);
                end = i;
            }
        }
        self.held_keys.extend(later.iter().map(|&(key, from)| (key, from - at)));
        self.key_text.truncate(n + 1);
        self.held_text.push_str(&self.text[at..]);
        self.text.truncate(at);
    }

    /// Holds the current keyboard input (but not the shortcut that asked for focus). It is
    /// restored before input that was already held for a later action such as Tab.
    pub(crate) fn hold_for_focus(&mut self, claimed: KeySet) -> bool {
        if self.held_focus.phase != FocusInputPhase::Ready {
            return false;
        }
        let paste = self.shortcuts.iter().any(|shortcut| shortcut.pastes());
        let has_text = !self.text.is_empty() || paste;
        // Do not replay input that an earlier widget in this build already took.
        if (!has_text && self.keys.is_empty())
            || (has_text && claimed.claims_text())
            || self.keys.iter().any(|&key| claimed.contains(key))
        {
            return false;
        }
        std::mem::swap(&mut self.text, &mut self.held_focus.text);
        std::mem::swap(&mut self.keys, &mut self.held_focus.keys);
        self.key_text.clear();
        self.shortcuts.retain(|shortcut| !shortcut.pastes());
        self.held_focus.paste = paste;
        self.held_focus.phase = FocusInputPhase::Held;
        true
    }

    pub(crate) fn has_held(&self) -> bool {
        self.has_held_focus() || !self.held_text.is_empty() || !self.held_keys.is_empty()
    }

    pub(crate) fn has_held_focus(&self) -> bool {
        self.held_focus.phase == FocusInputPhase::Held
    }

    // Focus replay is delivered only to the keyboard handler, not to the app's event stream.
    pub(crate) fn widget_keys(&self) -> &[Key] {
        self.held_focus.phase.for_widget(&self.keys, &self.held_focus.keys)
    }

    pub(crate) fn widget_keys_mut(&mut self) -> &mut Vec<Key> {
        self.held_focus.phase.for_widget(&mut self.keys, &mut self.held_focus.keys)
    }

    pub(crate) fn widget_text(&self) -> &str {
        self.held_focus.phase.for_widget(&self.text, &self.held_focus.text)
    }

    pub(crate) fn widget_text_mut(&mut self) -> &mut String {
        self.held_focus.phase.for_widget(&mut self.text, &mut self.held_focus.text)
    }

    pub(crate) fn widget_pasted(&self) -> bool {
        if self.held_focus.phase == FocusInputPhase::Replaying {
            self.held_focus.paste
        } else {
            self.shortcuts.iter().any(|shortcut| shortcut.pastes())
        }
    }

    pub(crate) fn keyboard_origin(&self) -> bool {
        !self.shortcuts.is_empty()
            || !self.keys.is_empty()
            || !self.held_focus.keys.is_empty()
            || self.held_focus.paste
    }

    /// Restores the input held back by [`hold_later`](Self::hold_later), after
    /// [`end_frame`](Self::end_frame). Returns whether there was any.
    pub(crate) fn release_held(&mut self) -> bool {
        if self.has_held_focus() {
            self.held_focus.phase = FocusInputPhase::Replaying;
            return true;
        }
        if self.held_text.is_empty() && self.held_keys.is_empty() {
            return false;
        }
        std::mem::swap(&mut self.text, &mut self.held_text);
        std::mem::swap(&mut self.key_text, &mut self.held_keys);
        self.keys.extend(self.key_text.iter().map(|&(key, _)| key));
        true
    }

    /// Clears per-frame events. Keeps the pointer position, held state and preedit.
    pub(crate) fn end_frame(&mut self) {
        if self.held_focus.phase == FocusInputPhase::Replaying {
            self.held_focus.phase = FocusInputPhase::Spent;
            self.held_focus.text.clear();
            self.held_focus.keys.clear();
            self.held_focus.paste = false;
        }
        (self.pressed, self.released, self.cancel) = (false, false, false);
        self.secondary = false;
        (self.middle_pressed, self.middle_released) = (false, false);
        (self.back, self.forward) = (false, false);
        (self.scroll, self.scroll_x, self.touch_scroll) = (0.0, 0.0, false);
        (
            self.scroll_notches,
            self.scroll_began,
            self.scroll_ended,
            self.scroll_at,
        ) = (false, false, false, None);
        (self.pinch, self.wheel_control) = (None, false);
        self.keys.clear();
        self.key_text.clear();
        self.dropped.clear();
        self.dropped_text = None;
        (self.file_dialog, self.file_dialog_unavailable) = (None, None);
        self.drag_ended = None;
        self.shortcuts.clear();
        self.text.clear();
    }

    /// Resets the focus hold for the next frame, unless validation is still pending.
    pub(crate) fn finish_frame(&mut self) {
        self.end_frame();
        if !self.has_held_focus() {
            self.held_focus.phase = FocusInputPhase::Ready;
            self.release_held();
        }
    }
}

impl Input {
    /// Adds a pinch by `factor` about `center` to this frame's.
    pub(crate) fn pinch_by(&mut self, factor: f32, center: (f32, f32)) {
        if !(factor.is_finite() && factor > 0.0) {
            return;
        }
        let factor = self.pinch.map_or(1.0, |p| p.factor) * factor;
        self.pinch = Some(Pinch { factor, center });
    }
}
