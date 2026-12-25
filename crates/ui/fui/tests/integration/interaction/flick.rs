//! 惯性滚动、滚轮滑动与边界停止。

use super::*;

/// A long list under the pointer, scrolled by touch and wheel in frames 16 ms apart.
fn flick() -> Harness<Rows> {
    let rows = Rows {
        count: 1000,
        built: Vec::new(),
        offset: 0.0,
    };
    let mut f = gliding(rows);
    f.ctx.input.pointer = Some((100.0, 100.0));
    f
}

trait RowsExt {
    fn step(&mut self) -> bool;
    fn flick(&mut self, step: f32, steps: usize);
    fn first_row(&self) -> usize;
}

impl RowsExt for Harness<Rows> {
    /// Draws the frame 16 ms on; returns whether more are needed.
    fn step(&mut self) -> bool {
        self.advance(Duration::from_millis(16)).repaint
    }

    /// Drags the list `step` per frame for `steps` frames, then releases.
    fn flick(&mut self, step: f32, steps: usize) {
        self.ctx.input.down = true;
        for _ in 0..steps {
            (self.ctx.input.scroll, self.ctx.input.touch_scroll) = (step, true);
            self.step();
        }
        (self.ctx.input.released, self.ctx.input.down) = (true, false);
    }

    /// The row at the top of the list as drawn, on whole pixels.
    fn first_row(&self) -> usize {
        (self.app.offset.round() / 20.0) as usize
    }
}

#[test]
fn flick_keeps_scrolling_then_stops() {
    let mut f = flick();
    f.flick(16.0, 10);
    assert!(f.step());
    let released_at = f.first_row();
    f.settle();
    // Released at about 1000 px/s after 160 px, it glides about 475 px more (20 px rows).
    assert!(released_at < 10, "{released_at}");
    assert!((25..40).contains(&f.first_row()), "{}", f.first_row());
}

#[test]
fn touching_again_catches_the_fling() {
    let mut f = flick();
    f.flick(16.0, 10);
    for _ in 0..5 {
        f.step();
    }
    f.ctx.input.pressed = true;
    assert!(!f.step(), "no fling after a press");
    let caught_at = f.first_row();
    f.step();
    assert_eq!(f.first_row(), caught_at);
}

#[test]
fn wheel_notches_glide_and_a_press_stops_them_where_they_are() {
    let mut f = flick();
    let notches = |f: &mut Harness<Rows>, count: f32| {
        (f.ctx.input.scroll, f.ctx.input.scroll_notches) = (count * 40.0, true);
        f.step()
    };
    // Five notches of 40 px over 20 px rows, arriving as the frame starts: none of the way yet,
    // then part of it, then all of it.
    assert!(notches(&mut f, 5.0), "frames follow");
    assert_eq!(f.first_row(), 0);
    f.step();
    assert!((1..10).contains(&f.first_row()), "{}", f.first_row());
    f.settle();
    assert_eq!(f.first_row(), 10);
    // Notches the same way while gliding add up; ones that came a while before the frame are
    // part of the way already. After a pause, they start over at full speed.
    f.advance(Duration::from_millis(500));
    let frame = f.now() + Duration::from_millis(16);
    f.ctx.input.scroll_at = Some(frame - Duration::from_millis(40));
    notches(&mut f, 5.0);
    assert!(f.first_row() > 10, "{}", f.first_row());
    notches(&mut f, 5.0);
    f.settle();
    assert_eq!(f.first_row(), 30);
    // A press stops the glide where it is.
    notches(&mut f, 5.0);
    f.ctx.input.pressed = true;
    f.step();
    let pressed_at = f.first_row();
    f.ctx.input.released = true;
    f.settle();
    assert!(
        pressed_at < 40 && f.first_row() == pressed_at,
        "{pressed_at}"
    );
    // With motion off, a notch scrolls at once.
    f.ctx.set_theme(Theme {
        motion: 0.0,
        ..Theme::light()
    });
    let before = f.first_row();
    notches(&mut f, 5.0);
    assert_eq!(f.first_row(), before + 10);
}

#[test]
fn turning_scroll_motion_off_settles_a_glide_and_keeps_scrolling_directly() {
    let mut f = flick();
    let notches = |f: &mut Harness<Rows>, count: f32| {
        (f.ctx.input.scroll, f.ctx.input.scroll_notches) = (count * 40.0, true);
        f.step()
    };
    assert!(notches(&mut f, 5.0), "the notches glide");
    f.step();
    assert!(f.first_row() < 10, "part of the way");
    f.ctx.set_theme(Theme::light().with_motion_effect(MotionEffect::Scroll, false));
    f.step();
    assert_eq!(f.first_row(), 10, "the glide lands where it was going");
    // The scrollbar's own fade may run on, but the list itself stops asking for frames.
    f.settle();
    assert!(!f.step(), "no frames follow once it settles");
    // A notch applies at once.
    assert!(!notches(&mut f, 1.0));
    assert_eq!(f.first_row(), 12);
    // A touch drag still follows the pointer.
    f.ctx.input.pointer = Some((100.0, 100.0));
    f.ctx.input.down = true;
    (f.ctx.input.scroll, f.ctx.input.touch_scroll) = (20.0, true);
    assert!(!f.step());
    assert_eq!(f.first_row(), 13);
}

#[test]
fn fling_stops_at_the_edge() {
    let mut f = flick();
    f.flick(-16.0, 10);
    f.step();
    assert!(!f.step(), "nothing to fling past the top");
    assert_eq!(f.first_row(), 0);
}
