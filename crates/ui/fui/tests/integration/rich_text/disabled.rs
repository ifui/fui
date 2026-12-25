//! 段落禁用后链接的可达性与焦点。

use super::*;

/// A link that the app disables while it has focus.
struct Disabling {
    disabled: bool,
    clicked: Option<u8>,
    enter: bool,
}

impl App for Disabling {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let clicked = ui
            .rich_text(|t| {
                t.text("See ");
                t.link("docs", 1);
            })
            .disabled(self.disabled)
            .clicked_key();
        self.clicked = clicked.or(self.clicked);
        self.enter |= ui.key_pressed(Key::Enter);
    }
}

#[test]
fn a_focused_link_disabled_with_its_paragraph_lets_enter_through() {
    let mut harness = window(Disabling {
        disabled: false,
        clicked: None,
        enter: false,
    });
    harness.key(Key::Tab);
    harness.key(Key::Enter);
    assert_eq!(
        (harness.app.clicked, harness.app.enter),
        (Some(1), false),
        "the link takes Enter"
    );
    harness.app = Disabling {
        disabled: true,
        clicked: None,
        enter: false,
    };
    harness.frame();
    harness.key(Key::Enter);
    assert_eq!(
        (harness.app.clicked, harness.app.enter),
        (None, true),
        "as a disabled button does"
    );
}
