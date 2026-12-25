use fui_render::Rect;

use super::*;
use crate::app::App;
use crate::context::FrameOutput;
use crate::offscreen::Offscreen;
use crate::theme::Theme;
use crate::ui::Ui;

fn setup() -> (Touch, Context, Instant) {
    (
        Touch::default(),
        Context::new(Theme::light()),
        Instant::now(),
    )
}

#[test]
fn a_tap_presses_on_lift_without_cancelling() {
    let (mut touch, mut ctx, now) = setup();
    touch.start(1, (10.0, 10.0), now, &mut ctx);
    assert!(!ctx.input.pressed && ctx.input.down);
    touch.moved(1, (12.0, 13.0), &mut ctx.input);
    assert!(!ctx.input.pressed);
    assert!(touch.end(1, (12.0, 13.0), false, now, &mut ctx));
    let input = &ctx.input;
    assert!(input.pressed && input.released && !input.down && !input.cancel);
    assert_eq!((input.scroll, input.scroll_x), (0.0, 0.0));
}

#[test]
fn moving_past_the_slop_scrolls_without_pressing() {
    let (mut touch, mut ctx, now) = setup();
    touch.start(1, (100.0, 100.0), now, &mut ctx);
    assert!(!ctx.input.pressed);
    touch.moved(1, (100.0, 80.0), &mut ctx.input);
    touch.moved(1, (90.0, 60.0), &mut ctx.input);
    let input = &ctx.input;
    assert!(!input.pressed && input.cancel && input.touch_scroll);
    // Moving up and left scrolls the content down and right, including the cancelling move.
    assert_eq!((input.scroll, input.scroll_x), (40.0, 10.0));
    assert_eq!(touch.poll(now + LONG_PRESS, &mut ctx), (false, None));
    ctx.input.end_frame();
    assert!(touch.end(1, (90.0, 60.0), false, now, &mut ctx));
    assert!(!ctx.input.pressed && ctx.input.released && ctx.input.cancel);
}

#[test]
fn holding_still_becomes_a_secondary_press() {
    let (mut touch, mut ctx, now) = setup();
    touch.start(1, (50.0, 50.0), now, &mut ctx);
    assert_eq!(touch.poll(now, &mut ctx), (false, Some(now + TAP_TIME)));
    // Without a control under the finger, there is nothing to draw as pressed.
    assert_eq!(
        touch.poll(now + TAP_TIME, &mut ctx),
        (false, Some(now + LONG_PRESS))
    );
    let (fired, wake) = touch.poll(now + LONG_PRESS, &mut ctx);
    assert_eq!((fired, wake), (true, None));
    assert!(!ctx.input.pressed && ctx.input.secondary && ctx.input.cancel);
    // Fires once; later movement does not scroll, and the lift is not a click but a release
    // that drops what the long press started dragging.
    ctx.input.end_frame();
    assert_eq!(touch.poll(now + 2 * LONG_PRESS, &mut ctx), (false, None));
    touch.moved(1, (50.0, 90.0), &mut ctx.input);
    assert_eq!(ctx.input.scroll, 0.0);
    touch.end(1, (50.0, 90.0), false, now, &mut ctx);
    let input = &ctx.input;
    assert!(!input.pressed && input.released && !input.cancel && !input.secondary);
}

#[test]
fn two_fingers_pinch_and_neither_taps_or_scrolls() {
    let (mut touch, mut ctx, now) = setup();
    touch.start(1, (100.0, 100.0), now, &mut ctx);
    ctx.input.end_frame();
    touch.start(2, (140.0, 100.0), now, &mut ctx);
    assert!(ctx.input.cancel && !ctx.input.pressed);
    // Twice as far apart, about their middle; a third finger is ignored.
    touch.moved(2, (180.0, 100.0), &mut ctx.input);
    touch.moved(3, (0.0, 0.0), &mut ctx.input);
    let pinch = ctx.input.pinch.unwrap();
    assert_eq!((pinch.factor, pinch.center), (2.0, (140.0, 100.0)));
    assert_eq!((ctx.input.scroll, ctx.input.touch_scroll), (0.0, false));
    ctx.input.end_frame();
    assert!(!touch.end(2, (180.0, 100.0), false, now, &mut ctx));
    assert!(touch.end(1, (100.0, 100.0), false, now, &mut ctx));
    assert!(!ctx.input.pressed && ctx.input.cancel);
}

