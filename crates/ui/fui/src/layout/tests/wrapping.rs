//! 换行、网格、约束尺寸、堆叠对齐、基线、优先级与纵横间距用例。

use super::*;

#[test]
fn wrapping_row_breaks_lines_and_grows_in_height() {
    let mut t = Tree::default();
    t.open(Style::column().w(100.0));
    let row = t.open(Style::row().flex_wrap().gap(10.0).justify_start().items_start());
    let a = t.leaf(fixed(40.0, 10.0), (0.0, 0.0));
    let b = t.leaf(fixed(40.0, 20.0), (0.0, 0.0));
    let c = t.leaf(fixed(40.0, 10.0), (0.0, 0.0));
    t.close();
    let after = t.leaf(fixed(10.0, 10.0), (0.0, 0.0));
    t.close();
    t.layout();
    // Two fit (40 + 10 + 40); lines are as high as their tallest child.
    assert_eq!(rect(&t, a), (0.0, 0.0, 40.0, 10.0));
    assert_eq!(rect(&t, b), (50.0, 0.0, 40.0, 20.0));
    assert_eq!(rect(&t, c), (0.0, 30.0, 40.0, 10.0));
    assert_eq!(rect(&t, row), (0.0, 0.0, 100.0, 40.0));
    assert_eq!(rect(&t, after), (0.0, 40.0, 10.0, 10.0));
}

#[test]
fn wrapping_row_shares_free_space_within_each_line() {
    let mut t = Tree::default();
    t.open(Style::column().w(100.0));
    t.open(Style::row().flex_wrap().w_fill().justify_start().items_start());
    let a = t.leaf(fixed(60.0, 10.0), (0.0, 0.0));
    let b = t.leaf(Style::default().w_fill().h(10.0), (20.0, 0.0));
    let c = t.leaf(Style::default().w_fill().h(10.0), (50.0, 0.0));
    t.layout();
    // The second takes the line's remaining 40; the third wraps.
    assert_eq!(rect(&t, a), (0.0, 0.0, 60.0, 10.0));
    assert_eq!(rect(&t, b), (60.0, 0.0, 40.0, 10.0));
    assert_eq!(rect(&t, c), (0.0, 10.0, 100.0, 10.0));
}

#[test]
fn grid_fits_as_many_equal_columns_as_possible() {
    let cells = |width: f32| {
        let mut t = Tree::default();
        t.open(Style::column().w(width));
        t.open(Style::grid(100.0).gap(20.0));
        let cells: Vec<u32> =
            (0..3).map(|_| t.leaf(Style::default().h(10.0), (30.0, 0.0))).collect();
        t.layout();
        cells.iter().map(|&c| rect(&t, c)).collect::<Vec<_>>()
    };
    // Three columns fit 340 (3 × 100 + 2 × 20).
    assert_eq!(
        cells(340.0),
        [
            (0.0, 0.0, 100.0, 10.0),
            (120.0, 0.0, 100.0, 10.0),
            (240.0, 0.0, 100.0, 10.0)
        ]
    );
    // Two columns of 120 fit 260.
    assert_eq!(
        cells(260.0),
        [
            (0.0, 0.0, 120.0, 10.0),
            (140.0, 0.0, 120.0, 10.0),
            (0.0, 30.0, 120.0, 10.0)
        ]
    );
    // Narrower than a column: one full-width column.
    assert_eq!(cells(80.0)[2], (0.0, 60.0, 80.0, 10.0));
}

#[test]
fn max_width_caps_a_filling_child_and_gives_the_rest_to_others() {
    let mut t = Tree::default();
    t.open(Style::row().w(300));
    let a = t.leaf(Style::default().w_fill().max_w(50), (0.0, 0.0));
    let b = t.leaf(Style::default().w_fill(), (0.0, 0.0));
    t.layout();
    assert_eq!(rect(&t, a).2, 50.0);
    assert_eq!(rect(&t, b), (50.0, 0.0, 250.0, 0.0));
}

