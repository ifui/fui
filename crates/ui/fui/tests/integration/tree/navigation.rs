//! 点击、双击、展开状态、方向键与无障碍层级。

use super::*;

#[test]
fn clicking_selects_and_the_arrow_expands() {
    let mut harness = window(Files::default());
    assert_eq!(
        harness.app.log.built,
        ["README.md"],
        "children are not declared while collapsed"
    );
    harness.click_item("src");
    assert_eq!(
        (harness.app.selected, harness.app.log.changes),
        (Some("src"), 1)
    );
    assert_eq!(
        harness.app.log.built,
        ["README.md"],
        "clicking the label selects without expanding"
    );
    harness.click_arrow("src");
    assert_eq!(harness.app.log.built, ["main.rs", "lib.rs", "README.md"]);
    assert_eq!(
        harness.app.selected,
        Some("src"),
        "clicking the arrow keeps the selection"
    );
    harness.click_item("lib.rs");
    assert_eq!(
        (harness.app.selected, harness.app.log.changes),
        (Some("lib.rs"), 2)
    );
    harness.click_item("lib.rs");
    assert_eq!(harness.app.log.changes, 2);
}

#[test]
fn double_click_toggles_a_branch_and_activates_an_item() {
    let mut harness = window(Files::default());
    harness.click_item("src");
    harness.click_item("src");
    assert_eq!(harness.app.log.built, ["main.rs", "lib.rs", "README.md"]);
    harness.click_item("README.md");
    harness.click_item("README.md");
    assert_eq!(harness.app.log.opened, Some("README.md"));
}

#[test]
fn expansion_follows_the_value_not_the_position() {
    let mut harness = window(Files::default());
    harness.click_arrow("src");
    assert!(harness.app.log.built.contains(&"main.rs"));
    harness.app.extra = true;
    harness.frame();
    assert_eq!(
        harness.app.log.built,
        ["new.txt", "main.rs", "lib.rs", "README.md"]
    );
}

#[test]
fn arrow_keys_follow_the_tree_pattern() {
    let mut harness = window(Files::default());
    harness.click_item("src");
    harness.key(Key::Right);
    assert_eq!(harness.app.log.built, ["main.rs", "lib.rs", "README.md"]);
    assert_eq!(harness.app.selected, Some("src"));
    harness.key(Key::Right);
    assert_eq!(harness.app.selected, Some("main.rs"));
    harness.key(Key::Down);
    assert_eq!(harness.app.selected, Some("lib.rs"));
    harness.key(Key::End);
    assert_eq!(harness.app.selected, Some("README.md"));
    harness.key(Key::Up);
    assert_eq!(harness.app.selected, Some("lib.rs"));
    harness.key(Key::Left);
    assert_eq!(harness.app.selected, Some("src"));
    harness.key(Key::Left);
    assert_eq!(harness.app.log.built, ["README.md"]);
    harness.key(Key::Home);
    assert_eq!(harness.app.selected, Some("src"));
    harness.key(Key::Down);
    harness.key(Key::Enter);
    assert_eq!(harness.app.log.opened, Some("README.md"));
}

#[test]
fn assistive_technology_sees_levels_selection_and_expansion() {
    let mut harness = window(Files::default());
    harness.click_arrow("src");
    harness.click_item("main.rs");
    let src = harness.item("src");
    assert_eq!(src.is_expanded(), Some(true));
    assert_eq!(src.level(), Some(0));
    assert_eq!(src.is_selected(), Some(false));
    let main = harness.item("main.rs");
    assert_eq!(main.level(), Some(1));
    assert_eq!(main.is_selected(), Some(true));
    assert_eq!(
        main.is_expanded(),
        None,
        "an item without children reports no expanded state"
    );
    harness.only(Role::Tree);
}
