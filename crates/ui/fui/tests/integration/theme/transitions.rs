//! 主题淡入、每帧设置与跨平台字号。

use super::*;

#[test]
fn a_new_theme_fades_in_once_something_is_shown() {
    let mut harness = light(Toggle::default());
    harness.ctx.set_themes(Theme::light(), Theme::dark());
    harness.frame();
    harness.app.switch = true;
    let frame = Duration::from_millis(16);
    assert!(
        harness.advance(frame).repaint,
        "asks for the next frames of the fade"
    );
    let mut seen = Vec::new();
    while harness.advance(frame).repaint {
        seen.push(corner(&harness));
        assert!(seen.len() < 60, "the fade ends");
    }
    let (light, dark) = (Theme::light().background, Theme::dark().background);
    assert!(
        seen.iter().any(|&c| c != light && c != dark),
        "in between on the way: {seen:?}"
    );
    assert_eq!(corner(&harness), dark);
    assert_eq!(*harness.ctx.theme(), Theme::dark());
}

#[test]
fn a_theme_set_every_frame_still_arrives() {
    // Setting the same theme again must not start its fade over.
    struct Every(bool);
    impl App for Every {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            if self.0 {
                ui.set_theme(Theme::dark());
            }
            ui.text("x");
        }
    }
    let mut harness = light(Every(false));
    harness.app.0 = true;
    harness.frame();
    harness.advance(Duration::from_secs(1));
    assert_eq!(*harness.ctx.theme(), Theme::dark());
}

#[test]
fn a_set_font_size_is_the_same_on_every_platform() {
    let sizes = |t: Theme| {
        let fonts = (
            t.font_size,
            t.font_size_sm,
            t.font_size_heading,
            t.font_size_title,
        );
        let heights = (
            t.control_height_sm,
            t.control_height,
            t.control_height_lg,
            t.row_height,
        );
        (fonts, heights)
    };
    let heights = (24.0, 32.0, 40.0, 28.0);
    let standard = sizes(Theme::light().with_font_size(14));
    assert_eq!(standard, ((14.0, 12.0, 18.0, 24.0), heights));
    let mac = sizes(Theme::dark().with_font_size(13));
    assert_eq!(
        mac,
        ((13.0, 11.0, 17.0, 22.0), heights),
        "smaller text keeps the controls"
    );
    let default = sizes(Theme::light());
    assert!(default == standard || default == mac, "{default:?}");
}
