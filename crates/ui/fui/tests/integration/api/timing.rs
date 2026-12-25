//! 按需计时帧。

use super::*;

struct Timing {
    on: bool,
}

impl App for Timing {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.profile_frames(self.on);
    }
}

#[test]
fn frames_are_timed_only_when_asked() {
    let mut harness = window(Timing { on: false });
    assert!(harness.ctx.frame_times().is_empty(), "off by default");

    harness.app.on = true;
    // The frame that turns timing on is already under way, so timing starts with the next one.
    harness.frame();
    harness.frame();
    harness.frame();
    let times = harness.ctx.frame_times();
    assert_eq!(times.len(), 2, "each timed frame is kept");
    assert!(
        times.iter().all(|time| time.total >= time.input + time.layout + time.paint),
        "a frame lasts as long as its phases: {times:?}"
    );
    let trace = harness.ctx.frame_trace();
    assert!(trace.starts_with("{\"frames\":[{\"input\":"), "{trace}");
    assert_eq!(trace.matches("\"total\":").count(), 2, "{trace}");

    harness.app.on = false;
    harness.frame();
    assert!(
        harness.ctx.frame_times().is_empty(),
        "turning it off forgets the frames kept"
    );
}
