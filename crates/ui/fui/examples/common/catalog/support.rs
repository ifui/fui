//! 目录行的布局、上下文分组与可单独展示的状态。

use super::*;

/// The tags the closable badges start with.
pub(super) const TAGS: [&str; 3] = ["Design", "Urgent", "Q3"];

/// In logical pixels.
pub(super) const LABEL_WIDTH: f32 = 220.0;

/// Width of the area a row's widget is laid out in, in logical pixels.
pub(super) const CONTENT: f32 = 400.0;

/// Tags of the [`Ui::custom_area`] areas: a gradient, a waveform and a grid of cells.
pub(super) const CUSTOM_TAG: u32 = 0;
pub(super) const WAVE_TAG: u32 = 1;
pub(super) const CELLS_TAG: u32 = 2;

/// One row shown alone in the window, without its labels: a live example on the site.
#[allow(dead_code)] // used by the site's live examples
#[derive(Clone, Copy)]
pub struct Alone {
    /// Index of the row, in catalog order.
    pub row: usize,
    /// What the row draws, from where its layout starts. It is centered in the window.
    pub ink: Rect,
    /// Distance of the drawing from the top of the window; `None` centers it.
    pub top: Option<f32>,
}

thread_local! {
    static GROUP: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// The row to show alone, and the index of the next row.
    pub(super) static ALONE: std::cell::Cell<Option<(Alone, usize)>> = const { std::cell::Cell::new(None) };
}

pub(super) fn row(ui: &mut Ui<'_>, api: &str, what: &str, show: impl FnOnce(&mut Ui<'_>)) {
    if let Some((alone, index)) = ALONE.get() {
        ALONE.set(Some((alone, index + 1)));
        if index == alone.row {
            let (width, height) = ui.window_size();
            let centered = |window: f32, ink: f32| ((window - ink) / 2.0).max(0.0);
            let x = centered(width, alone.ink.w) - alone.ink.x;
            let y = alone.top.unwrap_or_else(|| centered(height, alone.ink.h)) - alone.ink.y;
            // The layout starts on a whole logical pixel, as it did for the row's image: text
            // would round differently elsewhere.
            let area = Style::column().fill().pl(x.round().max(0.0)).pt(y.round().max(0.0));
            ui.container(area).children(|ui| {
                ui.column().w(CONTENT).children(show);
            });
        }
        return;
    }
    let t = ui.theme();
    // Equal-height columns: short widgets center on the labels, tall ones align at the top.
    let line = Style::row().w_fill().gap(24).py(12).items_stretch();
    ui.container(line).children(|ui| {
        ui.column().w(LABEL_WIDTH).gap(2).children(|ui| {
            ui.text(api).mono().text_sm();
            ui.text(what).text_sm().muted();
        });
        let content = ui.column().w(CONTENT).justify_center();
        let ((), content) = content.children_with_response(show);
        SHOWN.with_borrow_mut(|shown| {
            shown.push(Shown {
                group: GROUP.with_borrow(String::clone),
                api: api.to_owned(),
                what: what.to_owned(),
                rect: content.rect(),
            });
        });
    });
    ui.container(Style::default().w_fill().h(1).bg(t.border));
}

pub(super) fn group(ui: &mut Ui<'_>, title: &str) {
    if ALONE.get().is_some() {
        return;
    }
    let t = ui.theme();
    GROUP.with_borrow_mut(|group| title.clone_into(group));
    ui.column().w_fill().pt(32).pb(8).children(|ui| {
        ui.heading(title);
    });
    ui.container(Style::default().w_fill().h(1).bg(t.border));
}
