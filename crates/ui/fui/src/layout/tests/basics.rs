//! 布局基础用例：行列、内边距、间距、增长权重、百分比、滚动范围与浮层定位。

use super::*;

#[test]
fn row_places_children_with_padding_and_gap() {
    let mut t = Tree::default();
    let root = t.open(Style::row().p(10.0).gap(5.0).justify_start().items_start());
    let a = t.leaf(fixed(20.0, 10.0), (0.0, 0.0));
    let b = t.leaf(fixed(30.0, 40.0), (0.0, 0.0));
    t.close();
    t.layout();
    assert_eq!(rect(&t, root), (0.0, 0.0, 75.0, 60.0));
    assert_eq!(rect(&t, a), (10.0, 10.0, 20.0, 10.0));
    assert_eq!(rect(&t, b), (35.0, 10.0, 30.0, 40.0));
}

#[test]
fn leaf_fits_content_plus_padding() {
    let mut t = Tree::default();
    t.open(Style::column());
    let label = t.leaf(Style::default().padding(Edges::xy(8.0, 4.0)), (50.0, 16.0));
    t.layout();
    assert_eq!(rect(&t, label), (0.0, 0.0, 66.0, 24.0));
}

#[test]
fn grow_children_share_space_by_weight() {
    let mut t = Tree::default();
    t.open(Style::row().w(100).gap(10));
    let a = t.leaf(Style::default().w(Sizing::Grow(1.0)), (0.0, 0.0));
    let b = t.leaf(Style::default().w(Sizing::Grow(3.0)), (10.0, 0.0));
    t.layout();
    // 90 after gaps, split 1:3; b's content width does not affect shares.
    assert_eq!(t.nodes[a as usize].rect.w, 22.5);
    assert_eq!(t.nodes[b as usize].rect.w, 67.5);
    assert_eq!(t.nodes[b as usize].rect.x, 32.5);
}

#[test]
fn equal_grow_columns_ignore_different_content() {
    let mut t = Tree::default();
    t.open(Style::row().w(420).gap(20));
    let a = t.leaf(Style::default().w(Sizing::FILL), (300.0, 0.0));
    let b = t.leaf(Style::default().w(Sizing::FILL), (50.0, 0.0));
    t.layout();
    assert_eq!(
        t.nodes[a as usize].rect.w, 300.0,
        "content wider than its share keeps its width"
    );
    assert_eq!(
        t.nodes[b as usize].rect.w, 100.0,
        "the other gets the remaining space"
    );

    let mut t = Tree::default();
    t.open(Style::row().w(820).gap(20));
    let a = t.leaf(Style::default().w(Sizing::FILL), (300.0, 0.0));
    let b = t.leaf(Style::default().w(Sizing::FILL), (50.0, 0.0));
    t.layout();
    assert_eq!(
        (t.nodes[a as usize].rect.w, t.nodes[b as usize].rect.w),
        (400.0, 400.0),
        "equal widths when there is room"
    );
}

#[test]
fn grow_on_cross_axis_fills_parent() {
    let mut t = Tree::default();
    t.open(Style::column().w(Sizing::Fixed(200.0)).p(10.0));
    let a = t.leaf(Style::default().w(Sizing::Grow(1.0)), (5.0, 5.0));
    t.layout();
    assert_eq!(rect(&t, a), (10.0, 10.0, 180.0, 5.0));
}

#[test]
fn percent_takes_share_of_inner_size() {
    let mut t = Tree::default();
    t.open(Style::row().w(Sizing::Fixed(220.0)).p(10.0));
    let a = t.leaf(Style::default().w(Sizing::Percent(0.25)), (0.0, 0.0));
    t.layout();
    assert_eq!(t.nodes[a as usize].rect.w, 50.0);
}

#[test]
fn center_and_end_alignment() {
    let mut t = Tree::default();
    t.open(fixed(100.0, 100.0).justify_center().items_end());
    let a = t.leaf(fixed(20.0, 10.0), (0.0, 0.0));
    t.layout();
    assert_eq!(rect(&t, a), (80.0, 45.0, 20.0, 10.0));
}

