//! 禁用作用域忽略指针与键盘，启用后恢复。

use super::*;

/// `off` disables the group; one more checkbox is disabled by itself.
#[derive(Default)]
struct Locked {
    off: bool,
    name: String,
    agree: bool,
    plan: u8,
    volume: f64,
    fruit: usize,
    amount: f64,
    clicks: u32,
    alone: bool,
}

impl App for Locked {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20).gap(10).w(360)).children(|ui| {
            ui.container(Style::default()).disabled(self.off).children(|ui| {
                ui.text_input(&mut self.name).placeholder("名字");
                ui.checkbox(&mut self.agree, "同意");
                ui.radio(&mut self.plan, 1, "专业");
                ui.slider(&mut self.volume, 0.0..=10.0);
                ui.select(&mut self.fruit, &[(0, "苹果"), (1, "香蕉")]);
                ui.number_input(&mut self.amount, 0.0..=10.0);
                let submit = ui.button("提交").focusable_when_disabled(true);
                self.clicks += u32::from(submit.clicked());
            });
            ui.checkbox(&mut self.alone, "单独停用").disabled(true);
        });
    }
}

#[test]
fn a_disabled_scope_ignores_pointer_and_keyboard() {
    let mut harness = sized(
        Locked {
            off: true,
            ..Locked::default()
        },
        400.0,
        500.0,
    );
    let roles = [
        Role::TextInput,
        Role::CheckBox,
        Role::RadioButton,
        Role::Slider,
        Role::ComboBox,
        Role::Button,
    ];
    for role in roles {
        let first = harness.all(role).swap_remove(0);
        assert!(
            first.node.is_disabled(),
            "{role:?} should be marked disabled"
        );
        harness.click_at(first.center());
    }
    for _ in 0..4 {
        harness.key(Key::Tab);
        assert!(harness.focused().is_none());
        harness.ctx.input.keys.push(Key::Space);
        harness.type_text("x");
    }
    let app = &harness.app;
    assert_eq!((app.name.as_str(), app.agree, app.plan), ("", false, 0));
    assert_eq!(
        (app.volume, app.fruit, app.amount, app.clicks),
        (0.0, 0, 0.0, 0)
    );
    assert!(
        !app.alone,
        "a checkbox disabled on its own does not respond"
    );
}

#[test]
fn the_same_widgets_respond_when_the_scope_is_enabled() {
    let mut harness = sized(Locked::default(), 400.0, 500.0);
    for role in [Role::CheckBox, Role::RadioButton] {
        let first = harness.all(role).swap_remove(0);
        assert!(!first.node.is_disabled());
        harness.click_at(first.center());
    }
    assert!(harness.app.agree && harness.app.plan == 1);
    let boxes: Vec<bool> = (harness.all(Role::CheckBox).iter())
        .map(|checkbox| checkbox.node.is_disabled())
        .collect();
    assert_eq!(boxes, [false, true]);
}
