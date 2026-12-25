//! 声明式动画、弹簧、淡入淡出与尺寸过渡。

use super::*;

/// 动画过渡与弹簧的缓存：当前状态与最近使用的帧号。
#[derive(Default)]
pub(super) struct Animations {
    /// 过渡状态及最近使用帧。
    pub(super) transitions: IdMap<(Id, u8), (Transition, u64)>,
    /// 弹簧状态及最近使用帧。
    pub(super) springs: IdMap<Id, (SpringValue, u64)>,
}

impl Context {
    /// Eases a transition (0–1) toward `target` for control feedback; a new widget starts there.
    pub(crate) fn animate(&mut self, id: Id, slot: u8, target: f32) -> f32 {
        self.animate_slower(id, slot, target, 1.0)
    }

    /// Like [`Self::animate`], taking `factor` times the theme's motion.
    pub(crate) fn animate_slower(&mut self, id: Id, slot: u8, target: f32, factor: f32) -> f32 {
        self.animate_slower_effect(id, slot, target, factor, MotionEffect::Feedback)
    }

    /// Like [`Self::animate_slower`], following the theme's preference for `effect`.
    pub(crate) fn animate_slower_effect(
        &mut self,
        id: Id,
        slot: u8,
        target: f32,
        factor: f32,
        effect: MotionEffect,
    ) -> f32 {
        let motion = Motion::new(self.theme.motion * factor);
        self.animate_effect(id, slot, target, motion, effect)
    }

    /// Like [`Self::animate`], with its own duration and curve; off with the theme's motion.
    pub(crate) fn animate_with(&mut self, id: Id, slot: u8, target: f32, motion: Motion) -> f32 {
        let seconds = if self.theme.motion > 0.0 {
            motion.seconds
        } else {
            0.0
        };
        self.animate_seconds(id, slot, target, seconds, motion.easing)
    }

    /// Like [`Self::animate_with`], following the theme's preference for `effect`.
    pub(crate) fn animate_effect(
        &mut self,
        id: Id,
        slot: u8,
        target: f32,
        motion: Motion,
        effect: MotionEffect,
    ) -> f32 {
        let seconds = if self.theme.motion_enabled(effect) {
            motion.seconds
        } else {
            0.0
        };
        self.animate_seconds(id, slot, target, seconds, motion.easing)
    }

    /// Eases a transition (0–1) toward `target` over `seconds` across the whole range.
    pub(super) fn animate_seconds(
        &mut self,
        id: Id,
        slot: u8,
        target: f32,
        seconds: f32,
        easing: Easing,
    ) -> f32 {
        let frame = self.frames;
        let entry =
            (self.motion.transitions.entry((id, slot))).or_insert((Transition::at(target), frame));
        entry.1 = frame;
        // A transition set off by this frame's input in a later pass starts as if in the first,
        // in step with those that started there: one section closing as another opens.
        let starts = entry.0.to != target;
        let dt = if starts { self.frame_dt } else { self.dt };
        let shown = entry.0.step_with(target, dt, seconds, easing);
        if shown != target {
            self.repaint = true;
        }
        shown
    }

    /// Moves a keyed value toward `target` under `spring`, keeping its velocity across target
    /// changes. A new key starts at `target`. With motion off or a spring that does not settle,
    /// it snaps to `target` and stops asking for frames.
    pub(crate) fn spring_with(&mut self, id: Id, target: f32, spring: Spring) -> f32 {
        let frame = self.frames;
        let entry = self.motion.springs.entry(id).or_insert((SpringValue::at(target), frame));
        entry.1 = frame;
        let settled = if self.theme.motion > 0.0 && spring.settles() {
            entry.0.step(target, self.dt, spring)
        } else {
            entry.0.snap(target);
            true
        };
        if !settled {
            self.repaint = true;
        }
        entry.0.value
    }

    /// Places a keyed spring at `value`, at rest; its next move starts from there.
    pub(crate) fn snap_spring(&mut self, id: Id, value: f32) {
        self.motion.springs.insert(id, (SpringValue::at(value), self.frames));
    }

    /// Puts the length of [`Self::animate_length`] at `value` at once, from where it next eases:
    /// where an item the pointer carried is let go.
    pub(crate) fn hold_length(&mut self, id: Id, slot: u8, value: f32) {
        self.motion.transitions.insert((id, slot), (Transition::at(value), self.frames));
    }

    /// Eases a length in logical pixels toward `target` for control feedback over `factor` times
    /// the theme's motion, however far that is; a new widget starts there.
    pub(crate) fn animate_length(&mut self, id: Id, slot: u8, target: f32, factor: f32) -> f32 {
        self.animate_length_effect(id, slot, target, factor, MotionEffect::Feedback)
    }

    /// Like [`Self::animate_length`], following the theme's preference for `effect`.
    pub(crate) fn animate_length_effect(
        &mut self,
        id: Id,
        slot: u8,
        target: f32,
        factor: f32,
        effect: MotionEffect,
    ) -> f32 {
        let seconds = if self.theme.motion_enabled(effect) {
            self.theme.motion * factor
        } else {
            0.0
        };
        self.animate_length_seconds(id, slot, target, seconds)
    }

    /// Eases a length in logical pixels toward `target` over `seconds` for the whole way.
    pub(super) fn animate_length_seconds(
        &mut self,
        id: Id,
        slot: u8,
        target: f32,
        seconds: f32,
    ) -> f32 {
        let frame = self.frames;
        let entry =
            (self.motion.transitions.entry((id, slot))).or_insert((Transition::at(target), frame));
        entry.1 = frame;
        let starts = entry.0.to != target;
        let dt = if starts { self.frame_dt } else { self.dt };
        // The whole way in `seconds`.
        let far = (target - if starts { entry.0.shown } else { entry.0.from }).abs();
        let shown = entry.0.step(target, dt, if far > 0.0 { seconds / far } else { 0.0 });
        if shown != target {
            self.repaint = true;
        }
        shown
    }

    /// Eases toward 1 while `on` and back to 0 for control feedback over `factor` times the
    /// theme's motion, keeping nothing for a value at rest at 0.
    pub(crate) fn fade(&mut self, id: Id, slot: u8, on: bool, factor: f32) -> f32 {
        self.fade_effect(id, slot, on, factor, MotionEffect::Feedback)
    }

    /// Like [`Self::fade`], following the theme's preference for `effect`.
    pub(crate) fn fade_effect(
        &mut self,
        id: Id,
        slot: u8,
        on: bool,
        factor: f32,
        effect: MotionEffect,
    ) -> f32 {
        let seconds = if self.theme.motion_enabled(effect) {
            self.theme.motion * factor
        } else {
            0.0
        };
        let easing = if effect == MotionEffect::Popup {
            Easing::EaseInOut
        } else {
            Easing::EaseOut
        };
        self.fade_seconds(id, slot, on, seconds, easing)
    }

    /// Eases toward 1 while `on` and back to 0 over `seconds` across the whole range.
    pub(super) fn fade_seconds(
        &mut self,
        id: Id,
        slot: u8,
        on: bool,
        seconds: f32,
        easing: Easing,
    ) -> f32 {
        if !self.motion.transitions.contains_key(&(id, slot)) {
            if !on {
                return 0.0;
            }
            // From 0, where it was at rest.
            self.motion.transitions.insert((id, slot), (Transition::at(0.0), self.frames));
        }
        let shown = self.animate_seconds(id, slot, if on { 1.0 } else { 0.0 }, seconds, easing);
        if shown <= 0.0 {
            self.motion.transitions.remove(&(id, slot));
        }
        shown
    }
}
