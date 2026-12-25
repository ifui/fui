//! 自适应宽度与外部阴影几何。

use super::*;

/// A resizable column choosing its direction from the available width.
struct Adaptive {
    width: f32,
    seen: f32,
    builds: u32,
    first: Rect,
    second: Rect,
}

impl App for Adaptive {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.builds += 1;
        ui.column().w(self.width).p(10).children(|ui| {
            self.seen = ui.available_width();
            let style = if self.seen >= 300.0 {
                fui::Style::row()
            } else {
                fui::Style::column()
            };
            ui.container(style.gap(8)).children(|ui| {
                self.first = ui.button("First").response().rect();
                self.second = ui.button("Second").response().rect();
            });
        });
    }
}

#[test]
fn the_available_width_is_that_of_the_container_in_the_frame_shown() {
    let app = Adaptive {
        width: 200.0,
        seen: 0.0,
        builds: 0,
        first: Rect::new(0.0, 0.0, 0.0, 0.0),
        second: Rect::new(0.0, 0.0, 0.0, 0.0),
    };
    let mut harness = window(app);
    // The first frame already uses the container's inner width, not the window's.
    assert_eq!(harness.app.seen, 180.0);
    harness.frame();
    assert_eq!(
        harness.app.first.x, harness.app.second.x,
        "stacked vertically"
    );
    assert!(harness.app.second.y > harness.app.first.y);
    let builds = harness.app.builds;
    harness.frame();
    assert_eq!(harness.app.builds, builds + 1);
    harness.app.width = 360.0;
    harness.frame();
    assert_eq!(harness.app.seen, 340.0);
    harness.frame();
    assert_eq!(
        harness.app.first.y, harness.app.second.y,
        "laid out in a row"
    );
    assert!(harness.app.second.x > harness.app.first.x);
}

struct Shadowed(Style);

impl App for Shadowed {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().p(40).children(|ui| {
            ui.container(self.0).children(|_| {});
        });
    }
}

#[test]
fn an_outer_shadow_follows_its_own_geometry() {
    let base = Style::row().size(80, 40);
    let black = Color::hex(0);
    let expanded = base.box_shadow(BoxShadow::new(0, black).offset(8, 6).spread(4));
    let mut harness = window(Shadowed(expanded));
    let pixel = |h: &fui_test::Harness<Shadowed>, x, y| {
        let image = h.snapshot();
        image.pixels[(y * image.width + x) as usize] & 0xff_ffff
    };
    let page = pixel(&harness, 1, 1);
    assert_eq!(pixel(&harness, 80, 60), page, "no ink inside the empty box");
    assert_eq!(pixel(&harness, 131, 89), 0, "a sharp corner stays sharp");
    assert_eq!(pixel(&harness, 39, 60), page, "no ink on the opposite side");

    harness.app.0 = base.box_shadow(BoxShadow::new(0, black).offset(-12, -8).spread(-4));
    harness.frame();
    assert_eq!(pixel(&harness, 34, 55), 0, "negative x shifts left");
    assert_eq!(pixel(&harness, 80, 38), 0, "negative y shifts up");
    assert_eq!(pixel(&harness, 30, 55), page, "negative spread shrinks");

    harness.app.0 = expanded.shadow(0, 10, black);
    harness.frame();
    assert_eq!(pixel(&harness, 80, 85), 0, "legacy vertical offset");
    assert_eq!(pixel(&harness, 122, 60), page, "legacy replaces it");

    harness.app.0 = base.box_shadow(BoxShadow::new(6, black).offset(36, 40).spread(-20));
    harness.frame();
    assert_eq!(pixel(&harness, 100, 100), page, "collapsed caster");

    harness.app.0 = base;
    harness.frame();
    for shadow in [
        BoxShadow::new(6, black.alpha(0.0)),
        BoxShadow::new(0, black).spread(-2),
    ] {
        harness.app.0 = base.box_shadow(shadow);
        assert_eq!(harness.frame().damaged, 0.0, "no ink means no redraw");
    }
}
