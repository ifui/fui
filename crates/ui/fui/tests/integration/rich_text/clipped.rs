//! 被省略号截断的链接不可达。

use super::*;

/// Text that does not fit, ending in a link.
struct Cut {
    width: f32,
    clicked: Option<u8>,
}

impl App for Cut {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20).w(self.width)).children(|ui| {
            let clicked = ui
                .rich_text(|t| {
                    t.text("A line much too long to fit in a narrow column, and then ");
                    t.link("hidden", 9);
                })
                .truncate()
                .clicked_key();
            self.clicked = clicked.or(self.clicked);
        });
    }
}

#[test]
fn a_link_cut_off_by_the_ellipsis_cannot_be_reached() {
    let mut harness = window(Cut {
        width: 600.0,
        clicked: None,
    });
    let focused =
        |harness: &Harness<Cut>| harness.focused().and_then(|e| e.name().map(str::to_owned));
    // Shown in full, it is a link like any other.
    harness.key(Key::Tab);
    assert_eq!(focused(&harness).as_deref(), Some("hidden"));
    // Cut off while focused: focus leaves it, and screen readers no longer list it.
    harness.app.width = 200.0;
    harness.frame();
    harness.frame();
    assert_eq!(focused(&harness), None);
    assert!(harness.all(Role::Link).is_empty());
    harness.key(Key::Enter);
    harness.key(Key::Tab);
    harness.key(Key::Enter);
    assert_eq!(focused(&harness), None);
    assert_eq!(harness.app.clicked, None);
}
