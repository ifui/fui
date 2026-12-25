//! API ergonomics: stable ids, keys, canvas recording and widget sizes.

use fui::{Align, App, Color, FocusVia, Font, Key, Rect, Shortcut, Sizing, Style, Theme, Ui};
use fui_test::{Harness, Role};

use crate::common::{sized, window};

/// Runs `app` in the 600 × 400 window these tests are written for.
fn large<A: App>(app: A) -> Harness<A> {
    sized(app, 600.0, 400.0)
}

#[derive(Default)]
struct Hint {
    show_hint: bool,
    name: String,
}

impl App for Hint {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if self.show_hint {
            ui.text("提示：名字不能为空");
        }
        ui.text_input(&mut self.name).placeholder("名字");
        ui.text("在输入框后面的文字");
    }
}

#[test]
fn conditional_label_does_not_move_focus_off_the_input() {
    let mut harness = large(Hint::default());
    harness.frame();
    harness.frame();
    let at = harness.only(Role::TextInput).center();
    harness.click_at(at);
    harness.type_text("张");

    // Ids counted per kind survive the extra text.
    harness.app.show_hint = true;
    let out = harness.type_text("三");
    assert!(out.ime);
    assert_eq!(harness.app.name, "张三");
}

mod canvas;
mod inspector;
mod keys;
mod text;
mod timing;
