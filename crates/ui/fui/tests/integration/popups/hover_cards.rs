//! 悬停卡片开放、移入与键盘关闭。

use super::*;

#[derive(Default)]
struct Card {
    open: bool,
    viewport: Option<Rect>,
}

impl App for Card {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20)).children(|ui| {
            let name = ui.button("@ada").link().response();
            let shown = ui.hover_card(&name).children_with_viewport(|ui, view| {
                self.viewport = view;
                ui.button("关注");
            });
            self.open = shown.is_some();
        });
    }
}

#[test]
fn a_hover_card_opens_on_a_rest_and_stays_while_the_pointer_moves_into_it() {
    let mut harness = large(Card::default());
    let name = harness.get(Role::Button, "@ada").rect();
    harness.hover(Role::Button, "@ada");
    let out = harness.frame();
    assert!(
        !harness.app.open && out.wake.is_some(),
        "waits for the pointer to rest"
    );
    harness.advance(ms(700));
    assert!(harness.app.open);
    let follow = harness.get(Role::Button, "关注").rect();
    assert_eq!(harness.app.viewport.unwrap().intersect(follow), follow);
    // Across the gap between the name and the card, then on the card.
    harness.move_to((name.x + 2.0, name.bottom() + 1.0));
    assert!(harness.app.open, "a moment to cross the gap");
    harness.hover(Role::Button, "关注");
    harness.advance(ms(400));
    assert!(harness.app.open, "open while the pointer is on the card");
    harness.move_to((590.0, 390.0));
    harness.advance(ms(400));
    assert!(!harness.app.open, "closed once the pointer has left both");
}

#[test]
fn the_keyboard_opens_a_hover_card_and_escape_closes_it() {
    let mut harness = large(Card::default());
    harness.key(Key::Tab);
    assert!(harness.app.open, "focusing the trigger opens it at once");
    harness.key(Key::Tab);
    harness.advance(ms(1000));
    assert!(harness.app.open, "open while focus is in it");
    harness.key(Key::Escape);
    assert!(!harness.app.open);
    assert_eq!(
        harness.focused().unwrap().name(),
        Some("@ada"),
        "focus back on the trigger"
    );
    harness.advance(ms(1000));
    assert!(
        !harness.app.open,
        "stays closed while the trigger keeps focus"
    );
}
