//! 半透明圆角边框在任意位置只混合一次。

use super::*;

#[test]
fn translucent_rounded_borders_blend_each_pixel_once_at_any_position() {
    struct Scene;

    impl App for Scene {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().children(|ui| {
                for x in [10.0, 10.33, 10.5, 10.7] {
                    ui.row().h(50).pl(x).items_start().children(|ui| {
                        let half = Color::hex(0x000000).alpha(0.5);
                        ui.row().size(60, 40).rounded(6).border(2, half);
                    });
                }
            });
        }
    }

    for scale in [1.0, 1.25] {
        let mut target = Offscreen::new(100.0, 200.0, scale).unwrap();
        let mut ctx = Context::new(Theme::light());
        ctx.frame(&mut target, &mut Scene);
        for (row, x) in [10.0, 10.33, 10.5, 10.7].into_iter().enumerate() {
            // Along the inner row of the top border, which starts on the nearest pixel, across
            // where the corners meet it.
            let y = (row as f32 * 50.0 * scale).round() as u32 + 1;
            let (from, to) = (((x + 5.0) * scale) as u32, ((x + 55.0) * scale) as u32);
            for px in from..to {
                let shade = pixel(&target, px, y) & 0xff;
                assert!(
                    (120..=135).contains(&shade),
                    "{shade} at {px}, {x} by {scale}"
                );
            }
        }
    }
}
