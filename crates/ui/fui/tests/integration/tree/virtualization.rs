//! 长树懒构建与键盘到达未构建行。

use super::*;

/// A hundred folders of a hundred files in a scroll area; the first folder starts open.
#[derive(Default)]
struct Long {
    selected: Option<(usize, Option<usize>)>,
}

impl App for Long {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().p(10).w(300).children(|ui| {
            ui.scroll().h(200).children(|ui| {
                ui.tree(&mut self.selected).children(|tree| {
                    for f in 0..100 {
                        let folder = tree.item((f, None), format_args!("Folder {f}"));
                        folder.default_open(f == 0).children(|tree| {
                            for i in 0..100 {
                                tree.item((f, Some(i)), format_args!("File {f}.{i}")).show();
                            }
                        });
                    }
                });
            });
        });
    }
}

trait LongExt {
    fn built(&self) -> Vec<String>;
    fn in_view(&self, label: &str) -> bool;
}

impl LongExt for Harness<Long> {
    fn built(&self) -> Vec<String> {
        let items = self.all(Role::TreeItem);
        items.iter().filter_map(|item| item.name().map(str::to_owned)).collect()
    }

    /// Whether `label` is built and inside the scroll area.
    fn in_view(&self, label: &str) -> bool {
        let built = self.find(Role::TreeItem, label);
        built
            .and_then(|item| item.node.bounds())
            .is_some_and(|b| b.y0 >= 10.0 && b.y1 <= 210.0)
    }
}

#[test]
fn a_long_tree_builds_only_the_rows_near_view() {
    let mut harness = window(Long::default());
    let built = harness.built();
    assert!(harness.in_view("Folder 0") && harness.in_view("File 0.0"));
    assert!(built.len() < 60, "built {} rows", built.len());

    // One frame scrolls to the end, and the rows there are built in it. The scroll area is as
    // wide as the labels, so the pointer stays near its left edge.
    harness.scroll_at((40.0, 100.0), 0.0, 1.0e9);
    assert!(harness.in_view("Folder 99"), "{:?}", harness.built());
    assert!(harness.built().len() < 60);
}

#[test]
fn the_keyboard_reaches_rows_that_were_not_built() {
    let mut harness = window(Long::default());
    harness.click(Role::TreeItem, "File 0.1");
    harness.key(Key::End);
    assert_eq!(harness.app.selected, Some((99, None)));
    assert!(
        harness.in_view("Folder 99"),
        "the focused row is built and scrolled to"
    );
    harness.key(Key::Home);
    assert_eq!(harness.app.selected, Some((0, None)));
    assert!(harness.in_view("Folder 0"));
}
