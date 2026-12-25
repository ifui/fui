//! Tooltips, popovers, selects and dialogs.

use std::time::Duration;

use fui::accesskit::Role;
use fui::{Align, App, Key, Rect, Response, Side, Style, Ui};
use fui_test::{Element, Harness, Setup};

use crate::common::{rect_center, sized};

/// Runs `app` in the 600 × 400 window these tests are written for.
fn large<A: App>(app: A) -> Harness<A> {
    sized(app, 600.0, 400.0)
}

/// The same with transitions on, for what fades.
fn animated<A: App>(app: A) -> Harness<A> {
    Harness::with(Setup::new().size(600, 400).motion(true), app)
}

fn ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

/// The bounds of the tooltip, when one is shown.
fn tip_rect<A: App>(harness: &Harness<A>) -> Option<Rect> {
    harness.all(Role::Tooltip).first().map(Element::rect)
}

#[derive(Default)]
struct Tip {
    /// Whether the link of the paragraph was followed.
    followed: bool,
}

impl App for Tip {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20)).children(|ui| {
            ui.button("保存").tooltip("保存到磁盘");
            ui.text("未保存").tooltip("上次保存于昨天");
            let history = ui.rich_text(|t| {
                t.text("见");
                t.link("保存记录", ());
            });
            let (followed, _) = history.tooltip("全部保存记录").key_with_response();
            self.followed |= followed.is_some();
        });
    }
}

/// A line longer than a tooltip is wide.
const DETAIL: &str =
    "写入磁盘，并把原来的文件另存一份放在旁边，改错了还能找回来，不需要别的工具，也不用再去翻备份";

struct Configured {
    side: Side,
    align: Align,
    pad: f32,
    /// Shows a title over a line instead of the text.
    content: bool,
}

impl Default for Configured {
    fn default() -> Self {
        Configured {
            side: Side::Bottom,
            align: Align::Start,
            pad: 20.0,
            content: false,
        }
    }
}

impl App for Configured {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(self.pad)).children(|ui| {
            let r = ui.button("保存").response();
            let tip = ui.tooltip_with(&r, "保存到磁盘").side(self.side).align(self.align);
            if self.content {
                tip.children(|ui| {
                    ui.text("保存");
                    ui.text(DETAIL);
                    ui.button("打开");
                });
            }
        });
    }
}

struct Pair;

impl App for Pair {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20)).children(|ui| {
            ui.row().gap(8).children(|ui| {
                let first = ui.button("保存").response();
                ui.tooltip(&first, "保存到磁盘");
                let second = ui.button("关闭").response();
                ui.tooltip_with(&second, "关闭窗口").delay(Duration::from_millis(600));
            });
        });
    }
}

mod dialogs;
mod forms;
mod hover_cards;
mod placement;
mod popovers;
mod select;
mod tooltips;
