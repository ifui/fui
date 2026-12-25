//! 弹簧反转、刷新率一致性与关闭后的吸附。

use super::*;

/// Records each frame's value of a spring toward `target`, optionally snapped to `snap`.
#[derive(Default)]
struct Sprung {
    target: f32,
    shown: f32,
    snap: Option<f32>,
}

impl App for Sprung {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.shown = match self.snap.take() {
            Some(value) => ui.snap_spring("x", value),
            None => ui.spring("x", self.target),
        };
    }
}

#[test]
fn a_spring_reversal_keeps_its_velocity() {
    let mut h = Harness::with(Setup::new().motion(true), Sprung::default());
    h.app.target = 1.0;
    h.frame();
    for _ in 0..4 {
        h.advance(Duration::from_millis(16));
    }
    let a = h.app.shown;
    h.advance(Duration::from_millis(16));
    let b = h.app.shown;
    h.app.target = 0.0;
    h.advance(Duration::from_millis(16));
    let c = h.app.shown;
    assert!(a < b, "{a} -> {b}");
    assert!(c > b, "keeps moving briefly: {b} -> {c}");
    h.settle();
    assert_eq!(h.app.shown, 0.0);
}

#[test]
fn a_spring_reads_the_same_at_60_and_120_hz_and_advances_once_per_frame() {
    let sample = |dt: Duration, steps: usize| {
        let mut h = Harness::with(Setup::new().motion(true), Sprung::default());
        h.app.target = 1.0;
        h.frame();
        for _ in 0..steps {
            h.advance(dt);
        }
        h.app.shown
    };
    let slow = sample(Duration::from_millis(16), 8);
    let fast = sample(Duration::from_millis(8), 16);
    assert!((slow - fast).abs() < 1e-4, "{slow} vs {fast}");

    /// Records every layout pass of a frame.
    struct Recorded {
        target: f32,
        shown: Vec<f32>,
    }
    impl App for Recorded {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            self.shown.push(ui.spring("x", self.target));
        }
    }
    let mut h = Harness::with(
        Setup::new().motion(true),
        Recorded {
            target: 0.0,
            shown: Vec::new(),
        },
    );
    h.frame();
    h.app.shown.clear();
    h.app.target = 1.0;
    h.ctx.input.pressed = true;
    h.ctx.input.down = true;
    let out = h.advance(Duration::from_millis(16));
    assert!(
        h.app.shown.len() > 1,
        "more than one layout pass: {:?}",
        h.app.shown
    );
    assert!(
        h.app.shown.windows(2).all(|w| w[0] == w[1]),
        "each pass sees the same value: {:?}",
        h.app.shown
    );
    assert!(h.app.shown[0] > 0.0 && out.repaint);
}

#[test]
fn spring_motion_off_snaps_and_clears_velocity_and_snap_resets_at_rest() {
    let mut h = Harness::with(Setup::new().motion(true), Sprung::default());
    h.app.target = 1.0;
    h.frame();
    h.advance(Duration::from_millis(16));
    assert!(h.app.shown > 0.0 && h.app.shown < 1.0);

    // Turning motion off snaps to the target and stops asking for frames.
    h.ctx.set_theme(still().0);
    let out = h.advance(Duration::from_millis(16));
    assert_eq!(h.app.shown, 1.0);
    assert!(!out.repaint, "settled");

    // Turning it back on starts from rest, with no velocity from before.
    h.ctx.set_theme(Theme::light());
    h.app.target = 0.0;
    h.frame();
    assert_eq!(h.app.shown, 1.0);
    h.advance(Duration::from_millis(16));
    assert!(h.app.shown < 1.0, "starts from rest: {}", h.app.shown);

    // Snapping places it at a value at rest, too.
    h.app.target = 1.0;
    h.advance(Duration::from_millis(16));
    assert!(h.app.shown < 1.0);
    h.app.snap = Some(5.0);
    h.frame();
    assert_eq!(h.app.shown, 5.0);
    h.app.target = 0.0;
    h.frame();
    assert_eq!(h.app.shown, 5.0);
    h.advance(Duration::from_millis(16));
    assert!(h.app.shown < 5.0, "snap cleared velocity: {}", h.app.shown);
}
