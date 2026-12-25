//! 从右到左段落从右侧开始。

use super::*;

/// A right-to-left paragraph with a link in each direction.
struct Hebrew {
    clicked: Option<u8>,
}

impl App for Hebrew {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20).w(360)).children(|ui| {
            let clicked = ui
                .rich_text(|t| {
                    t.text("שלום ");
                    t.link("עולם", 1);
                    t.text(" and ");
                    t.link("world", 2);
                })
                .w_fill()
                .selectable()
                .clicked_key();
            self.clicked = clicked.or(self.clicked);
        });
    }
}

#[test]
fn a_right_to_left_paragraph_starts_at_the_right() {
    let mut harness = window(Hebrew { clicked: None });
    let (px0, y0, px1, y1) = bounds(&harness.only(Role::Label).node);
    let (x0, _, x1, _) = bounds(&harness.get(Role::Link, "עולם").node);
    let (wx0, _, wx1, _) = bounds(&harness.get(Role::Link, "world").node);
    // The first word is at the right edge and the Hebrew link left of it; the Latin words come
    // last, leftmost.
    assert!(
        x1 < px1 - 20.0,
        "the link ({x0}–{x1}) is left of the first word"
    );
    assert!(
        wx1 < x0,
        "world ({wx0}–{wx1}) is left of the Hebrew link ({x0}–{x1})"
    );
    assert!(wx0 > px0, "the line ends on the left");
    harness.click_at(harness.get(Role::Link, "עולם").center());
    assert_eq!(harness.app.clicked, Some(1));
    harness.click_at(harness.get(Role::Link, "world").center());
    assert_eq!(harness.app.clicked, Some(2));
    // Dragging from the right edge over the first word selects the logical start.
    let y = ((y0 + y1) / 2.0) as f32;
    harness.press_at((px1 as f32 - 1.0, y));
    harness.move_to((x1 as f32 + 2.0, y));
    harness.release();
    let copied = harness.key(Key::Copy).clipboard.unwrap_or_default();
    assert_eq!(copied.trim_end(), "שלום");
}
