//! 明暗主题选择、同帧点击切换与无输入重建。

use super::*;

#[test]
fn appearance_selects_between_the_two_themes() {
    let mut ctx = Context::new(Theme::light());
    ctx.set_themes(Theme::light(), Theme::dark());
    assert!(!ctx.theme().is_dark());

    ctx.set_system_dark(true);
    assert!(ctx.theme().is_dark());
    ctx.set_appearance(Appearance::Light);
    assert!(!ctx.theme().is_dark());
    ctx.set_appearance(Appearance::Dark);
    ctx.set_system_dark(false);
    assert!(ctx.theme().is_dark());

    // A single theme ignores the appearance.
    let green = Theme::light().with_accent(Color::hex(0x16a34a));
    ctx.set_theme(green);
    assert_eq!(*ctx.theme(), green);
    ctx.set_appearance(Appearance::Light);
    assert_eq!(*ctx.theme(), green);
}

#[test]
fn appearance_set_by_a_click_applies_to_the_same_frame() {
    let mut harness = light(Toggle::default());
    let (light, dark) = still();
    harness.ctx.set_themes(light, dark);
    harness.frame();
    assert_eq!(corner(&harness), light.background);

    let at = (harness.app.button.x + 4.0, harness.app.button.y + 4.0);
    harness.click_at(at);
    assert!(
        harness.app.dark_at_top,
        "content before the button is still built with the old theme"
    );
    assert_eq!(corner(&harness), dark.background);
}

#[test]
fn theme_set_without_input_rebuilds_within_the_frame() {
    let mut harness = light(Toggle::default());
    let (light, dark) = still();
    harness.ctx.set_themes(light, dark);
    harness.frame();
    harness.app.switch = true;
    harness.frame();
    assert!(harness.app.dark_at_top);
    assert_eq!(corner(&harness), dark.background);
}