#[test]
fn nested_grow_resolves_top_down() {
    let mut t = Tree::default();
    t.open(fixed(300.0, 100.0).justify_start().items_start());
    t.open(Style::row().fill());
    let inner = t.leaf(Style::default().w(Sizing::Grow(1.0)), (0.0, 0.0));
    t.layout();
    assert_eq!(t.nodes[1].rect.w, 300.0);
    assert_eq!(t.nodes[1].rect.h, 100.0);
    assert_eq!(t.nodes[inner as usize].rect.w, 300.0);
}

#[test]
fn scroll_offsets_children_and_records_extent() {
    let mut t = Tree::default();
    let list = t.open(fixed(100.0, 50.0).gap(2.0));
    for _ in 0..10 {
        t.leaf(fixed(100.0, 20.0), (0.0, 0.0));
    }
    t.close();
    t.nodes[list as usize].scroll = (0, 30);
    t.layout();
    assert_eq!(t.nodes[list as usize].extent, (100.0, 218.0));
    assert_eq!(t.nodes[1].rect.y, -30.0);
    assert_eq!(t.nodes[2].rect.y, -8.0);
}

#[test]
fn content_far_down_a_scroll_area_keeps_its_fractions() {
    let mut t = Tree::default();
    let list = t.open(fixed(100.0, 50.0).gap(0.3));
    t.leaf(fixed(100.0, 3_000_000.0), (0.0, 0.0));
    let a = t.leaf(fixed(100.0, 1.1), (0.0, 0.0));
    let b = t.leaf(fixed(100.0, 1.0), (0.0, 0.0));
    t.close();
    t.nodes[list as usize].scroll = (0, 3_000_000);
    t.layout();
    let gap = t.nodes[b as usize].rect.y - t.nodes[a as usize].rect.y;
    assert!((gap - 1.4).abs() < 0.01, "{gap}");
}

#[test]
fn clipped_container_does_not_grow_with_content() {
    let mut t = Tree::default();
    t.open(fixed(100.0, 300.0));
    t.leaf(fixed(100.0, 40.0), (0.0, 0.0));
    let list = t.open(Style::column().fill().overflow_hidden());
    for _ in 0..1000 {
        t.leaf(fixed(100.0, 20.0), (0.0, 0.0));
    }
    t.layout();
    assert_eq!(t.nodes[list as usize].rect.h, 260.0);
    assert_eq!(t.nodes[list as usize].rect.w, 100.0);
    assert_eq!(t.nodes[list as usize].extent.1, 20_000.0);
}

#[test]
fn subtree_end_marks_contiguous_range() {
    let mut t = Tree::default();
    let root = t.open(Style::column());
    let a = t.open(Style::row());
    t.leaf(Style::default(), (1.0, 1.0));
    t.close();
    let b = t.leaf(Style::default(), (1.0, 1.0));
    t.layout();
    assert_eq!(t.nodes[a as usize].end, b);
    assert_eq!(t.nodes[root as usize].end, 4);
}

#[test]
fn a_size_that_is_not_a_number_counts_as_none() {
    for size in [f32::NAN, f32::INFINITY] {
        let mut t = Tree::default();
        t.open(Style::column().w(200));
        let bar = t.open(Style::row().w(size));
        let fill = t.leaf(Style::default().w(Sizing::Grow(1.0)).h(4), (0.0, 0.0));
        t.close();
        let part = t.leaf(Style::default().w(Sizing::Percent(size)).h(4), (0.0, 0.0));
        t.layout();
        for node in [bar, fill, part] {
            assert_eq!(t.nodes[node as usize].rect.w, 0.0, "{size}");
        }
    }
}

