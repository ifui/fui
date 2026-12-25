//! 堆叠角标、宽高比、基线对齐与列内自对齐。

use super::*;

#[test]
fn a_badge_sits_in_the_corner_of_a_stack() {
    let mut harness = window(Page::default());
    harness.frame();
    let (avatar, badge) = (harness.app.avatar, harness.app.badge);
    assert_eq!((avatar.w, avatar.h), (40.0, 40.0));
    assert_eq!(badge.y, avatar.y, "aligned to the top");
    assert_eq!(badge.right(), avatar.right(), "aligned to the right");
    assert!(badge.w < avatar.w);
}

#[test]
fn an_aspect_ratio_follows_the_width() {
    let mut harness = window(Page::default());
    harness.frame();
    assert_eq!((harness.app.video.w, harness.app.video.h), (320.0, 180.0));
}

#[test]
fn text_of_different_sizes_shares_a_baseline() {
    let mut harness = window(Page::default());
    harness.frame();
    // Text takes no pointer, so read positions from the accessibility tree.
    let bounds = |role: Role, text: &str| harness.get(role, text).node.bounds().unwrap();
    let (title, note) = (bounds(Role::Heading, "Total"), bounds(Role::Label, "items"));
    // Aligned by baseline, not by bottom.
    assert!(note.y0 > title.y0, "{note:?} {title:?}");
    assert!(note.y1 < title.y1, "aligned by baseline, not by bottom");
    let input = harness.app.input;
    assert!(f64::from(input.y) < note.y0 && f64::from(input.bottom()) > note.y1);
    harness.only(Role::TextInput);
}

#[test]
fn a_widget_sets_its_own_alignment_in_a_column() {
    let mut harness = window(Page::default());
    harness.frame();
    assert_eq!(harness.app.left.x, 0.0);
    assert_eq!(harness.app.right.right(), 320.0);
}
