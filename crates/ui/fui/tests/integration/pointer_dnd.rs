//! Dragging and dropping in a window: the threshold that keeps clicks, drop targets, Escape,
//! scrolling at an edge, and dropping outside the window.

use crate::common::{sized, window};
use fui::accesskit::Role;
use fui::{App, CursorIcon, DragEnd, DragOut, Key, Shortcut, Style, Ui};
use fui_test::Harness;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DragTab(usize);

struct TabsApp {
    tabs: Vec<&'static str>,
    clicks: u32,
    hovered_target: Option<usize>,
    last_relative: Option<(f32, f32)>,
    outside_dragging: bool,
    detached: Option<&'static str>,
}

impl Default for TabsApp {
    fn default() -> Self {
        Self {
            tabs: vec!["main.rs", "lib.rs", "Cargo.toml"],
            clicks: 0,
            hovered_target: None,
            last_relative: None,
            outside_dragging: false,
            detached: None,
        }
    }
}

impl App for TabsApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.hovered_target = None;
        self.last_relative = None;
        self.outside_dragging = ui.drag_outside_window();

        let mut moved = None;
        ui.container(Style::row().p(16).gap(12)).children(|ui| {
            for (i, &title) in self.tabs.iter().enumerate() {
                let r = ui.key(title, |ui| ui.button(title).response());
                if r.clicked() {
                    self.clicks += 1;
                }
                ui.drag_source(&r, || DragTab(i));
                let mut target = ui.drop_target::<DragTab>(&r);
                if target.hovered() {
                    self.hovered_target = Some(i);
                    self.last_relative = target.pointer_relative();
                }
                if let Some(DragTab(from)) = target.drop() {
                    moved = Some((from, i));
                }
            }
        });
        if let Some(DragTab(i)) = ui.drag_payload::<DragTab>() {
            let title = self.tabs[*i];
            ui.drag_preview(|ui| {
                ui.text(title);
            });
        }
        if let Some(DragTab(from)) = ui.take_dropped_outside::<DragTab>() {
            self.detached = Some(self.tabs.remove(from));
        }
        if let Some((from, to)) = moved
            && from != to
        {
            let tab = self.tabs.remove(from);
            self.tabs.insert(to, tab);
        }
    }
}

mod reorder;
mod scroll;
mod system;
mod tabs;
