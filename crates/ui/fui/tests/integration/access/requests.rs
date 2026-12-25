//! 帧前请求、顺序、焦点切换、点击合并与对话框丢弃。

use super::*;

/// Pairs of controls for requests queued before one frame.
struct Pair {
    sliders: [f64; 2],
    text: [String; 2],
    clicks: [u32; 2],
}

impl App for Pair {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().gap(8).children(|ui| {
            for (i, value) in self.sliders.iter_mut().enumerate() {
                ui.slider(value, 0.0..=10.0).step(1.0).aria_label(format!("Slider {i}"));
            }
            for (i, text) in self.text.iter_mut().enumerate() {
                ui.text_input(text).aria_label(format!("Text {i}"));
            }
            for (i, clicks) in self.clicks.iter_mut().enumerate() {
                *clicks += u32::from(ui.button(format!("Button {i}")).clicked());
            }
        });
    }
}

fn pair() -> Harness<Pair> {
    let pair = Pair {
        sliders: [2.0, 6.0],
        text: ["old 0".into(), "old 1".into()],
        clicks: [0, 0],
    };
    sized(pair, 400.0, 320.0)
}

/// Sends `action` to the node labeled `label`.
fn request(ctx: &mut Context, label: &str, action: Action, data: Option<ActionData>) {
    let nodes = ctx.accessibility().nodes;
    let (target_node, _) = nodes
        .iter()
        .find(|(_, n)| n.label() == Some(label))
        .unwrap_or_else(|| panic!("no {label}"));
    let request = ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node: *target_node,
        data,
    };
    assert!(ctx.accessibility_action(request), "{label}");
}

#[test]
fn requests_queued_before_a_frame_each_reach_their_target() {
    let mut harness = pair();
    request(&mut harness.ctx, "Slider 0", Action::Increment, None);
    request(&mut harness.ctx, "Slider 1", Action::Increment, None);
    for i in 0..2 {
        let value = Some(ActionData::Value(format!("new {i}").into()));
        request(
            &mut harness.ctx,
            &format!("Text {i}"),
            Action::SetValue,
            value,
        );
    }
    request(&mut harness.ctx, "Button 0", Action::Click, None);
    request(&mut harness.ctx, "Button 1", Action::Click, None);
    // Six requests, one per pass: they may take a second frame.
    assert!(harness.frame().repaint);
    harness.frame();
    assert_eq!(harness.app.sliders, [3.0, 7.0]);
    assert_eq!(harness.app.text, ["new 0", "new 1"]);
    assert_eq!(harness.app.clicks, [1, 1]);
}

#[test]
fn a_step_then_a_focus_elsewhere_steps_the_first_control() {
    let mut harness = pair();
    request(&mut harness.ctx, "Slider 0", Action::Increment, None);
    request(&mut harness.ctx, "Text 1", Action::Focus, None);
    harness.frame();
    assert_eq!(harness.app.sliders, [3.0, 6.0]);
    assert_eq!(harness.focused().unwrap().name(), Some("Text 1"));
}

#[test]
fn requests_beyond_a_frame_carry_over_in_order() {
    let mut harness = pair();
    for _ in 0..4 {
        request(&mut harness.ctx, "Slider 0", Action::Increment, None);
        request(&mut harness.ctx, "Slider 1", Action::Decrement, None);
    }
    harness.settle();
    assert_eq!(harness.app.sliders, [6.0, 2.0]);
    assert_eq!(harness.focused().unwrap().name(), Some("Slider 1"));
}

#[test]
fn typed_text_reaches_the_focused_field_before_a_request_moves_focus() {
    let mut harness = pair();
    request(&mut harness.ctx, "Text 0", Action::Focus, None);
    harness.frame();
    harness.ctx.input.text.push('!');
    request(&mut harness.ctx, "Text 1", Action::Focus, None);
    harness.frame();
    assert_eq!(harness.app.text, ["old 0!", "old 1"]);
    assert_eq!(harness.focused().unwrap().name(), Some("Text 1"));
}

#[test]
fn a_pointer_click_and_a_requested_click_in_one_frame_both_count() {
    let mut harness = pair();
    harness.press_at(harness.get(Role::Button, "Button 0").center());
    request(&mut harness.ctx, "Button 1", Action::Click, None);
    harness.release();
    assert_eq!(harness.app.clicks, [1, 1]);
}

#[test]
fn a_request_behind_a_dialog_an_earlier_one_opened_is_dropped() {
    #[derive(Default)]
    struct Confirm {
        behind: u32,
    }
    impl App for Confirm {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            if ui.button("Delete").clicked() {
                ui.open_dialog("confirm");
            }
            self.behind += u32::from(ui.button("Behind").clicked());
            ui.dialog("confirm").title("Delete the file?").children(|ui| {
                ui.text("It cannot be restored.");
            });
        }
    }
    let mut harness = sized(Confirm::default(), 400.0, 320.0);
    request(&mut harness.ctx, "Delete", Action::Click, None);
    request(&mut harness.ctx, "Behind", Action::Click, None);
    harness.frame();
    harness.frame();
    harness.only(Role::Dialog);
    assert_eq!(harness.app.behind, 0);
}
