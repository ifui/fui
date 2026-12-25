//! 文字缩放替换与主题切换只应用一次。

use super::*;

#[test]
fn switch_thumb_color_follows_theme_only_while_off() {
    use fui::accesskit::Role;

    #[derive(Default)]
    struct Switch {
        scoped_thumb: Option<Color>,
        on: bool,
    }

    impl App for Switch {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let mut theme = ui.theme();
            if let Some(color) = self.scoped_thumb {
                theme.switch_thumb_off = color;
            }
            ui.with_theme(theme, |ui| {
                ui.switch(&mut self.on, "Sync");
            });
        }
    }

    let base = Theme::dark();
    let mut h = themed(base, Switch::default());
    let rect = h.only(Role::Switch).rect();
    // At rest these sample the off and on thumb centers, respectively.
    let at = |h: &Harness<Switch>, x: f32| pixel(h, rect.x + x, rect.y + 10.0);
    let white = Color::hex(0xffffff);
    let pale = Color::hex(0xd8dfeb);
    assert_eq!(at(&h, 10.0), white);

    h.app.scoped_thumb = Some(pale);
    h.frame();
    assert_eq!((at(&h, 10.0), at(&h, 26.0)), (pale, base.border_strong));

    h.app.on = true;
    h.settle();
    h.app.scoped_thumb = None;
    assert_eq!(h.frame().damaged, 0.0);
    assert_eq!(at(&h, 26.0), base.accent_foreground);

    h.app.on = false;
    h.settle();
    h.ctx.set_theme(Theme {
        switch_thumb_off: pale,
        ..base
    });
    h.advance(Duration::from_millis(32));
    let mid = at(&h, 10.0);
    assert!(mid != white && mid != pale);
    h.settle();
    assert_eq!(at(&h, 10.0), pale);
}

#[test]
fn text_scales_replace_each_other_exactly() {
    let scales = [0.85, 1.0, 1.25, 1.5, 2.25];
    // Both platform sizes, and a denser theme.
    for base in [
        Theme::light().with_font_size(14),
        Theme::light().with_font_size(13),
        Theme::dark().compact(),
    ] {
        for from in scales {
            let scaled = base.with_text_scale(from);
            assert_eq!(scaled.with_text_scale(1.0), base, "{from}");
            for to in scales {
                assert_eq!(
                    scaled.with_text_scale(to),
                    base.with_text_scale(to),
                    "{from} {to}"
                );
            }
            // Sizes set on a scaled theme are at 1, and keep its scale.
            let built = (base.with_font_size(16), base.compact());
            assert_eq!(scaled.with_font_size(16), built.0.with_text_scale(from));
            assert_eq!(scaled.compact(), built.1.with_text_scale(from));
        }
    }
}

/// Records the theme a window shows, a scoped theme, and the height of text sized by the app.
#[derive(Default)]
struct Scaled {
    label: f32,
    shown: Option<Theme>,
    scoped: Option<Theme>,
    height: f32,
}

impl App for Scaled {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let shown = ui.theme();
        self.shown = Some(shown);
        let compact = Theme::light().with_font_size(14).compact();
        ui.with_theme(compact, |ui| self.scoped = Some(ui.theme()));
        let label = self.label;
        let (_, column) = ui.column().children_with_response(|ui| {
            ui.text("Label").text_size(label);
        });
        self.height = column.rect().h;
        // Passed back, the theme shown does not compound the scale.
        ui.set_theme(shown.with_accent(Color::hex(0x16a34a)));
    }
}

#[test]
fn the_text_size_scales_each_theme_once() {
    let base = Theme::light().with_font_size(14);
    let run = |scale: f32, label: f32| {
        let mut harness = themed(
            base,
            Scaled {
                label,
                ..Scaled::default()
            },
        );
        harness.ctx.set_system_text_scale(scale);
        for _ in 0..3 {
            harness.frame();
        }
        harness
    };
    let mut harness = run(1.5, 20.0);
    let shown = harness.app.shown.unwrap();
    assert_eq!((shown.font_size, shown.control_height), (21.0, 40.0));
    // A scoped theme is shown at the same scale.
    let scoped = harness.app.scoped.unwrap();
    assert_eq!((scoped.font_size, scoped.control_height), (21.0, 36.0));
    // 20 px of the app's grows as the theme's sizes do, to 27 px.
    assert_eq!(harness.app.height, run(1.0, 27.0).app.height);
    // A fixed scale of 1 ignores the system's.
    harness.ctx.set_text_scale(TextScale::Fixed(1.0));
    assert_eq!(harness.ctx.theme().font_size, 14.0);
}
