//! 拖过阈值重排标签、取消拖拽与拖出窗口。

use super::*;

#[test]
fn dragging_past_threshold_reorders_tabs_and_suppresses_click() {
    let mut harness = sized(TabsApp::default(), 500.0, 200.0);
    let from = harness.get(Role::Button, "main.rs").center();
    let to = harness.get(Role::Button, "Cargo.toml").center();

    // A small movement still clicks.
    harness.press_at(from);
    harness.move_to((from.0 + 2.0, from.1));
    harness.release();
    assert_eq!(harness.app.clicks, 1);
    assert_eq!(harness.app.tabs, ["main.rs", "lib.rs", "Cargo.toml"]);

    // Drag past threshold onto Cargo.toml: cursor becomes Grabbing, target hovers, drop reorders,
    // and source click is suppressed.
    harness.press_at(from);
    let out = harness.move_to(to);
    assert_eq!(out.cursor, CursorIcon::Grabbing);
    assert_eq!(harness.app.hovered_target, Some(2));
    let (rx, ry) = harness.app.last_relative.expect("normalized relative coords");
    assert!((0.3..=0.7).contains(&rx) && (0.3..=0.7).contains(&ry));

    harness.release();
    assert_eq!(harness.app.clicks, 1, "drag release does not fire click");
    assert_eq!(harness.app.tabs, ["lib.rs", "Cargo.toml", "main.rs"]);
}

#[derive(Default)]
struct InDialog {
    name: String,
    opened: bool,
    dropped: bool,
}

impl App for InDialog {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if !std::mem::replace(&mut self.opened, true) {
            ui.open_dialog("move");
        }
        ui.dialog("move").title("Move").children(|ui| {
            let card = ui.button("Card").response();
            ui.drag_source(&card, || 1_u8);
            ui.text_input(&mut self.name).w(200);
            let bin = ui.button("Bin").response();
            self.dropped |= ui.drop_target::<u8>(&bin).drop().is_some();
        });
    }
}

#[test]
fn escape_cancels_a_drag_and_leaves_the_dialog_it_is_in() {
    let mut harness = window(InDialog::default());
    let (card, bin) = (
        harness.get(Role::Button, "Card").center(),
        harness.get(Role::Button, "Bin").center(),
    );
    harness.press_at(card);
    let field = harness.only(Role::TextInput).center();
    assert_eq!(
        harness.move_to(field).cursor,
        CursorIcon::Grabbing,
        "over a text field too"
    );
    harness.key(Key::Escape);
    harness.release_at(bin);
    let open = !harness.all(Role::Dialog).is_empty();
    assert!(open && !harness.app.dropped);
}

#[test]
fn releasing_outside_window_triggers_detach() {
    let mut harness = sized(TabsApp::default(), 500.0, 200.0);
    let from = harness.get(Role::Button, "lib.rs").center();

    harness.press_at(from);
    // Move past threshold, then outside the window bounds.
    harness.move_to((-20.0, 50.0));
    assert!(harness.app.outside_dragging);

    harness.release();
    assert_eq!(harness.app.detached, Some("lib.rs"));
    assert_eq!(harness.app.tabs, ["main.rs", "Cargo.toml"]);
}
