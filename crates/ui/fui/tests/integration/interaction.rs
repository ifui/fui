//! Clicks, focus, editing, scroll limits and list virtualization.

use std::time::Duration;

use fui::accesskit::Role;
use fui::{App, Edges, Key, MotionEffect, Place, Rect, Style, TableColumn, Theme, Ui};
use fui_test::{Harness, Setup};

use crate::common::{sized, window};

/// Runs `app` in the 600 × 400 window these tests are written for.
fn large<A: App>(app: A) -> Harness<A> {
    sized(app, 600.0, 400.0)
}

/// The same with transitions on, for scrolling that glides.
fn gliding<A: App>(app: A) -> Harness<A> {
    Harness::with(Setup::new().size(600, 400).motion(true), app)
}

/// Draws the frame `ms` after the one `since` stood for, with the input set by `input`.
fn frame_at<A: App>(
    harness: &mut Harness<A>,
    since: &mut u64,
    ms: u64,
    input: impl FnOnce(&mut fui::Input),
) {
    // The frames before it come first, so that the input arrives with the one at `ms`.
    let step = (ms - *since).min(16);
    harness.advance(Duration::from_millis(ms - *since - step));
    input(&mut harness.ctx.input);
    harness.advance(Duration::from_millis(step));
    *since = ms;
}

#[derive(Default)]
struct Form {
    clicks: u32,
    name: String,
    submitted: u32,
}

impl App for Form {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20.0).gap(10.0).w_fill()).children(|ui| {
            self.clicks += u32::from(ui.button("按钮").clicked());
            let input = ui.text_input(&mut self.name).placeholder("名字");
            self.submitted += u32::from(input.submitted());
        });
    }
}

struct Rows {
    count: usize,
    built: Vec<usize>,
    /// How far the list is scrolled.
    offset: f32,
}

impl App for Rows {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.built.clear();
        let built = &mut self.built;
        let list = ui.list(self.count).row_height(20.0).style(Style::column().fill());
        let list = list.show(|ui, i| {
            built.push(i);
            ui.text(format_args!("第 {i} 行"));
        });
        self.offset = ui.scroll_offset(&list);
    }
}

mod anchors;
mod clicks;
mod flick;
mod frame_state;
mod gestures;
mod layers;
mod reveal;
mod trackpad;
mod variable_heights;
mod virtual_list;
mod zoom;

/// The top and bottom of the button labelled `label`.
fn extent<A: App>(harness: &Harness<A>, label: &str) -> (f32, f32) {
    let rect = harness.get(Role::Button, label).rect();
    (rect.y, rect.bottom())
}