#[test]
fn min_width_raises_content_and_wins_over_max() {
    let mut t = Tree::default();
    t.open(Style::row());
    let small = t.leaf(Style::default().min_w(40), (10.0, 10.0));
    let both = t.leaf(Style::default().min_w(60).max_w(40), (10.0, 10.0));
    let fixed = t.leaf(Style::default().w(500).max_w(200), (0.0, 0.0));
    t.layout();
    assert_eq!(rect(&t, small).2, 40.0);
    assert_eq!(rect(&t, both).2, 60.0, "the minimum wins");
    assert_eq!(
        rect(&t, fixed).2,
        200.0,
        "a fixed width is also capped by the maximum"
    );
}

#[test]
fn text_wraps_inside_a_capped_container() {
    let mut t = Tree::default();
    t.open(Style::column().w(400));
    let bubble = t.open(Style::column().max_w(120).p(10));
    let text = t.wrap_leaf(Style::default(), (300.0, 20.0), 40.0);
    t.close();
    t.layout();
    assert_eq!(rect(&t, bubble).2, 120.0);
    assert_eq!(rect(&t, text).2, 100.0, "text wraps within the maximum");
}

#[test]
fn heights_respect_their_limits() {
    let mut t = Tree::default();
    t.open(Style::column().h(300));
    let short = t.leaf(Style::default().min_h(48), (10.0, 20.0));
    let tall = t.leaf(Style::default().h_fill().max_h(100), (10.0, 20.0));
    t.layout();
    assert_eq!(rect(&t, short).3, 48.0);
    assert_eq!(rect(&t, tall).3, 100.0);
}

#[test]
fn floats_respect_their_limits() {
    let mut t = Tree::default();
    t.open(Style::column().w(800).h(600));
    let panel = t.open_float(Style::column().max_w(200), Place::Center);
    t.leaf(Style::default(), (500.0, 20.0));
    t.close();
    t.layout();
    assert_eq!(rect(&t, panel).2, 200.0);
}

#[test]
fn space_freed_by_a_capped_child_goes_to_a_child_held_at_its_content() {
    // A exceeds its 150 share and B is capped at 10, so A gets all B frees.
    let mut t = Tree::default();
    t.open(Style::row().w(300));
    let a = t.leaf(Style::default().w_fill(), (200.0, 10.0));
    let b = t.leaf(Style::default().w_fill().max_w(10), (0.0, 10.0));
    t.layout();
    assert_eq!(rect(&t, a).2, 290.0);
    assert_eq!(rect(&t, b).2, 10.0);
}

#[test]
fn the_same_holds_vertically() {
    let mut t = Tree::default();
    t.open(Style::column().h(300));
    let a = t.leaf(Style::default().h_fill(), (10.0, 200.0));
    let b = t.leaf(Style::default().h_fill().max_h(10), (10.0, 0.0));
    t.layout();
    assert_eq!((rect(&t, a).3, rect(&t, b).3), (290.0, 10.0));
}

#[test]
fn a_scroll_container_with_a_maximum_fits_its_content_up_to_it() {
    let mut t = Tree::default();
    t.open(Style::column());
    let short = t.open(Style {
        clip: true,
        ..Style::column().max_h(100)
    });
    t.leaf(fixed(20.0, 40.0), (0.0, 0.0));
    t.close();
    let tall = t.open(Style {
        clip: true,
        ..Style::column().max_h(100)
    });
    for _ in 0..5 {
        t.leaf(fixed(20.0, 40.0), (0.0, 0.0));
    }
    t.close();
    let plain = t.open(Style {
        clip: true,
        ..Style::column()
    });
    t.leaf(fixed(20.0, 40.0), (0.0, 0.0));
    t.close();
    t.layout();
    assert_eq!(
        rect(&t, short).3,
        40.0,
        "content below the maximum: sized by content"
    );
    assert_eq!(
        rect(&t, tall).3,
        100.0,
        "above the maximum: capped, the rest scrolls"
    );
    assert_eq!(
        rect(&t, plain).3,
        0.0,
        "no maximum: still set by stretch or fixed size"
    );
}

