//! 提示气泡的延迟、方向、内容、按下隐藏与键盘触发。

use super::*;

#[test]
fn tooltips_wait_before_appearing() {
    let mut harness = large(Tip::default());
    let out = harness.hover(Role::Button, "保存");
    let wake = out.wake.expect("asks for a frame at the time the tooltip is due");
    assert!(wake > harness.now());
    harness.advance(ms(48));
    assert!(tip_rect(&harness).is_none(), "not before the delay");
    harness.advance(ms(400));
    assert!(tip_rect(&harness).is_some(), "after the delay");
    let button = harness.get(Role::Button, "保存").rect();
    let tip = tip_rect(&harness).expect("shown after the delay");
    assert!(
        tip.y > button.bottom(),
        "below the button: {tip:?}, {button:?}"
    );
    assert!(
        (tip.x - button.x).abs() < 0.5,
        "starts where the button starts: {tip:?}, {button:?}"
    );
}

#[test]
fn plain_text_shows_its_tooltip() {
    // So does a paragraph, on its text.
    for paragraph in [false, true] {
        let mut harness = large(Tip::default());
        let (history, label) = (
            harness.get(Role::Label, "见保存记录"),
            harness.get(Role::Label, "未保存"),
        );
        harness.move_to(match paragraph {
            true => (history.rect().x + 3.0, history.center().1),
            false => label.center(),
        });
        harness.advance(ms(400));
        assert!(tip_rect(&harness).is_some(), "{paragraph}");
        // The paragraph still leaves its link to the pointer.
        harness.click_at(harness.only(Role::Link).center());
        assert!(harness.app.followed);
    }
}

#[test]
fn a_tooltip_can_keep_its_label_anchor_when_a_switch_has_focus() {
    const HELP: &str = "Keeps this device up to date";
    #[derive(Default)]
    struct Settings {
        sync: bool,
        row_clicks: u32,
        use_description: bool,
        offset: f32,
        overlap: bool,
        cover_clicked: bool,
        text: String,
    }
    impl App for Settings {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let ((label, control, input), row) =
                ui.column().p(40).gap(60).children_with_response(|ui| {
                    let label = ui.text("Sync").offset(0, self.offset).response();
                    if self.overlap {
                        self.cover_clicked |=
                            ui.button("Cover").absolute().top(40).left(40).clicked();
                    }
                    let mut control = ui.switch(&mut self.sync, "").aria_label("Sync");
                    if self.use_description {
                        control = control.aria_description("Only on Wi-Fi");
                    }
                    let control = control.response();
                    let input = ui.text_input(&mut self.text).placeholder("Name").response();
                    (label, control, input)
                });
            self.row_clicks += u32::from(row.clicked());
            ui.tooltip_with(&label, HELP).focus_trigger(&control).side(Side::Top);
            // Use another anchor for the editable control, so each tip has one clear owner.
            let input_label = ui.text("Name help").absolute().top(48).left(176).response();
            ui.tooltip_with(&input_label, "Your display name").focus_trigger(&input);
        }
    }

    let mut h = sized(Settings::default(), 300.0, 240.0);
    let label = h.get(Role::Label, "Sync");
    let control = |h: &Harness<Settings>| h.get(Role::Switch, "Sync");
    assert_eq!(control(&h).node.description(), Some(HELP));
    assert_eq!(label.node.description(), None);
    h.hover(Role::Label, "Sync");
    h.advance(ms(150));
    let tip = h.only(Role::Tooltip).rect();
    assert!(tip.bottom() <= label.rect().y);
    assert_eq!(tip.x, label.rect().x);
    h.click_at(label.center());
    assert_eq!(h.app.row_clicks, 1, "press reaches the row");

    h.key(Key::Tab);
    assert_eq!(h.focused().unwrap().id, control(&h).id);
    assert_eq!(h.only(Role::Tooltip).rect(), tip);
    h.key(Key::Escape);
    h.move_to(label.center());
    h.advance(ms(150));
    assert!(tip_rect(&h).is_none(), "stays closed with focus held");
    assert_eq!(h.focused().unwrap().id, control(&h).id);
    h.click_at((290.0, 230.0));
    h.app.use_description = true;
    h.key(Key::Tab);
    assert_eq!(h.only(Role::Tooltip).rect(), tip);
    h.key(Key::Space);
    assert!(h.app.sync);
    assert!(tip_rect(&h).is_none(), "activation closes the tooltip");
    assert_eq!(control(&h).node.description(), Some("Only on Wi-Fi"));

    h.key(Key::Tab);
    assert_eq!(h.focused().unwrap().node.role(), Role::TextInput);
    let input_tip = h.only(Role::Tooltip).rect();
    h.ctx.input.push_key(Key::Space);
    h.ctx.input.text.push(' ');
    h.frame();
    assert_eq!(h.app.text, " ");
    assert_eq!(h.only(Role::Tooltip).rect(), input_tip);

    h.hold_shift(true);
    h.key(Key::Tab);
    h.hold_shift(false);
    assert_eq!(h.only(Role::Tooltip).rect(), tip);
    h.app.offset = 280.0;
    h.frame();
    assert!(tip_rect(&h).is_none(), "the anchor is outside the window");
    h.app.offset = 0.0;
    h.frame();
    assert_eq!(h.only(Role::Tooltip).rect(), tip);

    h.app.overlap = true;
    h.frame();
    h.click_at(label.center());
    assert!(h.app.cover_clicked, "a later button keeps its click");
    h.move_to((290.0, 230.0));
    h.move_to(label.center());
    h.advance(ms(150));
    assert!(tip_rect(&h).is_none(), "the cover also blocks label hover");
}

