//! 次级按下、禁用焦点请求与不可用按钮。

use super::*;

#[test]
fn a_secondary_press_on_a_part_is_one_on_the_widget() {
    #[derive(Default)]
    struct Month {
        date: Option<fui::Date>,
        rect: fui::Rect,
        pressed: bool,
    }
    impl App for Month {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let calendar = ui.calendar(&mut self.date).response();
            self.rect = calendar.rect();
            self.pressed |= calendar.secondary_clicked();
        }
    }
    let mut harness = window(Month::default());
    harness.secondary_click_at(rect_center(harness.app.rect));
    assert!(harness.app.pressed);
}

#[test]
fn a_disabled_focus_request_neither_steals_focus_nor_waits_for_enable() {
    #[derive(Clone, Copy)]
    enum Request {
        Previous,
        Current,
        Both,
    }

    #[derive(Default)]
    struct Page {
        disabled: bool,
        ask: Option<Request>,
        targets: Option<(Response, Response)>,
    }

    impl App for Page {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let ask = self.ask.take();
            if let Some((first, target)) = self.targets {
                match ask {
                    Some(Request::Previous) => ui.focus(&target),
                    Some(Request::Both) => {
                        ui.focus(&first);
                        ui.focus(&target);
                    }
                    _ => {}
                }
            }
            let first = ui.button("A").response();
            let target = ui.button("D").disabled(self.disabled).response();
            if matches!(ask, Some(Request::Current)) {
                ui.focus(&target);
            }
            self.targets = Some((first, target));
        }
    }

    let mut harness = window(Page::default());
    harness.key(Key::Tab);
    assert_eq!(harness.focused().unwrap().name(), Some("A"));
    for ask in [Request::Previous, Request::Current] {
        harness.app.disabled = true;
        harness.app.ask = Some(ask);
        harness.frame();
        assert_eq!(harness.focused().unwrap().name(), Some("A"));
        harness.app.disabled = false;
        harness.frame();
        assert_eq!(harness.focused().unwrap().name(), Some("A"));
    }

    harness.app.ask = Some(Request::Current);
    harness.frame();
    assert_eq!(harness.focused().unwrap().name(), Some("D"));
    // Both requests precede declaration: dropping D must not also discard the queued A.
    harness.app.disabled = true;
    harness.app.ask = Some(Request::Both);
    harness.frame();
    assert_eq!(harness.focused().unwrap().name(), Some("A"));
}

#[test]
fn an_unavailable_button_can_keep_focus_but_cannot_be_activated() {
    use fui::accesskit::{Action, ActionRequest, TreeId};

    #[derive(Default)]
    struct Page {
        disabled: bool,
        below_fold: bool,
        skip_disabled: bool,
        stop: Option<Response>,
        clicks: u32,
    }

    impl App for Page {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.button("Before");
            ui.button("Ordinary").disabled(true);
            ui.button("Skip").disabled(true).focusable_when_disabled(true).tab_stop(false);
            let (stop, area) = ui.scroll().w_fill().h(96).children_with_response(|ui| {
                if self.below_fold {
                    ui.column().h(180).children(|_| {});
                }
                ui.button("Stop")
                    .disabled(self.disabled)
                    .focusable_when_disabled(!self.skip_disabled)
                    .tab_stop(!self.below_fold)
                    .tooltip("Nothing is playing")
                    .response()
            });
            if self.below_fold {
                ui.set_scroll_offset(&area, 0);
            }
            self.stop = Some(stop);
            self.clicks += u32::from(stop.clicked());
            ui.button("After");
        }
    }

    let mut h = window(Page::default());
    h.key(Key::Tab);
    assert_eq!(h.focused().unwrap().name(), Some("Before"));
    h.key(Key::Tab);
    assert!(h.app.stop.unwrap().focused());
    let id = h.get(Role::Button, "Stop").id;
    let request = |action| ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node: id,
        data: None,
    };
    // A click accepted by the previous accessibility tree must not activate the now-disabled button.
    assert!(h.ctx.accessibility_action(request(Action::Click)));
    h.app.disabled = true;
    h.frame();
    let stop = h.get(Role::Button, "Stop");
    assert!(h.app.stop.unwrap().focused() && !h.app.stop.unwrap().lost_focus());
    assert!(stop.node.is_disabled());
    assert_eq!(stop.node.description(), Some("Nothing is playing"));
    assert!(stop.node.supports_action(Action::Focus));
    assert!(!stop.node.supports_action(Action::Click));
    assert_eq!(h.all(Role::Tooltip).len(), 1);
    assert!(!h.ctx.accessibility_action(request(Action::Click)));
    for key in [Key::Enter, Key::Space] {
        h.key(key);
    }
    assert_eq!(h.focused().unwrap().id, id);
    h.key(Key::Tab);
    assert_eq!(h.focused().unwrap().name(), Some("After"));
    h.hold_shift(true);
    h.key(Key::Tab);
    h.hold_shift(false);
    assert_eq!(h.focused().unwrap().id, id);
    // The pointer cannot focus or activate the disabled button.
    h.key(Key::Tab);
    h.click(Role::Button, "Stop");
    assert_ne!(h.focused().map(|f| f.id), Some(id));
    assert_eq!(h.app.clicks, 0);

    // A request accepted from the old tree must not focus a target that just opted out.
    assert!(h.ctx.accessibility_action(request(Action::Focus)));
    h.app.skip_disabled = true;
    h.frame();
    assert_ne!(h.focused().map(|f| f.id), Some(id));

    // Assistive focus reveals a target beyond the viewport, even if Tab skips it.
    h.app.skip_disabled = false;
    h.app.below_fold = true;
    h.frame();
    let bottom = h.get(Role::Button, "After").rect().y;
    assert!(h.get(Role::Button, "Stop").rect().y >= bottom);
    assert!(h.ctx.accessibility_action(request(Action::Focus)));
    h.frame();
    let focused = h.focused().unwrap();
    assert_eq!(focused.id, id);
    let rect = focused.rect();
    assert!(
        rect.y >= bottom - 96.0 && rect.bottom() <= bottom,
        "{rect:?}"
    );
    h.app.disabled = false;
    h.frame();
    h.key(Key::Enter);
    assert_eq!(h.app.clicks, 1);
}
