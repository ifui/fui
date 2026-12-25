//! The accessibility tree and actions from assistive technology.

use crate::common::{sized, window};
use fui::accesskit::{Action, ActionData, ActionRequest, Node, Role, Toggled, TreeId};
use fui::{App, Bitmap, Context, Key, Response, Style, Ui, Widget};
use fui_test::{Element, Harness, Setup};

#[derive(Default)]
struct Form {
    name: String,
    agree: bool,
    clicks: u32,
    volume: f64,
    fruit: usize,
    tab: usize,
    dialog: bool,
    read_only: bool,
}

impl App for Form {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20).gap(10).w(300)).children(|ui| {
            ui.heading("设置");
            ui.text("说明文字");
            ui.text_input(&mut self.name)
                .placeholder("名字")
                .when(self.read_only, |input| input.read_only());
            self.clicks += u32::from(ui.button("提交").clicked());
            ui.checkbox(&mut self.agree, "同意条款");
            ui.slider(&mut self.volume, 0.0..=10.0).step(1.0);
            ui.select(&mut self.fruit, &[(0, "苹果"), (1, "香蕉")]);
            ui.tabs(&mut self.tab, &[(0, "一"), (1, "二")]);
            ui.progress(0.25);
            if self.dialog {
                ui.open_dialog("confirm");
            }
            ui.dialog("confirm").title("确认删除").children(|ui| {
                ui.text("删除后无法恢复");
            });
            self.dialog = ui.is_dialog_open("confirm");
        });
    }
}

#[test]
fn a_modal_blocks_background_typing_and_accessibility_and_restores_focus() {
    let mut harness = form(Form {
        name: "original".into(),
        ..Form::default()
    });
    act(&mut harness, Role::TextInput, Action::Focus, None);
    let field = harness.only(Role::TextInput).id;
    let target_node = harness.only(Role::Button).id;
    harness.app.dialog = true;
    harness.frame();
    assert!(
        harness
            .ctx
            .accessibility()
            .nodes
            .iter()
            .all(|(id, _)| *id != field && *id != target_node)
    );
    assert!(!harness.ctx.accessibility_action(ActionRequest {
        action: Action::Click,
        target_tree: TreeId::ROOT,
        target_node,
        data: None,
    }));
    harness.type_text("background");
    assert_eq!(harness.app.name, "original");
    assert_eq!(harness.app.clicks, 0);

    // Stop sending the open request, then dismiss the dialog as a user would.
    harness.app.dialog = false;
    harness.key(Key::Escape);
    harness.frame();
    assert_eq!(harness.focused().map(|focused| focused.id), Some(field));
}

/// The form on a screen at twice the scale, with its second frame built.
fn form(app: Form) -> Harness<Form> {
    let mut harness = Harness::with(Setup::new().size(400, 500).scale(2.0), app);
    harness.frame();
    harness
}

/// Sends `action` to the first node of `role`, then draws an idle frame.
fn act(harness: &mut Harness<Form>, role: Role, action: Action, data: Option<ActionData>) {
    let request = ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node: harness.only(role).id,
        data,
    };
    assert!(harness.ctx.accessibility_action(request));
    harness.frame();
    harness.frame();
}

mod descriptions;
mod requests;
mod semantics;
