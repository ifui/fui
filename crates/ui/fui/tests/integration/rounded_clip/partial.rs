//! 圆角裁剪和滚动区域在局部与透明缓冲下匹配完整帧。

use super::*;

#[test]
fn rounded_clips_and_scroll_areas_match_full_frames_on_partial_and_transparent() {
    #[derive(Default)]
    struct Scene {
        tick: u32,
        opacity: f32,
    }

    impl App for Scene {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let accent = if self.tick.is_multiple_of(2) {
                Color::hex(0x2563eb)
            } else {
                Color::hex(0x16a34a)
            };
            ui.column().fill().p(8).gap(8).children(|ui| {
                // 1. Rounded bordered scroll area with full-bleed colored rows.
                ui.scroll().w_fill().h(84).bordered().rounded(12).bg_surface().children(|ui| {
                    for i in 0..12 {
                        let bg = if i % 2 == 0 {
                            accent
                        } else {
                            Color::hex(0xf3f4f6)
                        };
                        ui.row().w_fill().h(24).px(8).bg(bg).children(|ui| {
                            ui.text(format_args!("Row {i} tick {}", self.tick));
                        });
                    }
                });

                // 2. Opaque square scroll area nested inside a rounded-clipped parent (must not
                // blit stale rounded corners when scrolled).
                ui.column().w_fill().h(84).rounded(14).overflow_hidden().children(|ui| {
                    ui.scroll().fill().bg_surface().children(|ui| {
                        for i in 0..12 {
                            ui.column()
                                .w_fill()
                                .p(6)
                                .bg_surface()
                                .rounded_md()
                                .shadow_sm()
                                .children(|ui| {
                                    ui.text(format_args!("Nested card {i}"));
                                });
                        }
                    });
                });

                // 3. Plain scroll area containing shadowed rounded-clipped cards (scroll-blit path).
                ui.scroll().fill().children(|ui| {
                    ui.column().w_fill().p(4).gap(6).children(|ui| {
                        for i in 0..14 {
                            let card = ui
                                .column()
                                .w_fill()
                                .h(44)
                                .rounded(10)
                                .bordered()
                                .shadow_sm()
                                .opacity(self.opacity)
                                .overflow_hidden();
                            card.children(|ui| {
                                ui.row().fill().px(8).bg(accent).children(|ui| {
                                    ui.text(format_args!("Card {i} ({})", self.tick))
                                        .text_color(Color::hex(0xffffff));
                                });
                            });
                        }
                    });
                });
            });
        }
    }

    let run = |scale: f32, transparent: bool, buffers: usize| {
        let make = || {
            if transparent {
                Offscreen::new_transparent(240.0, 320.0, scale).unwrap()
            } else {
                Offscreen::new(240.0, 320.0, scale).unwrap()
            }
        };
        let mut partial = (
            make().with_buffers(buffers),
            Context::new(Theme::light()),
            Scene {
                tick: 0,
                opacity: 0.75,
            },
        );
        let mut full = (
            make(),
            Context::new(Theme::light()),
            Scene {
                tick: 0,
                opacity: 0.75,
            },
        );
        let start = Instant::now();
        let mut ms = 0u64;
        let mut step = |tick_inc: bool, input: &dyn Fn(&mut Context)| {
            ms += 16;
            let time = Some(start + Duration::from_millis(ms));
            for (_, ctx, app) in [&mut partial, &mut full] {
                if tick_inc {
                    app.tick += 1;
                }
                ctx.input.time = time;
                input(ctx);
            }
            partial.1.frame(&mut partial.0, &mut partial.2);
            full.0.invalidate();
            full.1.frame(&mut full.0, &mut full.2);
            let (a, b) = (partial.0.snapshot(), full.0.snapshot());
            let differ = a.pixels.iter().zip(&b.pixels).filter(|(x, y)| x != y).count();
            assert_eq!(
                differ, 0,
                "scale={scale} transparent={transparent} buffers={buffers} at {ms}ms: {differ} differing pixels"
            );
        };

        for _ in 0..=buffers {
            step(false, &|_| {});
        }
        // Scroll the rounded scroll area itself.
        for dy in [11.0, 19.0, -7.0] {
            step(true, &|c| {
                (c.input.pointer, c.input.scroll) = (Some((120.0, 48.0)), dy);
            });
        }
        // Scroll the opaque scroll area inside the rounded-clipped parent.
        for dy in [17.0, 29.0, -13.0] {
            step(false, &|c| {
                (c.input.pointer, c.input.scroll) = (Some((120.0, 140.0)), dy);
            });
        }
        // Scroll the feed of shadowed rounded-clipped cards.
        for dy in [15.5, 23.0, -9.5] {
            step(true, &|c| {
                (c.input.pointer, c.input.scroll) = (Some((120.0, 250.0)), dy);
            });
        }
        for _ in 0..=buffers {
            step(false, &|c| c.input.pointer = None);
        }
    };

    for (scale, transparent, buffers) in [(1.0, false, 3), (1.5, false, 2), (2.0, true, 3)] {
        run(scale, transparent, buffers);
    }
}