#[test]
fn a_stack_overlaps_its_children_and_aligns_each_by_itself() {
    let mut t = Tree::default();
    let root = t.open(Style::stack().p(10.0));
    let big = t.leaf(fixed(100.0, 60.0), (0.0, 0.0));
    let corner = t.leaf(
        fixed(20.0, 10.0).self_start().justify_self_end(),
        (0.0, 0.0),
    );
    let middle = t.leaf(
        fixed(40.0, 20.0).self_center().justify_self_center(),
        (0.0, 0.0),
    );
    let bottom = t.leaf(fixed(30.0, 10.0).self_end(), (0.0, 0.0));
    let filling = t.leaf(Style::default().fill(), (0.0, 0.0));
    t.close();
    t.layout();
    // As large as the largest child plus padding.
    assert_eq!(rect(&t, root), (0.0, 0.0, 120.0, 80.0));
    assert_eq!(rect(&t, big), (10.0, 10.0, 100.0, 60.0));
    assert_eq!(rect(&t, corner), (90.0, 10.0, 20.0, 10.0));
    assert_eq!(rect(&t, middle), (40.0, 30.0, 40.0, 20.0));
    assert_eq!(rect(&t, bottom), (10.0, 60.0, 30.0, 10.0));
    assert_eq!(rect(&t, filling), (10.0, 10.0, 100.0, 60.0));
}

#[test]
fn a_stack_aligns_children_by_its_own_alignment_unless_they_set_theirs() {
    let mut t = Tree::default();
    t.open(Style::stack().w(100.0).h(100.0).center());
    let centered = t.leaf(fixed(20.0, 20.0), (0.0, 0.0));
    let own = t.leaf(
        fixed(20.0, 20.0).self_end().justify_self_start(),
        (0.0, 0.0),
    );
    t.close();
    t.layout();
    assert_eq!(rect(&t, centered), (40.0, 40.0, 20.0, 20.0));
    assert_eq!(rect(&t, own), (0.0, 80.0, 20.0, 20.0));
}

#[test]
fn a_child_overrides_the_cross_alignment_of_its_container() {
    let mut t = Tree::default();
    t.open(Style::row().h(60.0).items_start());
    let top = t.leaf(fixed(10.0, 20.0), (0.0, 0.0));
    let middle = t.leaf(fixed(10.0, 20.0).self_center(), (0.0, 0.0));
    let bottom = t.leaf(fixed(10.0, 20.0).self_end(), (0.0, 0.0));
    let tall = t.leaf(Style::default().w(10.0).self_stretch(), (0.0, 5.0));
    t.close();
    t.open(Style::column().w(80.0));
    let left = t.leaf(fixed(10.0, 10.0), (0.0, 0.0));
    let right = t.leaf(fixed(10.0, 10.0).self_end(), (0.0, 0.0));
    let wide = t.leaf(Style::default().h(10.0).self_stretch(), (5.0, 0.0));
    t.close();
    t.layout();
    assert_eq!(
        (rect(&t, top).1, rect(&t, middle).1, rect(&t, bottom).1),
        (0.0, 20.0, 40.0)
    );
    assert_eq!(rect(&t, tall), (30.0, 0.0, 10.0, 60.0));
    assert_eq!((rect(&t, left).0, rect(&t, right).0), (0.0, 70.0));
    assert_eq!(rect(&t, wide).2, 80.0);
}

#[test]
fn baselines_of_text_in_a_row_meet_on_one_line() {
    let mut t = Tree::default();
    let row = t.open(Style::row().items_baseline().gap(4.0));
    // Heights 30 and 15, baselines 24 and 12.
    let big = text(&mut t, 40.0, 30.0, 24.0);
    let small = text(&mut t, 20.0, 15.0, 12.0);
    // Padding pushes the baseline down.
    let boxed = t.open(Style::row().p(5.0));
    text(&mut t, 20.0, 15.0, 12.0);
    t.close();
    // Textless: bottom on the baseline.
    let icon = t.leaf(fixed(10.0, 10.0), (0.0, 0.0));
    // Own alignment still applies.
    let top = t.leaf(fixed(10.0, 10.0).self_start(), (0.0, 0.0));
    t.close();
    t.layout();
    assert_eq!(rect(&t, big).1, 0.0);
    assert_eq!(rect(&t, small).1, 12.0, "24 - 12");
    assert_eq!(rect(&t, boxed).1, 7.0, "24 - (5 + 12)");
    assert_eq!(rect(&t, icon).1, 14.0, "24 - 10");
    assert_eq!(rect(&t, top).1, 0.0);
    // 24 above the baseline plus the deepest below (boxed: 25 - 17 = 8).
    assert_eq!(rect(&t, row).3, 32.0);
}

