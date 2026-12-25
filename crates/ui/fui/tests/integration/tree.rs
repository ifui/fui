//! Trees.

use std::collections::BTreeSet;

use crate::common::window;
use fui::accesskit::{Node, Role};
use fui::{App, Key, Ui};
use fui_test::Harness;

#[derive(Default)]
struct Files {
    selected: Option<&'static str>,
    /// Inserts an item before `src`: open state follows values, not positions.
    extra: bool,
    log: Log,
}

#[derive(Default)]
struct Log {
    changes: u32,
    opened: Option<&'static str>,
    /// Items declared this pass.
    built: Vec<&'static str>,
}

fn leaf(tree: &mut fui::TreeUi<'_, '_, &'static str>, log: &mut Log, value: &'static str) {
    log.built.push(value);
    let r = tree.item(value, value).show();
    log.changes += u32::from(r.changed());
    if r.submitted() {
        log.opened = Some(value);
    }
}

impl App for Files {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let (extra, log) = (self.extra, &mut self.log);
        log.built.clear();
        ui.column().p(10).w(300).children(|ui| {
            ui.tree(&mut self.selected).children(|tree| {
                if extra {
                    leaf(tree, log, "new.txt");
                }
                let r = tree.item("src", "src").children(|tree| {
                    leaf(tree, log, "main.rs");
                    leaf(tree, log, "lib.rs");
                });
                log.changes += u32::from(r.changed());
                leaf(tree, log, "README.md");
            });
        });
    }
}

trait FilesExt {
    fn item(&self, label: &str) -> Node;
    fn click_item(&mut self, label: &str);
    fn click_arrow(&mut self, label: &str);
}

impl FilesExt for Harness<Files> {
    fn item(&self, label: &str) -> Node {
        self.get(Role::TreeItem, label).node
    }

    fn click_item(&mut self, label: &str) {
        let b = self.item(label).bounds().unwrap();
        self.click_at(((b.x0 + 60.0) as f32, ((b.y0 + b.y1) / 2.0) as f32));
    }

    fn click_arrow(&mut self, label: &str) {
        let b = self.item(label).bounds().unwrap();
        self.click_at(((b.x0 + 12.0) as f32, ((b.y0 + b.y1) / 2.0) as f32));
    }
}

mod expansion;
mod navigation;
mod selection;
mod virtualization;
