//! 字号布局、强调色与派生令牌。

use super::*;

#[derive(Default)]
struct Text {
    button: Rect,
}

impl App for Text {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.text("文字");
        self.button = ui.button("确定").primary().response().rect();
    }
}

#[test]
fn font_size_changes_the_layout() {
    let mut harness = light(Text::default());
    harness.frame();
    let before = harness.app.button.y;
    harness.ctx.set_theme(Theme::light().with_font_size(28.0));
    harness.frame();
    harness.frame();
    assert!(
        harness.app.button.y > before,
        "{} → {}",
        before,
        harness.app.button.y
    );
}

#[test]
fn accent_reaches_the_painted_button() {
    let harness = themed(
        Theme::light().with_accent(Color::hex(0x16a34a)),
        Text::default(),
    );
    let (x, y) = (
        harness.app.button.x + 4.0,
        harness.app.button.y + harness.app.button.h / 2.0,
    );
    assert_eq!(pixel(&harness, x, y), Color::hex(0x16a34a));
}

#[test]
fn derived_tokens_follow_the_accent() {
    let yellow = Theme::light().with_accent(Color::hex(0xfacc15));
    assert_eq!(yellow.accent_foreground, Color::hex(0x000000));
    assert_eq!(
        yellow.ring,
        Color::hex(0xfacc15).alpha(Theme::light().ring.a)
    );
    assert_ne!(yellow.accent_hover, yellow.accent);
    let blue = Theme::dark().with_accent(Color::hex(0x2563eb));
    assert_eq!(blue.accent_foreground, Color::hex(0xffffff));

    let large = Theme::light().with_font_size(21.0);
    assert_eq!(
        (
            large.font_size_sm,
            large.font_size_heading,
            large.font_size_title
        ),
        (18.0, 27.0, 36.0)
    );
    // Integers are accepted.
    assert_eq!(Theme::light().with_font_size(21), large);
    assert_eq!(Theme::light().with_radius(12).radius, 12.0);
}
