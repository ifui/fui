//! 局部作用域主题绘制与开关颜色。

use super::*;

/// A checked box under the app's theme and one under a scoped accent, which also sets the app's
/// theme when `dark` and panics when `panics`.
struct Scoped {
    accent: Color,
    dark: bool,
    panics: bool,
    builds: u32,
    boxes: [Rect; 2],
}

impl App for Scoped {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.builds += 1;
        let mut on = true;
        self.boxes[0] = ui.checkbox(&mut on, "应用").response().rect();
        let scoped = ui.theme().with_accent(self.accent);
        ui.with_theme(scoped, |ui| {
            self.boxes[1] = ui.checkbox(&mut on, "局部").response().rect();
            if self.dark {
                ui.set_theme(still().1);
            }
            assert!(!self.panics, "the app panics within the scope");
        });
    }
}

#[test]
fn a_scoped_theme_paints_its_part_without_another_pass() {
    let (light, dark) = still();
    let mut harness = themed(
        light,
        Scoped {
            accent: Color::hex(0x16a34a),
            dark: false,
            panics: false,
            builds: 0,
            boxes: [Rect::new(0.0, 0.0, 0.0, 0.0); 2],
        },
    );
    // Above the check mark.
    let fill = |harness: &Harness<Scoped>, b: Rect| pixel(harness, b.x + 8.0, b.y + 2.0);
    assert_eq!(fill(&harness, harness.app.boxes[0]), light.accent);
    assert_eq!(fill(&harness, harness.app.boxes[1]), Color::hex(0x16a34a));

    // Only the scoped part changes, in a single pass.
    harness.app.accent = Color::hex(0x2563eb);
    harness.app.builds = 0;
    harness.frame();
    assert_eq!(harness.app.builds, 1);
    assert_eq!(fill(&harness, harness.app.boxes[0]), light.accent);
    assert_eq!(fill(&harness, harness.app.boxes[1]), Color::hex(0x2563eb));

    // Setting the app's theme within the scope applies to the harness.app.
    harness.app.dark = true;
    harness.frame();
    assert_eq!(corner(&harness), dark.background);
    assert_eq!(fill(&harness, harness.app.boxes[0]), dark.accent);

    // A context kept after a panic within the scope builds with the app's theme again.
    harness.app.accent = Color::hex(0xdc2626);
    harness.app.panics = true;
    let frame = std::panic::AssertUnwindSafe(|| harness.frame());
    assert!(std::panic::catch_unwind(frame).is_err());
    harness.app.panics = false;
    harness.frame();
    assert_eq!(fill(&harness, harness.app.boxes[0]), dark.accent);
}
