//! 移动阴影不留下陈旧像素。

use super::*;

#[test]
fn a_moving_box_shadow_leaves_no_stale_pixels() {
    #[derive(Default)]
    struct Panel {
        hide_shadow: bool,
        top: f32,
    }
    impl App for Panel {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let shadow = BoxShadow::new(6, ui.theme().shadow);
            let scroll = ui.scroll().size(192, 120).p(20).scrollbar(fui::Scrollbar::Never);
            scroll.children(|ui| {
                let (_, response) = ui
                    .row()
                    .size(120, 48)
                    .bg_surface()
                    .bordered()
                    .rounded_md()
                    .when(!self.hide_shadow, |card| {
                        card.box_shadow(shadow.offset(-12, -4).spread(7))
                            .hover(|s| s.box_shadow(shadow.offset(22, -4).spread(-3)))
                    })
                    .children_with_response(|_| {});
                self.top = response.rect().y;
                ui.row().h(170);
            });
        }
    }

    let mut twins = Twins::new(Panel::default, (320.0, 240.0), 1.5, 3);
    twins.step(|_| {});
    let pixel = |x: u32, y: u32, target: &Offscreen| {
        let image = target.snapshot();
        image.pixels[(y * image.width + x) as usize]
    };
    // The pixel on the left sees the horizontal move; the one above the center sees spread.
    let left = pixel(6, 66, &twins.partial.0);
    let above = pixel(120, 12, &twins.partial.0);
    let at = Some((80.0, 45.0));
    twins.step(|c| c.input.pointer = at);
    let moving = twins.step(|c| c.input.pointer = at);
    assert!(moving.damaged < 320.0 * 240.0 / 2.0, "partial redraw");
    assert_ne!(pixel(6, 66, &twins.partial.0), left, "the shadow moves");
    assert_ne!(pixel(120, 12, &twins.partial.0), above, "spread changes");

    twins.step(|c| (c.input.pointer, c.input.scroll) = (at, 34.0));
    assert!(twins.partial.2.top < 0.0, "the box crosses the scroll clip");
    twins.each(|_, app| app.hide_shadow = true);
    twins.step(|c| c.input.pointer = None);
}
