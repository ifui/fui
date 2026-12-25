//! 应用保持与修改展开状态。

use super::*;

/// The app keeps what is expanded, in a tree and in a collapsible section.
#[derive(Default)]
struct Kept {
    selected: Option<u8>,
    folders: BTreeSet<u8>,
    section: bool,
}

impl App for Kept {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let tree = ui.tree(&mut self.selected).expanded(&mut self.folders);
        tree.children(|tree| {
            tree.item(1, "src").children(|tree| {
                tree.item(2, "main.rs").show();
            });
        });
        ui.collapsible("Advanced").open(&mut self.section).children(|ui| {
            ui.text("Port");
        });
    }
}

#[test]
fn the_app_keeps_and_changes_what_is_expanded() {
    let mut harness = window(Kept::default());
    let shows =
        |harness: &Harness<Kept>, role: Role, name: &str| harness.find(role, name).is_some();
    // Right opens the folder, and a click the section.
    harness.key(Key::Tab);
    harness.key(Key::Right);
    harness.click(Role::Button, "Advanced");
    assert_eq!(
        (harness.app.folders.contains(&1), harness.app.section),
        (true, true)
    );
    assert!(shows(&harness, Role::TreeItem, "main.rs") && shows(&harness, Role::Label, "Port"));
    harness.app.folders.clear();
    harness.app.section = false;
    harness.frame();
    harness.frame();
    assert!(!shows(&harness, Role::TreeItem, "main.rs") && !shows(&harness, Role::Label, "Port"));
}

/// A folder in a folder in a folder.
#[derive(Default)]
struct Deep(Option<&'static str>);

impl App for Deep {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.tree(&mut self.0).children(|tree| {
            tree.item("a", "a").children(|tree| {
                tree.item("b", "b").children(|tree| {
                    tree.item("c", "c").show();
                });
            });
        });
    }
}

#[test]
fn a_branch_inside_a_closed_one_is_as_open_as_it_was() {
    let mut harness = window(Deep::default());
    let shown =
        |harness: &Harness<Deep>, label: &str| harness.find(Role::TreeItem, label).is_some();
    let turn = |harness: &mut Harness<Deep>, label: &str, key: Key| {
        harness.click(Role::TreeItem, label);
        harness.key(key);
        harness.frame();
    };
    turn(&mut harness, "a", Key::Right);
    turn(&mut harness, "b", Key::Right);
    assert!(shown(&harness, "c"));
    turn(&mut harness, "a", Key::Left);
    assert!(!shown(&harness, "b"));
    turn(&mut harness, "a", Key::Right);
    assert!(shown(&harness, "c"), "b is open as it was left");
}