#[test]
fn wrapping_text_shrinks_to_its_column() {
    let mut t = Tree::default();
    t.open(Style::column().w(100));
    let text = t.wrap_leaf(Style::default(), (300.0, 20.0), 50.0);
    t.layout();
    assert_eq!(t.nodes[text as usize].rect.w, 100.0);
}

#[test]
fn fit_containers_shrink_with_their_text() {
    let mut t = Tree::default();
    t.open(Style::column().w(200).p(10));
    let row = t.open(Style::row().gap(10));
    let fixed = t.leaf(Style::default().w(60), (0.0, 0.0));
    let text = t.wrap_leaf(Style::default(), (400.0, 20.0), 40.0);
    t.close();
    t.layout();
    assert_eq!(
        t.nodes[row as usize].rect.w, 180.0,
        "the row stays within the parent's content box"
    );
    assert_eq!(
        t.nodes[fixed as usize].rect.w, 60.0,
        "fixed width unchanged"
    );
    assert_eq!(
        t.nodes[text as usize].rect.w, 110.0,
        "the text gives up the overflow"
    );
}

#[test]
fn text_never_shrinks_below_its_widest_word() {
    let mut t = Tree::default();
    t.open(Style::row().w(100));
    t.leaf(Style::default().w(80), (0.0, 0.0));
    let text = t.wrap_leaf(Style::default(), (300.0, 20.0), 50.0);
    t.layout();
    assert_eq!(t.nodes[text as usize].rect.w, 50.0);
}

#[test]
fn fill_columns_with_long_text_still_share_equally() {
    let mut t = Tree::default();
    t.open(Style::row().w(420).gap(20));
    let a = t.open(Style::column().w_fill());
    t.wrap_leaf(Style::default(), (900.0, 20.0), 30.0);
    t.close();
    let b = t.open(Style::column().w_fill());
    t.wrap_leaf(Style::default(), (50.0, 20.0), 30.0);
    t.close();
    t.layout();
    assert_eq!(t.nodes[a as usize].rect.w, 200.0);
    assert_eq!(t.nodes[b as usize].rect.w, 200.0);
}

#[test]
fn floats_take_no_space_and_open_below_their_anchor() {
    let mut t = Tree::default();
    t.open(fixed(200.0, 100.0).justify_start().items_start());
    let a = t.leaf(fixed(50.0, 20.0), (0.0, 0.0));
    let anchor = Rect::new(10.0, 20.0, 50.0, 20.0);
    let menu = t.open_float(Style::default(), Place::Below(anchor));
    t.leaf(fixed(80.0, 30.0), (0.0, 0.0));
    t.close();
    let b = t.leaf(fixed(50.0, 20.0), (0.0, 0.0));
    t.layout();
    // Floats take no space.
    assert_eq!(rect(&t, a), (0.0, 0.0, 50.0, 20.0));
    assert_eq!(rect(&t, b), (0.0, 20.0, 50.0, 20.0));
    assert_eq!(rect(&t, menu), (10.0, 44.0, 80.0, 30.0));
}

#[test]
fn floats_flip_above_and_stay_inside_the_window() {
    let place = |anchor: Rect| {
        let mut t = Tree::default();
        t.open(fixed(200.0, 100.0));
        let menu = t.open_float(Style::default(), Place::Below(anchor));
        t.leaf(fixed(80.0, 30.0), (0.0, 0.0));
        t.close();
        t.layout();
        rect(&t, menu)
    };
    // No room below, so above.
    assert_eq!(
        place(Rect::new(10.0, 70.0, 50.0, 20.0)),
        (10.0, 36.0, 80.0, 30.0)
    );
    // Overflows right: moved inside, 4 from the edge.
    assert_eq!(place(Rect::new(180.0, 0.0, 20.0, 20.0)).0, 116.0);
}

