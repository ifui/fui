//! 数值过渡与滚动像素辅助：缓动插值、精确缩放判断、横向滚动区域 id 与整像素偏移。

use crate::id::Id;
use crate::motion::Easing;
use crate::paint::round_half_up;

/// A value easing towards its target. Each change of target starts a new transition from where
/// the value is shown, so both directions start fast and settle slowly, and a reversal halfway
/// carries on from where it was.
#[derive(Clone, Copy)]
pub(crate) struct Transition {
    /// Where the current transition started.
    pub(super) from: f32,
    pub(super) to: f32,
    /// Through the current transition, 0 to 1, before easing.
    pub(super) progress: f32,
    pub(super) shown: f32,
}

impl Transition {
    pub(super) fn at(value: f32) -> Transition {
        Transition {
            from: value,
            to: value,
            progress: 1.0,
            shown: value,
        }
    }

    /// Moves `dt` seconds towards `target` and returns the value to show. A transition across
    /// the whole range, 0 to 1, takes `motion` seconds; a shorter one takes less.
    pub(crate) fn step(&mut self, target: f32, dt: f32, motion: f32) -> f32 {
        self.step_with(target, dt, motion, Easing::EaseOut)
    }

    /// Like [`Self::step`], following `easing`.
    pub(crate) fn step_with(&mut self, target: f32, dt: f32, motion: f32, easing: Easing) -> f32 {
        if target != self.to {
            (self.from, self.to, self.progress) = (self.shown, target, 0.0);
        }
        let length = motion * (self.to - self.from).abs();
        self.progress = match length > 0.0 {
            true => (self.progress + dt / length).min(1.0),
            false => 1.0,
        };
        let eased = easing.at(self.progress);
        self.shown = match self.progress >= 1.0 {
            true => self.to,
            false => self.from + (self.to - self.from) * eased,
        };
        self.shown
    }
}

/// Whether logical pixels at `scale` map to physical ones without rounding error, as at powers
/// of two.
pub(crate) fn exact_scale(scale: f32) -> bool {
    scale > 0.0 && scale == 2f32.powi(scale.log2().round() as i32)
}

/// The horizontal state of a scroll area that scrolls both ways; its own id holds the vertical.
pub(crate) fn across(id: Id) -> Id {
    id.with("across")
}

/// The scroll offset to draw, in whole physical pixels: scrolled content then moves by whole
/// pixels, and they can be copied rather than drawn again; see [`Tree::drawn`].
pub(crate) fn scroll_px(offset: f32, scale: f32) -> i32 {
    round_half_up(offset * scale) as i32
}
