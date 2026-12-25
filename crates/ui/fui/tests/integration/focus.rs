//! Keyboard focus and shortcuts.

use crate::common::{rect_center, sized, window};
use fui::accesskit::Role;
use fui::{App, Key, Response, Shortcut, Style, Ui, Widget};
use fui_test::{Harness, Setup};

#[derive(Default)]
struct Form {
    name: String,
    clicks: u32,
    agree: bool,
    volume: f64,
    tab: usize,
    fruit: usize,
    dialog: bool,
    dialog_clicks: u32,
    saved: u32,
}

impl App for Form {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.shortcut_pressed(Shortcut::command('s')) {
            self.saved += 1;
        }
        ui.container(Style::column().p(20).gap(10).w(300)).children(|ui| {
            ui.text_input(&mut self.name).placeholder("名字");
            self.clicks += u32::from(ui.button("提交").clicked());
            ui.checkbox(&mut self.agree, "同意");
            ui.slider(&mut self.volume, 0.0..=10.0).step(1.0);
            ui.tabs(&mut self.tab, &[(0, "一"), (1, "二"), (2, "三")]);
            ui.select(&mut self.fruit, &[(0, "苹果"), (1, "香蕉"), (2, "橙子")]);
            let mut clicks = 0;
            if self.dialog {
                ui.open_dialog("dialog");
            }
            ui.dialog("dialog").title("对话框").children(|ui| {
                clicks += u32::from(ui.button("甲").clicked());
                clicks += u32::from(ui.button("乙").clicked());
            });
            self.dialog = ui.is_dialog_open("dialog");
            self.dialog_clicks += clicks;
        });
    }
}

fn form(app: Form) -> Harness<Form> {
    let mut harness = sized(app, 400.0, 400.0);
    harness.frame();
    harness
}

/// Sends `keys` in one frame, then draws an idle one.
fn keys(harness: &mut Harness<Form>, keys: &[Key]) {
    harness.ctx.input.keys.extend_from_slice(keys);
    harness.frame();
    harness.frame();
}

fn tab(harness: &mut Harness<Form>, n: usize, back: bool) {
    harness.hold_shift(back);
    for _ in 0..n {
        keys(harness, &[Key::Tab]);
    }
    harness.hold_shift(false);
}

mod notifications;
mod requests;
mod reveal;
mod tab_order;
mod tab_stops;
