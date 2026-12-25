//! 树的多选点击、键盘、次级点击与裁剪行。

use super::*;

#[derive(Default)]
struct MultiFiles {
    last: Option<&'static str>,
    picked: BTreeSet<&'static str>,
    changes: u32,
}

impl App for MultiFiles {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let changes = &mut self.changes;
        ui.column().p(10).w(300).children(|ui| {
            ui.tree(&mut self.last).selection(&mut self.picked).children(|tree| {
                let r = tree.item("src", "src").default_open(true).children(|tree| {
                    *changes += u32::from(tree.item("main.rs", "main.rs").show().changed());
                    *changes += u32::from(tree.item("lib.rs", "lib.rs").show().changed());
                });
                *changes += u32::from(r.changed());
                *changes += u32::from(tree.item("Cargo.toml", "Cargo.toml").show().changed());
                *changes += u32::from(tree.item("README.md", "README.md").show().changed());
            });
        });
    }
}

fn click(harness: &mut Harness<MultiFiles>, label: &str, command: bool, shift: bool) {
    harness.hold_command(command);
    harness.hold_shift(shift);
    harness.click(Role::TreeItem, label);
    harness.hold_command(false);
    harness.hold_shift(false);
}

fn picked(harness: &Harness<MultiFiles>) -> Vec<&'static str> {
    harness.app.picked.iter().copied().collect()
}

#[test]
fn multi_select_clicks_toggle_with_command_and_extend_with_shift() {
    // An item no row shows, as in a closed branch, leaves the selection on a click.
    let mut harness = window(MultiFiles {
        picked: ["hidden"].into(),
        ..MultiFiles::default()
    });
    // Display order: src, main.rs, lib.rs, Cargo.toml, README.md.
    click(&mut harness, "main.rs", false, false);
    assert_eq!(
        (picked(&harness), harness.app.last),
        (vec!["main.rs"], Some("main.rs"))
    );

    // Command-click toggles another item on, then off.
    click(&mut harness, "Cargo.toml", true, false);
    assert_eq!(picked(&harness), ["Cargo.toml", "main.rs"]);
    click(&mut harness, "Cargo.toml", true, false);
    assert_eq!(picked(&harness), ["main.rs"]);

    // Shift-click extends from the last non-Shift anchor (Cargo.toml) down to README.md, and
    // replaces the rest.
    harness.app.picked.insert("hidden");
    click(&mut harness, "README.md", false, true);
    assert_eq!(picked(&harness), ["Cargo.toml", "README.md"]);
    // Shift-click above the anchor selects upward from Cargo.toml to src.
    click(&mut harness, "src", false, true);
    assert_eq!(picked(&harness), ["Cargo.toml", "lib.rs", "main.rs", "src"]);
    assert_eq!(
        harness.get(Role::TreeItem, "lib.rs").node.is_selected(),
        Some(true)
    );
    assert_eq!(
        harness.get(Role::TreeItem, "README.md").node.is_selected(),
        Some(false)
    );

    // Plain click collapses back to one item.
    click(&mut harness, "README.md", false, false);
    assert_eq!(
        (picked(&harness), harness.app.last),
        (vec!["README.md"], Some("README.md"))
    );
}

#[test]
fn multi_select_keyboard_extends_selects_all_and_keeps_one_tab_stop() {
    let mut harness = window(MultiFiles::default());
    click(&mut harness, "main.rs", false, false);
    harness.hold_shift(true);
    harness.key(Key::Down);
    harness.key(Key::Down);
    assert_eq!(
        (picked(&harness), harness.app.last),
        (vec!["Cargo.toml", "lib.rs", "main.rs"], Some("Cargo.toml"))
    );
    harness.key(Key::Up);
    assert_eq!(
        (picked(&harness), harness.app.last),
        (vec!["lib.rs", "main.rs"], Some("lib.rs"))
    );
    harness.hold_shift(false);

    // Plain arrow collapses back to one item.
    harness.key(Key::Down);
    assert_eq!(picked(&harness), ["Cargo.toml"]);

    // Command + A selects all visible items; repeating it reports no change.
    harness.key(Key::SelectAll);
    assert_eq!(
        picked(&harness),
        ["Cargo.toml", "README.md", "lib.rs", "main.rs", "src"]
    );
    let changes = harness.app.changes;
    harness.key(Key::SelectAll);
    harness.frame();
    assert_eq!(harness.app.changes, changes);

    // Only one item in the tree stays a Tab stop even with 5 items selected.
    harness.click_at((290.0, 290.0));
    harness.key(Key::Tab);
    let first_focus = harness.focused();
    harness.key(Key::Tab);
    let second_focus = harness.focused();
    assert_eq!(
        first_focus, second_focus,
        "Tab wraps over the single stop instead of stepping through every selected tree item"
    );
}

#[test]
fn multi_select_secondary_click_preserves_existing_selection() {
    let mut harness = window(MultiFiles::default());
    click(&mut harness, "src", false, false);
    click(&mut harness, "lib.rs", false, true);
    assert_eq!(picked(&harness), ["lib.rs", "main.rs", "src"]);

    // Right-clicking an item already inside the selection keeps all three selected.
    harness.secondary_click(Role::TreeItem, "main.rs");
    assert_eq!(picked(&harness), ["lib.rs", "main.rs", "src"]);

    // Right-clicking outside the selection selects only that item.
    harness.secondary_click(Role::TreeItem, "README.md");
    assert_eq!(
        (picked(&harness), harness.app.last),
        (vec!["README.md"], Some("README.md"))
    );
}

#[test]
fn multi_select_reaches_culled_rows_in_a_long_tree() {
    #[derive(Default)]
    struct LongMulti {
        last: Option<(usize, Option<usize>)>,
        picked: BTreeSet<(usize, Option<usize>)>,
    }
    impl App for LongMulti {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().p(10).w(300).children(|ui| {
                ui.scroll().h(200).children(|ui| {
                    ui.tree(&mut self.last).selection(&mut self.picked).children(|tree| {
                        for f in 0..40 {
                            tree.item((f, None), format_args!("Folder {f}")).show();
                        }
                    });
                });
            });
        }
    }

    let mut harness = window(LongMulti::default());
    harness.click(Role::TreeItem, "Folder 1");
    harness.hold_shift(true);
    harness.key(Key::End);
    harness.hold_shift(false);
    assert_eq!(harness.app.picked.len(), 39);
    assert!(harness.app.picked.contains(&(1, None)));
    assert!(harness.app.picked.contains(&(39, None)));
    assert!(!harness.app.picked.contains(&(0, None)));

    harness.key(Key::SelectAll);
    assert_eq!(harness.app.picked.len(), 40);
}