#[test]
fn a_tooltip_goes_on_the_side_and_alignment_asked_for() {
    let mut harness = large(Configured {
        side: Side::Top,
        align: Align::End,
        pad: 160.0,
        ..Configured::default()
    });
    harness.hover(Role::Button, "保存");
    harness.advance(ms(400));
    let button = harness.get(Role::Button, "保存").rect();
    let tip = tip_rect(&harness).expect("shown after the delay");
    assert!(
        tip.bottom() < button.y,
        "above the button: {tip:?}, {button:?}"
    );
    assert!(
        (tip.right() - button.right()).abs() < 0.5,
        "ends where the button ends: {tip:?}, {button:?}"
    );
}

#[test]
fn a_tooltip_shows_declared_content_and_keeps_its_text_for_assistive_technology() {
    let mut harness = large(Configured {
        content: true,
        ..Configured::default()
    });
    harness.hover(Role::Button, "保存");
    harness.advance(ms(400));
    let tip = tip_rect(&harness).expect("shown after the delay");
    let title = harness.get(Role::Label, "保存").rect();
    let detail = harness.get(Role::Label, DETAIL).rect();
    assert!(
        tip.y <= title.y && title.bottom() <= detail.y && detail.bottom() <= tip.bottom(),
        "one line over the other, in the tooltip: {title:?}, {detail:?}, {tip:?}"
    );
    assert!(tip.w <= 320.0, "a long line wraps: {tip:?}");
    let (target, inside) = (
        harness.get(Role::Button, "保存"),
        harness.get(Role::Button, "打开"),
    );
    assert_eq!(target.node.description(), Some("保存到磁盘"));
    assert!(
        inside.node.is_disabled(),
        "a tooltip is to read, not to click"
    );
}

#[test]
fn a_tooltip_waits_for_its_own_delay_even_after_another_tooltip() {
    let mut harness = large(Pair);
    harness.hover(Role::Button, "保存");
    harness.advance(ms(400));
    assert!(
        tip_rect(&harness).is_some(),
        "the default one shows after its wait"
    );
    harness.hover(Role::Button, "关闭");
    let hover_at = harness.now();
    let out = harness.advance(ms(300));
    assert!(
        tip_rect(&harness).is_none(),
        "not at the default delay, nor quickly after another"
    );
    assert_eq!(out.wake, Some(hover_at + ms(600)), "wakes when due");
    harness.advance(ms(350));
    assert!(
        tip_rect(&harness).is_some(),
        "shown once its delay has passed"
    );
}

#[test]
fn a_press_hides_the_tooltip_until_the_pointer_leaves() {
    let mut harness = large(Tip::default());
    // Clicked as soon as the pointer arrives, as a button that opens a popover is.
    harness.click(Role::Button, "保存");
    harness.advance(ms(400));
    assert!(
        tip_rect(&harness).is_none(),
        "hidden over the popup the press opened"
    );
    harness.move_to((590.0, 390.0));
    harness.hover(Role::Button, "保存");
    harness.advance(ms(400));
    assert!(
        tip_rect(&harness).is_some(),
        "back once the pointer has left and returned"
    );
}

#[test]
fn keyboard_focus_shows_the_tooltip_and_escape_closes_it_before_the_dialog() {
    #[derive(Default)]
    struct InDialog {
        open: bool,
        opened: bool,
        focused: bool,
        at: Option<fui::Time>,
    }
    impl App for InDialog {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            if !std::mem::replace(&mut self.opened, true) {
                ui.open_dialog("d");
            }
            ui.dialog("d").title("对话框").children(|ui| {
                // The keyboard goes to a part of it, not to the widget's own id.
                let time = ui.time_input(&mut self.at).tooltip("保存到磁盘");
                self.focused = time.response().focused();
            });
            self.open = ui.is_dialog_open("d");
        }
    }

    let mut harness = large(InDialog::default());
    while !harness.app.focused {
        harness.key(Key::Tab);
    }
    assert!(tip_rect(&harness).is_some(), "at once, without the pointer");
    harness.key(Key::Escape);
    assert!(
        tip_rect(&harness).is_none() && harness.app.open,
        "the tooltip closes first"
    );
    harness.key(Key::Escape);
    assert!(!harness.app.open);
}