#[derive(Default)]
pub(super) struct MobileForm {
    pub(super) text: String,
    pub(super) slider: f64,
    pub(super) clicks: u32,
    pub(super) pressed: bool,
    pub(super) hovered: bool,
    /// How many times `ui` ran.
    pub(super) passes: u32,
    pub(super) input_rect: Rect,
    pub(super) slider_rect: Rect,
    pub(super) button_rect: Rect,
    pub(super) first_item_y: f32,
}

impl App for MobileForm {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.passes += 1;
        ui.scroll().fill().children(|ui| {
            ui.column().w_fill().p(16).gap(12).children(|ui| {
                let first = ui.text("Top").response();
                self.first_item_y = first.rect().y;
                for i in 0..5 {
                    ui.text(format_args!("Intro {i}"));
                }
                self.input_rect = ui.text_input(&mut self.text).w_fill().response().rect();
                self.slider_rect =
                    ui.slider(&mut self.slider, 0.0..=100.0).w_fill().response().rect();
                let btn = ui.button("Save").response();
                self.button_rect = btn.rect();
                self.clicks += u32::from(btn.clicked());
                self.pressed = btn.pressed();
                self.hovered = btn.hovered();
                for i in 0..30 {
                    ui.text(format_args!("Row {i}"));
                }
            });
        });
    }
}

pub(super) struct TouchDriver<A = MobileForm> {
    pub(super) target: Offscreen,
    pub(super) ctx: Context,
    pub(super) touch: Touch,
    pub(super) app: A,
    pub(super) now: Instant,
}

impl TouchDriver {
    pub(super) fn new() -> TouchDriver {
        TouchDriver::with(MobileForm {
            text: "hello world".to_owned(),
            slider: 20.0,
            ..MobileForm::default()
        })
    }
}

impl<A: App> TouchDriver<A> {
    pub(super) fn with(app: A) -> TouchDriver<A> {
        let mut d = TouchDriver {
            target: Offscreen::new(360.0, 480.0, 1.0).unwrap(),
            ctx: Context::new(Theme::light()),
            touch: Touch::default(),
            app,
            now: Instant::now(),
        };
        d.frame(16);
        d.frame(16);
        d
    }

    pub(super) fn frame(&mut self, dt_ms: u64) -> FrameOutput {
        self.now += Duration::from_millis(dt_ms);
        self.ctx.input.time = Some(self.now);
        self.ctx.frame(&mut self.target, &mut self.app)
    }

    pub(super) fn start(&mut self, id: u64, at: (f32, f32)) -> FrameOutput {
        self.ctx.input.touch = true;
        self.touch.start(id, at, self.now, &mut self.ctx);
        self.frame(16)
    }

    pub(super) fn move_to(&mut self, id: u64, at: (f32, f32)) -> FrameOutput {
        self.ctx.input.touch = true;
        self.touch.moved(id, at, &mut self.ctx.input);
        self.frame(16)
    }

    pub(super) fn end(&mut self, id: u64, at: (f32, f32)) -> FrameOutput {
        self.ctx.input.touch = true;
        let lifted = self.touch.end(id, at, false, self.now, &mut self.ctx);
        let out = self.frame(16);
        if lifted {
            self.ctx.input.pointer = None;
        }
        out
    }

    /// Lets `ms` pass with the finger where it is, then draws.
    pub(super) fn wait(&mut self, ms: u64) -> FrameOutput {
        self.now += Duration::from_millis(ms);
        self.touch.poll(self.now, &mut self.ctx);
        self.frame(0)
    }

    pub(super) fn menu_button(&self, label: &str) -> (f32, f32) {
        let nodes = self.ctx.accessibility().nodes;
        let (_, node) = nodes
            .into_iter()
            .find(|(_, n)| n.role() == accesskit::Role::Button && n.label() == Some(label))
            .unwrap_or_else(|| panic!("no \"{label}\" in the edit menu"));
        let b = node.bounds().unwrap();
        (((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
    }
}

pub(super) fn center(r: Rect) -> (f32, f32) {
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}
