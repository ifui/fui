//! 过渡时长、曲线与减少动态效果。

use super::*;

/// Records each frame's value of a transition to `target`.
struct Eased {
    motion: Motion,
    target: f32,
    shown: Vec<f32>,
}

impl App for Eased {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let t = ui.animate_with("value", self.target, self.motion);
        self.shown.push(t);
    }
}

/// The values shown from 0 toward 1 in frames 20 ms apart, with `theme`.
fn eased(theme: Theme, motion: Motion, frames: u64) -> (Vec<f32>, bool) {
    let mut harness = themed(
        theme,
        Eased {
            motion,
            target: 0.0,
            shown: Vec::new(),
        },
    );
    harness.app.target = 1.0;
    let mut repaint = false;
    for _ in 0..frames {
        harness.app.shown.clear();
        repaint = harness.advance(Duration::from_millis(20)).repaint;
    }
    (harness.app.shown, repaint)
}

#[test]
fn a_transition_takes_its_own_duration() {
    // The first frame after a still one advances by a 60 Hz frame, the rest by 20 ms each.
    let motion = Motion::new(0.2).linear();
    let (before_end, repaint) = eased(Theme::light(), motion, 10);
    assert!(before_end[0] < 1.0 && repaint, "{before_end:?}");
    let (at_end, repaint) = eased(Theme::light(), motion, 11);
    assert_eq!(at_end, [1.0]);
    assert!(!repaint, "no redraws once it arrives");
}

#[test]
fn a_transition_follows_its_curve() {
    let first = |motion| eased(Theme::light(), motion, 1).0[0];
    let linear = first(Motion::new(0.2).linear());
    assert!(first(Motion::new(0.2).ease_in()) < linear);
    assert!(first(Motion::new(0.2).ease_out()) > linear);
    assert!(first(Motion::new(0.2).cubic_bezier(0.9, 0.0, 1.0, 0.1)) < linear);
}

#[test]
fn motion_effects_turn_off_by_effect_and_survive_the_master_switch() {
    let theme = Theme::light().with_motion_effect(MotionEffect::Scroll, false);
    assert!(!theme.motion_enabled(MotionEffect::Scroll));
    assert!(theme.motion_enabled(MotionEffect::Reorder));
    assert!(theme.motion_enabled(MotionEffect::Feedback));

    let effects = MotionEffects {
        reorder: false,
        ..MotionEffects::all()
    };
    let chosen = Theme::light().with_motion_effects(effects);
    assert!(!chosen.motion_enabled(MotionEffect::Reorder));
    assert!(chosen.motion_enabled(MotionEffect::Scroll));

    // The master switch turns everything off; bringing it back restores the choices.
    let off = Theme {
        motion: 0.0,
        ..chosen
    };
    assert!(!off.motion_enabled(MotionEffect::Scroll));
    assert!(!off.motion_enabled(MotionEffect::Feedback));
    let back = Theme {
        motion: Theme::light().motion,
        ..off
    };
    assert_eq!(back, chosen);
    assert!(!back.motion_enabled(MotionEffect::Reorder));
}

#[test]
fn a_theme_without_motion_turns_transitions_off() {
    let (shown, repaint) = eased(still().0, Motion::new(0.5).ease_in_out(), 1);
    assert_eq!(shown, [1.0]);
    assert!(!repaint);
}
