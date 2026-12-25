//! Partial redraws over rotating buffers match full redraws pixel for pixel.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::common::rect_center;
use fui::{
    App, Bitmap, BoxShadow, Color, Context, Edges, Frame, FrameOutput, Gradient, IconName,
    Offscreen, Rect, Sizing, Style, Theme, Ui,
};

mod bitmap;
mod custom_paint;
mod harness;
mod scrolling;
mod shadows;
mod text;

/// Two copies of an application given the same input: one drawn with partial redraws into
/// rotating buffers, the other redrawn whole every frame.
struct Twins<A> {
    partial: (Offscreen, Context, A),
    full: (Offscreen, Context, A),
    start: Instant,
    ms: u64,
}

impl<A: App> Twins<A> {
    fn new(app: impl Fn() -> A, (w, h): (f32, f32), scale: f32, buffers: usize) -> Self {
        let offscreen = || Offscreen::new(w, h, scale).unwrap();
        let context = || Context::new(Theme::light());
        Twins {
            partial: (offscreen().with_buffers(buffers), context(), app()),
            full: (offscreen(), context(), app()),
            start: Instant::now(),
            ms: 0,
        }
    }

    fn each(&mut self, f: impl Fn(&mut Context, &mut A)) {
        f(&mut self.partial.1, &mut self.partial.2);
        f(&mut self.full.1, &mut self.full.2);
    }

    /// Draws both 16 ms after the last frame, after `input`, and asserts that they match.
    fn step(&mut self, input: impl Fn(&mut Context)) -> FrameOutput {
        self.ms += 16;
        let time = Some(self.start + Duration::from_millis(self.ms));
        self.each(|ctx, _| {
            ctx.input.time = time;
            input(ctx);
        });
        let (renderer, ctx, app) = &mut self.partial;
        let out = ctx.frame(renderer, app);
        let (renderer, ctx, app) = &mut self.full;
        renderer.invalidate();
        ctx.frame(renderer, app);
        let (a, b) = (self.partial.0.snapshot(), self.full.0.snapshot());
        let differ = a.pixels.iter().zip(&b.pixels).filter(|(x, y)| x != y).count();
        assert_eq!(differ, 0, "{differ} stale pixels at {} ms", self.ms);
        out
    }

    /// Drags a finger at `at` by `dy`.
    fn drag(&mut self, at: (f32, f32), dy: f32) -> FrameOutput {
        self.step(|c| {
            (c.input.pointer, c.input.scroll) = (Some(at), dy);
            (c.input.touch_scroll, c.input.down) = (true, true);
        })
    }

    /// Lifts the finger and lets the fling run out.
    fn lift(&mut self) {
        self.step(|c| (c.input.released, c.input.down) = (true, false));
        for _ in 0..40 {
            self.step(|c| c.input.pointer = None);
        }
    }

    /// Scrolls the wheel by each of `steps` at `at`, then moves the pointer away.
    fn wheel(&mut self, at: (f32, f32), steps: &[f32]) {
        for &dy in steps {
            self.step(|c| (c.input.pointer, c.input.scroll) = (Some(at), dy));
        }
        for _ in 0..6 {
            self.step(|c| c.input.pointer = None);
        }
    }
}

/// Cards with shadows, which cost more to draw again than to copy, one of them changing.
#[derive(Default)]
struct Feed {
    tick: u32,
    on: bool,
    toggle: Rect,
}

impl App for Feed {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.row().w_fill().h(36).px(12).bg(Color::hex(0xf3f4f6)).children(|ui| {
            ui.text("动态 Feed");
        });
        // Tags, scrolled sideways.
        ui.scroll().flex_row().w_fill().h(64).p(8).gap(8).children(|ui| {
            for k in 0..12 {
                let tag = ui.row().w(96).h(40).px(8).bg_surface().rounded_md();
                tag.shadow_sm().children(|ui| {
                    ui.text(format_args!("标签 {k}"));
                });
            }
        });
        ui.scroll().fill().children(|ui| {
            ui.column().w_fill().p(12).gap(10).children(|ui| {
                for i in 0..18 {
                    // Sixths of a pixel put edges and text on half physical pixels at 3×.
                    let pad = 10.0 + (i % 5) as f32 / 6.0;
                    let card = ui.column().w_fill().p(pad).gap(4).bg_surface().rounded_md();
                    card.shadow_sm().children(|ui| {
                        ui.heading(format_args!("卡片 Card {i}"));
                        if i == 2 {
                            ui.text(format_args!("Tick {}", self.tick));
                        } else {
                            ui.text("中文测试内容");
                        }
                        if i % 3 == 0 {
                            ui.button(format_args!("Action {i}"));
                        }
                        if i == 1 {
                            self.toggle = ui.switch(&mut self.on, "开关").response().rect();
                        }
                    });
                }
                ui.scroll().w_fill().h(90).children(|ui| {
                    for j in 0..12 {
                        ui.text(format_args!("Nested 嵌套 {j}"));
                    }
                });
            });
        });
    }
}
