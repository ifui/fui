//! Toasts, queued by the framework and shown at an edge of the window for a while.

mod builder;
mod render;

use std::fmt::Display;
use std::hash::Hash;
use std::ops::Range;
use std::time::Duration;

use super::collapsible::REVEAL;
use super::{IconName, IconSource, Tone, Ui};
use crate::action::{Action, ActionKey};
use crate::id::Id;
use crate::input::{Key, KeySet};
use crate::motion::MotionEffect;
use crate::platform::Instant;
use crate::style::{Edges, Style};
use fui_render::Rect;

const DURATION: Duration = Duration::from_secs(4);
const DURATION_WITH_ACTION: Duration = Duration::from_secs(8);
/// Older toasts wait, with their timers running.
const VISIBLE: usize = 3;
/// Width of a toast in logical pixels at a text scale of 1, unless the window is narrow.
const WIDTH: f32 = 360.0;
/// Below this window width (logical pixels), toasts fill it.
const NARROW: f32 = 480.0;
const MARGIN: f32 = 16.0;
/// How far each older toast shows behind the one in front of it while the stack is closed.
const PEEK: f32 = 10.0;
/// How much narrower each older toast is on each side while the stack is closed.
const INSET: f32 = 12.0;
/// How far from outside its edge a toast comes in.
const ENTER: f32 = 24.0;
/// Size of the close button, and how far it reaches outside the toast's corner.
const CLOSE: f32 = 18.0;
const CLOSE_OUT: f32 = 6.0;

/// Where toasts show in the window, set with [`Ui::set_toast_position`].
///
/// # Examples
///
/// ```
/// # use fui::ToastPosition;
/// # fui::doctest::show(move |ui| {
/// ui.set_toast_position(ToastPosition::TopCenter);
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastPosition {
    /// At the top, on the left.
    TopLeft,
    /// At the top, in the middle.
    TopCenter,
    /// At the top, on the right.
    TopRight,
    /// At the bottom, on the left.
    BottomLeft,
    /// At the bottom, in the middle.
    BottomCenter,
    /// At the bottom, on the right.
    #[default]
    BottomRight,
}

impl ToastPosition {
    fn top(self) -> bool {
        use ToastPosition::*;
        matches!(self, TopLeft | TopCenter | TopRight)
    }
}

#[derive(Debug)]
pub(crate) struct Entry {
    id: Id,
    title: String,
    description: String,
    tone: Tone,
    icon: Option<IconSource>,
    action: Option<(String, ActionKey)>,
    /// `None` stays until closed.
    duration: Option<Duration>,
    /// `None` while paused or without a duration.
    deadline: Option<Instant>,
    /// Time remaining while paused.
    left: Duration,
    closing: bool,
    /// Removed once a closing toast reaches 0.
    opacity: f32,
    /// The action and close buttons, used to tell whether focus is in the toast.
    buttons: [Option<Id>; 2],
    /// Height of the content, once laid out.
    natural: f32,
    /// Where it was last asked to be: distance from the edge, height and inset on each side. A
    /// closing toast fades there.
    place: (f32, f32, f32),
    /// Among the newest three.
    shows: bool,
    /// Its content shows: it is the newest, or the stack is open.
    leads: bool,
}

/// How one toast is drawn this frame.
struct Card {
    /// In the overlay, inside the window's margin.
    rect: Rect,
    opacity: f32,
    /// Opacity of the content.
    content: f32,
}

fn toast_id(key: impl Hash) -> Id {
    Id::ROOT.with(("toast", key))
}

/// A toast being set up, created by [`Ui::toast`] and added to the window when dropped.
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// if ui.button("Save").clicked() {
///     ui.toast("Saved").success();
/// }
/// # });
/// ```
pub struct Toast<'u, 'a> {
    ui: &'u mut Ui<'a>,
    title: Range<u32>,
    description: Option<Range<u32>>,
    tone: Tone,
    icon: Option<IconSource>,
    action: Option<(Range<u32>, ActionKey)>,
    key: Option<Id>,
    duration: Option<Option<Duration>>,
}

impl<'a> Ui<'a> {
    /// Shows a short message at an edge of the window for a few seconds: the bottom right, or
    /// where [`set_toast_position`](Ui::set_toast_position) puts it.
    ///
    /// Call once per event. Reusing the key (by default the text) of a visible toast updates and
    /// restarts it, so a toast declared every frame stays. The newest three show as a stack: the
    /// newest in front, with the edges of the two before it behind. The pointer on the stack, or
    /// focus in it, opens it to show each in full, and pauses the timers. Older ones wait and
    /// come back as those close. A toast shows its close button while the pointer is on it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Copy link").clicked() {
    ///     ui.copy_text("https://example.com");
    ///     ui.toast("Link copied");
    /// }
    /// # });
    /// ```
    pub fn toast(&mut self, text: impl Display) -> Toast<'_, 'a> {
        let title = self.push_text(text);
        Toast {
            ui: self,
            title,
            description: None,
            tone: Tone::Neutral,
            icon: None,
            action: None,
            key: None,
            duration: None,
        }
    }

    /// Sets where toasts show, for the ones showing and those to come. The bottom right by
    /// default.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::ToastPosition;
    /// # fui::doctest::show(move |ui| {
    /// ui.set_toast_position(ToastPosition::TopRight);
    /// ui.toast("Saved");
    /// # });
    /// ```
    pub fn set_toast_position(&mut self, position: ToastPosition) {
        self.ctx.toast_position = position;
    }

    /// Keeps toasts clear of bars the app draws along the edges of the window: each of `insets`
    /// is how far one reaches in from its edge, such as the height of a title bar drawn with
    /// [`Options::decorations`](crate::Options::decorations) off. Toasts keep clear of the safe
    /// area and of an [integrated title bar](crate::Options::integrated_title_bar) on their own.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Edges, ToastPosition};
    /// # fui::doctest::show(move |ui| {
    /// ui.row().w_fill().h(40).drag_window().children(|ui| {
    ///     ui.text("Notes");
    /// });
    /// ui.set_toast_position(ToastPosition::TopCenter);
    /// ui.set_toast_insets(Edges { top: 40.0, ..Edges::default() });
    /// # });
    /// ```
    pub fn set_toast_insets(&mut self, insets: Edges) {
        self.ctx.toast_insets = insets;
    }

    /// Closes the toast with the key `key`, which without [`Toast::key`] is its text.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut done = false;
    /// # fui::doctest::show(move |ui| {
    /// ui.toast("Uploading…").key("upload").persistent();
    /// if done {
    ///     ui.close_toast("upload");
    /// }
    /// # });
    /// ```
    pub fn close_toast(&mut self, key: impl Hash) {
        let id = toast_id(key);
        if let Some(t) = self.ctx.toasts.iter_mut().find(|t| t.id == id) {
            t.closing = true;
        }
    }
}

impl Ui<'_> {}

#[cfg(test)]
mod tests;
