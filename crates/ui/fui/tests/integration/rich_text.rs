//! Paragraphs of styled runs: wrapping across runs, links and tags by pointer, keyboard and
//! screen reader, selection and copy, theme colors and right-to-left text.

use crate::common::window;
use fui::accesskit::{Action, ActionRequest, Node, Role, TreeId};
use fui::{App, Color, CursorIcon, Key, Style, Theme, Ui};
use fui_test::Harness;

/// What a link or tag points at.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Target {
    Plan,
    User(u32),
}

/// The same text as plain text and as runs, in a narrow column, and a message with a link and a
/// tag.
struct Page {
    text: &'static str,
    /// Where the runs of `text` are cut.
    cuts: &'static [usize],
    clicked: Vec<Target>,
    middle_clicked: Vec<Target>,
    disabled: bool,
}

impl Page {
    fn new(text: &'static str, cuts: &'static [usize]) -> Page {
        Page {
            text,
            cuts,
            clicked: Vec::new(),
            middle_clicked: Vec::new(),
            disabled: false,
        }
    }
}

impl App for Page {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20).gap(10).w(360)).children(|ui| {
            ui.column().w(120).gap(10).children(|ui| {
                ui.text(self.text).aria_label("plain");
                let (text, cuts) = (self.text, self.cuts);
                ui.rich_text::<()>(|t| {
                    let mut from = 0;
                    for &to in cuts.iter().chain([&text.len()]) {
                        t.text(&text[from..to]);
                        from = to;
                    }
                })
                .aria_label("runs");
            });
            let (key, response) = ui
                .rich_text(|t| {
                    t.text("Assigned to ");
                    t.tag("@alice", Target::User(7));
                    t.text(", see ");
                    t.link("the plan", Target::Plan);
                    t.text(" and run ");
                    t.code("cargo test");
                    t.text(" ");
                    t.bold("now");
                })
                .selectable()
                .disabled(self.disabled)
                .key_with_response();
            if response.clicked() {
                self.clicked.extend(key);
            } else {
                self.middle_clicked.extend(key);
            }
        });
    }
}

const MESSAGE: &str = "Assigned to @alice, see the plan and run cargo test now";

fn bounds(node: &Node) -> (f64, f64, f64, f64) {
    let b = node.bounds().expect("laid out");
    (b.x0, b.y0, b.x1, b.y1)
}

trait PageExt {
    fn link(&self, name: &str) -> Node;
    fn message(&self) -> Node;
    fn copied(&mut self) -> Option<String>;
    fn size_of(&self, name: &str) -> (f64, f64);
}

impl PageExt for Harness<Page> {
    fn link(&self, name: &str) -> Node {
        self.get(Role::Link, name).node
    }

    /// The message: a text node holding the text of all its runs.
    fn message(&self) -> Node {
        self.get(Role::Label, MESSAGE).node
    }

    fn copied(&mut self) -> Option<String> {
        self.key(Key::Copy).clipboard
    }

    /// The size of the paragraph named `name`.
    fn size_of(&self, name: &str) -> (f64, f64) {
        let (x0, y0, x1, y1) = bounds(&self.get(Role::Label, name).node);
        (x1 - x0, y1 - y0)
    }
}

mod bidi;
mod clipped;
mod disabled;
mod layout;
mod links;
mod tall;
