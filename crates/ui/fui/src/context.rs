//! Interface state and the frame pipeline. Reused buffers keep a settled interface allocation-free.

mod after_layout;
mod anchors;
mod animate;
mod building;
mod damage;
mod focus;
mod frame_cycle;
mod glide;
mod images;
mod init;
mod labels;
mod pointer;
mod runtime;
mod settings;
mod snap;
mod text;
pub(crate) mod touch;

pub(crate) use text::EditCommand;

pub(crate) use settings::zoom_within;

mod frame_output;
mod profile;
mod scroll_state;
mod state;
mod support;
mod transition;

pub use frame_output::FrameOutput;
use scroll_state::END_SLACK;
pub(crate) use scroll_state::ScrollState;
pub use state::Context;
use support::{BLINK, Blink, FocusRequest, MAX_PASSES, ScrollFlow, Shown};
pub(crate) use support::{
    Caret, DialogFocus, DialogState, ImeTarget, KeptLines, MOMENTUM_HANDOFF, ThemeScope,
};
pub(crate) use transition::{Transition, across, exact_scale, scroll_px};

use crate::platform::Instant;
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use fui_render::{Color, Rect, Renderer, TextAntialias};

use crate::access::{Access, AccessRequest};
use crate::action::{ActionKey, Keymap};
use crate::app::{App, Appearance, Options, TextScale, Waker};
use crate::edit::{Cursor, History};
use crate::element::{Cmd, Content, ReplayPath};
use crate::file_dialog::FileDialog;
use crate::id::{Id, IdMap, IdSet};
use crate::inertia::Inertia;
use crate::input::{CursorIcon, Input, Key, KeySet};
use crate::inspect::{FOCUS_LOG, FocusChange, FocusVia, FrameTiming, TIMINGS};
use crate::layout::{NONE, Place, Transform, Tree};
use crate::locale::Locale;
use crate::motion::{Easing, Motion, MotionEffect, Spring, SpringValue};
use crate::offscreen::Offscreen;
use crate::paint::{Ink, Pixels, clip_pixels, paint};
use crate::style::{Align, Style};
use crate::theme::Theme;
use crate::ui::Ui;
use crate::ui::list::ListRows;
use crate::ui::text_input::{Followed, TextRequest};
use crate::ui::tree::TreeLine;
use crate::window::{Attention, Window};
use crate::wrap::Wrapped;

#[cfg(test)]
mod tests;
