//! 滚动内容、虚拟列表与双向滚动复制。

use super::*;

#[test]
fn scrolled_content_matches_full_frames() {
    let (w, h) = (360.0, 520.0);
    // A top inset of a fraction of a pixel puts the edges of the scroll areas inside pixels.
    let scales = [(1.0, 0.0), (2.0, 0.0), (2.0, 0.25), (1.5, 0.4), (3.0, 0.0)];
    for (scale, top) in scales {
        for buffers in 1..=3 {
            let mut twins = Twins::new(Feed::default, (w, h), scale, buffers);
            twins.each(|ctx, _| {
                ctx.set_insets(Edges {
                    top,
                    ..Edges::default()
                })
            });
            for _ in 0..=buffers {
                twins.step(|_| {});
            }
            // Pixels are copied at any scale, whatever the edges of the scroll areas.
            for dx in [30.0, 45.0, -20.0, 60.0] {
                let at = Some((180.0, 70.0));
                let damaged =
                    twins.step(|c| (c.input.pointer, c.input.scroll_x) = (at, dx)).damaged;
                assert!(damaged < w * 64.0 / 2.0, "{scale}× {buffers}: {damaged}");
            }
            // Drag the switch just above the area, under the 36 high bar and the 64 high tags:
            // the knob's shadow still reaches into it.
            let dy = twins.partial.2.toggle.bottom() - (100.0 + top) + 0.5 / scale;
            twins.drag((180.0, 300.0), dy);
            for dy in [18.0, 23.4, 41.7, -12.1, -35.6, 55.0, -28.0, 28.0] {
                twins.each(|_, app| app.tick += 1);
                let damaged = twins.drag((180.0, 300.0), dy).damaged;
                assert!(damaged < w * h * 0.45, "{scale}× {buffers}: {damaged}");
            }
            twins.lift();
            twins.wheel((120.0, 260.0), &[24.0, 30.0, -26.0, -18.0, 40.0]);
        }
    }
}

#[test]
fn a_virtual_list_keeps_copying_across_rows() {
    struct Rows;
    impl App for Rows {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.row().w_fill().h(32).px(12).children(|ui| {
                ui.text("Header");
            });
            ui.list(1000).row_height(28.7).fill().show(|ui, i| {
                ui.row().fill().px(12).bg_surface().shadow_sm().children(|ui| {
                    ui.text(format_args!("第 {i} 行 Row"));
                });
            });
            ui.row().w_fill().h(24).px(12).children(|ui| {
                ui.text("Footer");
            });
        }
    }

    let (w, h) = (480.0, 360.0);
    for buffers in 1..=3 {
        let mut twins = Twins::new(|| Rows, (w, h), 2.0, buffers);
        for _ in 0..=buffers {
            twins.step(|_| {});
        }
        // Far down, the rows lay out below a spacer of many rows. Each crossing of a row adds and
        // drops rows at the ends, and moves the others by rounding error.
        twins.step(|c| (c.input.pointer, c.input.scroll) = (Some((240.0, 180.0)), 700.0));
        for dy in [7.0, 7.0, 7.0, 7.0, 14.0, 35.0, -7.0, -28.0, -14.0] {
            let out =
                twins.step(|c| (c.input.pointer, c.input.scroll) = (Some((240.0, 180.0)), dy));
            assert!(
                out.damaged < w * h * 0.45,
                "{buffers} by {dy}: {}",
                out.damaged
            );
        }
    }
}

#[test]
fn an_area_scrolling_both_ways_copies_diagonally() {
    struct Grid;
    impl App for Grid {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.scroll().both_axes().fill().p(8).gap(8).children(|ui| {
                for row in 0..30 {
                    ui.row().gap(8).children(|ui| {
                        for column in 0..12 {
                            let card = ui.row().w(90).h(40).p(6).bg_surface().shadow_sm();
                            card.children(|ui| {
                                ui.text(format_args!("{row}:{column}"));
                            });
                        }
                    });
                }
            });
        }
    }
    let (w, h) = (360.0, 280.0);
    for scale in [1.0, 2.0, 1.5] {
        let mut twins = Twins::new(|| Grid, (w, h), scale, 2);
        for _ in 0..=2 {
            twins.step(|_| {});
        }
        for (dx, dy) in [(13.0, 7.0), (-5.0, 21.0), (40.0, -9.0), (7.5, 7.5)] {
            let at = Some((180.0, 140.0));
            let out =
                twins.step(|c| (c.input.pointer, c.input.scroll_x, c.input.scroll) = (at, dx, dy));
            assert!(
                out.damaged < w * h / 2.0,
                "{scale}× by {dx}, {dy}: {}",
                out.damaged
            );
        }
    }
}

#[test]
fn content_on_half_pixels_scrolls_past_the_window_top_as_drawn_again() {
    // Quarters of logical pixels put edges and icons on half physical pixels at 2×.
    struct Quarters;
    impl App for Quarters {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.scroll().fill().children(|ui| {
                ui.column().w_fill().p(1.25).gap(0.75).children(|ui| {
                    for i in 0..40 {
                        let card = ui.row().w_fill().p(1.25).gap(4).bg_surface();
                        card.rounded_md().shadow_sm().children(|ui| {
                            ui.icon(IconName::File);
                            ui.text(format_args!("Row {i} crosses the top of the window"));
                        });
                    }
                });
            });
        }
    }
    let (w, h) = (320.0, 480.0);
    for buffers in 1..=3 {
        let mut twins = Twins::new(|| Quarters, (w, h), 2.0, buffers);
        for _ in 0..=buffers {
            twins.step(|_| {});
        }
        // Three physical pixels at a time: each row crosses the top in view, and is copied.
        for _ in 0..32 {
            let damaged = twins.drag((160.0, 240.0), 1.5).damaged;
            assert!(damaged < w * h / 10.0, "{buffers}: {damaged}");
        }
        twins.lift();
    }
}