#[test]
fn a_column_inside_a_baseline_row_uses_its_first_line() {
    let mut t = Tree::default();
    t.open(Style::row().items_baseline());
    let label = text(&mut t, 30.0, 20.0, 16.0);
    let lines = t.open(Style::column().gap(2.0));
    text(&mut t, 30.0, 30.0, 24.0);
    text(&mut t, 30.0, 30.0, 24.0);
    t.close();
    t.close();
    t.layout();
    assert_eq!((rect(&t, label).1, rect(&t, lines).1), (8.0, 0.0));
}

#[test]
fn free_space_is_spread_around_or_evenly() {
    let mut t = Tree::default();
    t.open(Style::row().w(100.0).justify_around());
    let a: Vec<u32> = (0..2).map(|_| t.leaf(fixed(20.0, 10.0), (0.0, 0.0))).collect();
    t.close();
    t.open(Style::row().w(100.0).justify_evenly());
    let e: Vec<u32> = (0..2).map(|_| t.leaf(fixed(20.0, 10.0), (0.0, 0.0))).collect();
    t.close();
    t.layout();
    // 60 free: 15 on each side.
    assert_eq!((rect(&t, a[0]).0, rect(&t, a[1]).0), (15.0, 65.0));
    // 60 free: three gaps of 20.
    assert_eq!((rect(&t, e[0]).0, rect(&t, e[1]).0), (20.0, 60.0));
}

#[test]
fn an_aspect_ratio_sets_the_height_from_the_width_or_the_width_from_a_fixed_height() {
    let mut t = Tree::default();
    t.open(Style::column().w(160.0));
    let video = t.leaf(
        Style::default().w_fill().aspect_ratio(16.0 / 9.0),
        (0.0, 0.0),
    );
    let square = t.leaf(Style::default().w(40.0).aspect_ratio(1.0), (0.0, 0.0));
    let by_height = t.leaf(Style::default().h(30.0).aspect_ratio(2.0), (0.0, 0.0));
    // Ignored with a fixed height or a ratio that is not positive.
    let fixed_both = t.leaf(fixed(50.0, 10.0).aspect_ratio(1.0), (0.0, 0.0));
    let ignored = t.leaf(Style::default().w(40.0).aspect_ratio(0.0), (0.0, 7.0));
    t.close();
    t.layout();
    assert_eq!(rect(&t, video), (0.0, 0.0, 160.0, 90.0));
    assert_eq!(rect(&t, square), (0.0, 90.0, 40.0, 40.0));
    assert_eq!(rect(&t, by_height), (0.0, 130.0, 60.0, 30.0));
    assert_eq!(rect(&t, fixed_both), (0.0, 160.0, 50.0, 10.0));
    assert_eq!(rect(&t, ignored).3, 7.0);
}

#[test]
fn horizontal_and_vertical_gaps_can_differ() {
    let mut t = Tree::default();
    // Column gap 4, line gap 10.
    t.open(Style::row().flex_wrap().w(50.0).gap(4.0).gap_y(10.0).items_start());
    let cells: Vec<u32> = (0..3).map(|_| t.leaf(fixed(20.0, 10.0), (0.0, 0.0))).collect();
    t.close();
    // Columns use the vertical gap, rows the horizontal.
    let column = t.open(Style::column().gap(2.0).gap_y(6.0));
    t.leaf(fixed(10.0, 10.0), (0.0, 0.0));
    t.leaf(fixed(10.0, 10.0), (0.0, 0.0));
    t.close();
    let row = t.open(Style::row().gap(2.0).gap_x(7.0).gap_y(99.0));
    t.leaf(fixed(10.0, 10.0), (0.0, 0.0));
    t.leaf(fixed(10.0, 10.0), (0.0, 0.0));
    t.close();
    t.layout();
    assert_eq!(rect(&t, cells[1]).0, 24.0);
    assert_eq!((rect(&t, cells[2]).0, rect(&t, cells[2]).1), (0.0, 20.0));
    assert_eq!(rect(&t, column).3, 26.0);
    assert_eq!(rect(&t, row).2, 27.0);
}
