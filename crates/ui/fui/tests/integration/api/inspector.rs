//! 焦点检查器传递、变更原因与覆盖绘制。

use super::*;

struct Focus {
    on: bool,
}

impl App for Focus {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.inspect_focus(self.on);
        ui.button("One");
        ui.button("Two");
    }
}

#[test]
fn the_focus_inspector_keeps_the_widgets_focus_passed_through() {
    let mut harness = window(Focus { on: false });
    assert!(harness.ctx.focus_history().is_empty(), "off by default");

    harness.app.on = true;
    harness.frame();
    let one = harness.get(Role::Button, "One").center();
    harness.click_at(one);
    let two = harness.get(Role::Button, "Two").center();
    harness.click_at(two);
    let history = harness.ctx.focus_history();
    assert_eq!(history.len(), 2, "{history:?}");
    assert_ne!(history[0].id, history[1].id, "each widget focused is kept");
    assert!(
        history.iter().all(|change| change.via == FocusVia::Other),
        "a press is not Tab: {history:?}"
    );
}

#[test]
fn the_focus_inspector_says_what_moved_focus() {
    let mut harness = window(Focus { on: true });
    harness.frame();
    harness.key(Key::Tab);
    harness.key(Key::Tab);
    harness.shortcut(Shortcut::new(Key::Tab).shift());
    let history = harness.ctx.focus_history();
    assert_eq!(history.len(), 3, "{history:?}");
    assert_eq!(history[0].via, FocusVia::Tab);
    assert_eq!(history[1].via, FocusVia::Tab);
    assert_eq!(history[2].via, FocusVia::BackTab);
    assert_eq!(history[0].id, history[2].id, "Shift+Tab goes back");
}

fn focus_shot(on: bool) -> Vec<u32> {
    let mut harness = window(Focus { on });
    let one = harness.get(Role::Button, "One").center();
    harness.click_at(one);
    harness.frame();
    harness.snapshot().pixels.clone()
}

#[test]
fn the_focus_inspector_draws_over_the_focused_widget() {
    assert_ne!(
        focus_shot(false),
        focus_shot(true),
        "the inspector draws over the frame"
    );
}

#[test]
fn turning_the_focus_inspector_off_paints_over_it() {
    let mut harness = window(Focus { on: true });
    let one = harness.get(Role::Button, "One").center();
    harness.click_at(one);
    harness.frame();
    harness.app.on = false;
    harness.frame();
    assert_eq!(
        harness.snapshot().pixels,
        focus_shot(false),
        "what the inspector drew is painted over"
    );
}
