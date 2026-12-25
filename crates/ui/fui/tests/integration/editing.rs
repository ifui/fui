//! Input editing.

use std::ops::Range;
use std::time::Duration;

use fui::{App, FrameOutput, Key, Rect, ScrollMetrics, Shortcut, Style, TextSelection, Theme, Ui};
use fui_test::Harness;

use crate::common::{sized, window};

#[derive(Default)]
struct Form {
    value: String,
    multiline: bool,
    password: bool,
    read_only: bool,
    max_length: Option<usize>,
    search: bool,
    input: Rect,
    changed: u32,
    submitted: u32,
    pasted: u32,
    /// Keys taken before the input every pass.
    take: Vec<Key>,
    /// Asked of the input once, in this order.
    replace: Option<(Range<usize>, String)>,
    select: Option<Range<usize>>,
    /// Read every pass.
    selection: Option<TextSelection>,
    scroll: Option<ScrollMetrics>,
}

impl App for Form {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20).w(320)).children(|ui| {
            let multiline = self.multiline;
            for &key in &self.take {
                ui.take_key(key);
            }
            let input = ui.text_input(&mut self.value);
            let input = input.when(self.password, |i| i.password());
            let input = input.when(self.read_only, |i| i.read_only());
            let input = input.when_some(self.max_length, |i, n| i.max_length(n));
            let input = input.when(self.search, |i| i.icon(fui::IconName::Search).clearable());
            let r = input.when(multiline, |i| i.multiline(3)).response();
            self.input = r.rect();
            self.changed += u32::from(r.changed());
            self.submitted += u32::from(r.submitted());
            self.pasted += u32::from(r.pasted());
            if let Some((range, text)) = self.replace.take() {
                ui.replace_text(&r, range, &text);
            }
            if let Some(range) = self.select.take() {
                ui.select_text(&r, range);
            }
            (self.selection, self.scroll) = (ui.text_selection(&r), ui.scroll_metrics(&r));
        });
    }
}

/// Runs a form holding `value` in a 600 × 400 window.
fn form(value: &str, multiline: bool) -> Harness<Form> {
    let form = Form {
        value: value.into(),
        multiline,
        ..Form::default()
    };
    sized(form, 600.0, 400.0)
}

trait FormExt {
    fn single_click(&mut self, at: (f32, f32));
    fn focus(&mut self);
    fn keys(&mut self, keys: &[Key]) -> FrameOutput;
    fn shift_keys(&mut self, keys: &[Key]) -> FrameOutput;
}

impl FormExt for Harness<Form> {
    /// Clicks at `at` a second after anything before, so that it starts no double click.
    fn single_click(&mut self, at: (f32, f32)) {
        self.advance(Duration::from_secs(1));
        self.click_at(at);
    }

    fn focus(&mut self) {
        let r = self.app.input;
        self.single_click((r.right() - 4.0, r.y + 12.0));
    }

    fn keys(&mut self, keys: &[Key]) -> FrameOutput {
        self.ctx.input.keys.extend_from_slice(keys);
        self.frame()
    }

    fn shift_keys(&mut self, keys: &[Key]) -> FrameOutput {
        self.hold_shift(true);
        let output = self.keys(keys);
        self.hold_shift(false);
        output
    }
}

mod caret;
mod composition;
mod limits;
mod multiline;
mod operations;
mod ordering;
mod rtl;
mod scrolling;
mod typing;

/// A monospace multiline input that reads its rectangle, caret and selection every frame.
#[derive(Default)]
struct Area {
    text: String,
    input: Rect,
    selection: Option<TextSelection>,
}

impl App for Area {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let r = ui.textarea(&mut self.text).mono().w(160).multiline(6).autofocus().response();
        self.input = r.rect();
        self.selection = ui.text_selection(&r);
    }
}