#[test]
fn a_menu_at_a_point_opens_up_and_left_when_it_does_not_fit() {
    let place = |(x, y): (f32, f32), (w, h): (f32, f32)| {
        let mut t = Tree::default();
        t.open(fixed(400.0, 300.0));
        let menu = t.open_pointer_float(Style::default(), Place::At(x, y));
        t.leaf(fixed(w, h), (0.0, 0.0));
        t.close();
        t.layout();
        rect(&t, menu)
    };
    // Room on both sides: down and right of the point.
    assert_eq!(
        place((20.0, 20.0), (100.0, 80.0)),
        (20.0, 20.0, 100.0, 80.0)
    );
    // Near the bottom right, up and left of it, so the pointer stays on its corner.
    assert_eq!(
        place((380.0, 280.0), (100.0, 80.0)),
        (280.0, 200.0, 100.0, 80.0)
    );
    // Cramped on one axis only: that axis flips, the other stays.
    assert_eq!(
        place((380.0, 20.0), (100.0, 80.0)),
        (280.0, 20.0, 100.0, 80.0)
    );
    assert_eq!(
        place((20.0, 280.0), (100.0, 80.0)),
        (20.0, 200.0, 100.0, 80.0)
    );
    // Too large for either side: kept inside the window.
    assert_eq!(
        place((10.0, 10.0), (500.0, 400.0)),
        (4.0, 4.0, 500.0, 400.0)
    );
}

#[test]
fn a_float_too_tall_for_either_side_opens_on_the_roomier_one() {
    let place = |side: Side| {
        let mut t = Tree::default();
        t.open(fixed(200.0, 300.0));
        let anchor = Rect::new(10.0, 200.0, 60.0, 20.0);
        let place = Place::Anchored {
            anchor,
            side,
            align: Align::Start,
        };
        let panel = t.open_float(Style::default(), place);
        t.leaf(fixed(60.0, 197.0), (0.0, 0.0));
        t.close();
        t.layout();
        rect(&t, panel).1
    };
    // 80 below the anchor, 200 above: the panel fits neither, so it opens above, roomier.
    assert_eq!(place(Side::Bottom), 4.0);
    // The roomier side wins whichever side was asked for.
    assert_eq!(place(Side::Top), 4.0);
}

#[test]
fn a_panel_takes_the_room_on_the_roomier_side() {
    let window = Rect::new(0.0, 0.0, 300.0, 200.0);
    // 120 above the anchor, 60 below it.
    let anchor = Rect::new(10.0, 120.0, 80.0, 20.0);
    let below = Place::Below(anchor);
    assert_eq!(float_room(below, window), 120.0);
    let above = Place::Anchored {
        anchor,
        side: Side::Top,
        align: Align::Start,
    };
    assert_eq!(float_room(above, window), 120.0);
    // An anchor near the top takes the room below it.
    let anchor = Rect::new(10.0, 20.0, 80.0, 20.0);
    assert_eq!(float_room(Place::Below(anchor), window), 160.0);
    // A dialog in the middle takes all of the window.
    assert_eq!(float_room(Place::Center, window), 200.0);
}

#[test]
fn fill_and_center_floats_use_the_window() {
    let mut t = Tree::default();
    t.open(fixed(200.0, 100.0));
    let scrim = t.open_float(Style::default(), Place::Fill);
    t.close();
    let dialog = t.open_float(Style::default(), Place::Center);
    t.leaf(fixed(80.0, 40.0), (0.0, 0.0));
    t.close();
    t.layout();
    assert_eq!(rect(&t, scrim), (0.0, 0.0, 200.0, 100.0));
    assert_eq!(rect(&t, dialog), (60.0, 30.0, 80.0, 40.0));
}

#[test]
fn a_float_moves_by_its_offset() {
    let mut t = Tree::default();
    t.open(fixed(200.0, 100.0));
    let dialog = t.open_float(Style::default().offset(0.0, 8.0), Place::Center);
    t.leaf(fixed(80.0, 40.0), (0.0, 0.0));
    t.close();
    t.layout();
    assert_eq!(rect(&t, dialog), (60.0, 38.0, 80.0, 40.0));
}
