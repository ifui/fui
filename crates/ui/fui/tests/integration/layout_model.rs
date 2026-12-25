//! Stacks, which draw later children over earlier ones, baseline alignment, self alignment and
//! aspect ratios.

use crate::common::{sized, window};
use fui::accesskit::Role;
use fui::{App, BoxShadow, Color, Context, Offscreen, Rect, Style, Theme, Ui};

#[derive(Default)]
struct Page {
    avatar: Rect,
    badge: Rect,
    video: Rect,
    input: Rect,
    left: Rect,
    right: Rect,
}

impl App for Page {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().w(320).gap(8).children(|ui| {
            ui.stack().children(|ui| {
                self.avatar = (ui.row().size(40, 40)).children_with_response(|_| {}).1.rect();
                self.badge = ui.badge(3).self_start().justify_self_end().response().rect();
            });
            self.video = (ui.row().w_fill().aspect_ratio(16.0 / 9.0))
                .children_with_response(|_| {})
                .1
                .rect();
            ui.row().items_baseline().gap(8).children(|ui| {
                ui.title("Total");
                ui.text("items").text_sm();
                let mut value = String::from("42");
                self.input = ui.text_input(&mut value).w(80).response().rect();
            });
            self.left = ui.button("Left").response().rect();
            self.right = ui.button("Right").self_end().response().rect();
        });
    }
}

mod adaptive;
mod grid;
mod stack;
mod tables_and_paint;
