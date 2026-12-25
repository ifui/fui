//! 布局进阶用例：网格列、偏移、拉伸、边距、绝对定位与嵌套变换。

use super::*;

#[test]
fn a_line_break_ends_the_line_and_what_grows_takes_only_its_rest() {
    let mut t = Tree::default();
    t.open(Style::row().flex_wrap().w(100.0).gap(8.0).justify_start().items_start());
    t.leaf(fixed(40.0, 10.0), (0.0, 0.0));
    let grow = t.leaf(
        Style::default().w(Sizing::Grow(1.0)).h(Sizing::Fixed(10.0)),
        (0.0, 0.0),
    );
    let line_break = t.leaf(Style::default().absolute(), (0.0, 0.0));
    t.nodes[line_break as usize].breaks = true;
    let next = t.leaf(
        Style::default().w(Sizing::Grow(1.0)).h(Sizing::Fixed(10.0)),
        (0.0, 0.0),
    );
    t.close();
    t.layout();
    assert_eq!(rect(&t, grow).2, 52.0);
    // The next line is a height and a gap down, as when a line wraps by itself, and has its own room.
    assert_eq!(rect(&t, next), (0.0, 18.0, 100.0, 10.0));
}

#[test]
fn lower_priorities_give_way_first_when_a_row_does_not_fit() {
    // Three texts of width 100 and minimum 20 in 200: 100 to give up.
    let build = |priorities: [f32; 3]| {
        let mut t = Tree::default();
        t.open(Style::row().w(200.0));
        let leaves: Vec<u32> = priorities
            .iter()
            .map(|&p| t.wrap_leaf(Style::default().layout_priority(p), (100.0, 10.0), 20.0))
            .collect();
        t.close();
        t.layout();
        leaves.iter().map(|&l| rect(&t, l).2).collect::<Vec<f32>>()
    };
    // Equal priorities shrink together.
    let equal = build([0.0, 0.0, 0.0]);
    assert!(
        equal.iter().all(|w| (w - 200.0 / 3.0).abs() < 0.01),
        "{equal:?}"
    );
    // The others give 50 each.
    assert_eq!(build([1.0, 0.0, 0.0]), [100.0, 50.0, 50.0]);
    // The higher level shrinks only after the lower is at its minimum.
    assert_eq!(build([1.0, 1.0, 0.0]), [90.0, 90.0, 20.0]);
    // The negative one gives 80 first; the others split 20.
    assert_eq!(build([0.0, -1.0, 0.0]), [90.0, 20.0, 90.0]);
}

#[test]
fn a_grid_with_fixed_columns_places_spans_and_wraps_them() {
    let mut t = Tree::default();
    // Width 320, 3 columns, gap 10: columns of 100.
    let grid = t.open(Style::grid_cols(3).w(320.0).gap(10.0));
    let wide = t.leaf(Style::default().col_span(2), (10.0, 20.0));
    let one = t.leaf(Style::default(), (10.0, 20.0));
    // One column left is too few for a span of two.
    let a = t.leaf(Style::default(), (10.0, 20.0));
    let b = t.leaf(Style::default(), (10.0, 20.0));
    let wrapped = t.leaf(Style::default().col_span(2), (10.0, 30.0));
    // The span is capped at the column count.
    let whole = t.leaf(Style::default().col_span(9), (10.0, 20.0));
    t.close();
    t.layout();
    assert_eq!(rect(&t, wide), (0.0, 0.0, 210.0, 20.0));
    assert_eq!(rect(&t, one), (220.0, 0.0, 100.0, 20.0));
    assert_eq!(
        (rect(&t, a), rect(&t, b).0),
        ((0.0, 30.0, 100.0, 20.0), 110.0)
    );
    assert_eq!(rect(&t, wrapped), (0.0, 60.0, 210.0, 30.0));
    assert_eq!(rect(&t, whole), (0.0, 100.0, 320.0, 20.0));
    assert_eq!(rect(&t, grid).3, 120.0);
}

#[test]
fn an_offset_moves_an_element_without_moving_its_neighbors() {
    let mut t = Tree::default();
    let row = t.open(Style::row().items_start());
    let a = t.leaf(fixed(20.0, 10.0), (0.0, 0.0));
    let moved = t.open(fixed(20.0, 10.0).offset(5.0, -3.0));
    let inside = t.leaf(fixed(4.0, 4.0), (0.0, 0.0));
    t.close();
    let c = t.leaf(fixed(20.0, 10.0), (0.0, 0.0));
    t.close();
    t.layout();
    assert_eq!(rect(&t, row), (0.0, 0.0, 60.0, 10.0));
    assert_eq!((rect(&t, a).0, rect(&t, c).0), (0.0, 40.0));
    assert_eq!(rect(&t, moved), (25.0, -3.0, 20.0, 10.0));
    // Content moves along.
    assert_eq!((rect(&t, inside).0, rect(&t, inside).1), (25.0, -3.0));
}

#[test]
fn stretch_fills_the_height_of_each_line_in_wrapping_rows_and_grids() {
    for container in [
        Style::row().flex_wrap().w(100.0).gap(10.0),
        Style::grid_cols(2).w(100.0).gap(10.0),
    ] {
        let mut t = Tree::default();
        t.open(container.items_stretch());
        let tall = t.leaf(Style::default().w(45.0), (45.0, 30.0));
        let short = t.leaf(Style::default().w(45.0), (45.0, 10.0));
        // The second line has its own height; a stretched container passes it to its children.
        let own = t.leaf(Style::default().w(45.0).self_start(), (45.0, 25.0));
        let boxed = t.open(Style::column().w(45.0).items_start());
        let inside = t.leaf(Style::default().h_fill(), (10.0, 5.0));
        t.close();
        t.close();
        t.layout();
        assert_eq!((rect(&t, tall).3, rect(&t, short).3), (30.0, 30.0));
        assert_eq!(rect(&t, own).3, 25.0);
        assert_eq!((rect(&t, boxed).3, rect(&t, inside).3), (25.0, 25.0));
    }
    // self_stretch alone, and a fixed height is kept.
    let mut t = Tree::default();
    t.open(Style::grid_cols(3).w(300.0).items_start());
    let tall = t.leaf(Style::default(), (10.0, 40.0));
    let stretched = t.leaf(Style::default().self_stretch(), (10.0, 10.0));
    let fixed_height = t.leaf(Style::default().h(15.0).self_stretch(), (10.0, 10.0));
    t.close();
    t.layout();
    assert_eq!(rect(&t, tall).3, 40.0);
    assert_eq!(rect(&t, stretched).3, 40.0);
    assert_eq!(rect(&t, fixed_height).3, 15.0);
}

#[test]
fn margins_add_space_around_a_child() {
    let mut t = Tree::default();
    t.open(Style::column().w(100.0).items_start());
    let row = t.open(Style::row().items_start());
    let a = t.leaf(fixed(20.0, 10.0).m(5.0), (0.0, 0.0));
    let b = t.leaf(fixed(10.0, 10.0).mx(3.0), (0.0, 0.0));
    t.close();
    let fill = t.leaf(
        Style::default().w_fill().h(Sizing::Fixed(5.0)).mx(10.0),
        (0.0, 0.0),
    );
    t.layout();
    assert_eq!(rect(&t, row), (0.0, 0.0, 46.0, 20.0));
    assert_eq!(rect(&t, a), (5.0, 5.0, 20.0, 10.0));
    assert_eq!(rect(&t, b), (33.0, 0.0, 10.0, 10.0));
    // A filling child fills what its margins leave.
    assert_eq!(rect(&t, fill), (10.0, 20.0, 80.0, 5.0));
}

#[test]
fn absolute_children_take_no_space_and_sit_by_their_insets() {
    let mut t = Tree::default();
    let root = t.open(Style::row().p(10.0).items_start());
    let a = t.leaf(fixed(20.0, 20.0), (0.0, 0.0));
    let badge = t.leaf(
        fixed(10.0, 10.0).absolute().top(-4.0).right(-4.0),
        (0.0, 0.0),
    );
    let cover = t.leaf(Style::default().absolute().inset(0.0), (0.0, 0.0));
    let centered = t.leaf(
        fixed(10.0, 10.0).absolute().justify_self_center().self_center(),
        (0.0, 0.0),
    );
    let b = t.leaf(fixed(20.0, 20.0), (0.0, 0.0));
    t.layout();
    assert_eq!(rect(&t, root), (0.0, 0.0, 60.0, 40.0));
    assert_eq!(rect(&t, a), (10.0, 10.0, 20.0, 20.0));
    assert_eq!(rect(&t, b), (30.0, 10.0, 20.0, 20.0));
    assert_eq!(rect(&t, badge), (54.0, -4.0, 10.0, 10.0));
    // Set against both edges, it stretches between them; set against none, it aligns.
    assert_eq!(rect(&t, cover), (0.0, 0.0, 60.0, 40.0));
    assert_eq!(rect(&t, centered), (25.0, 15.0, 10.0, 10.0));
}

#[test]
fn scaled_and_translated_containers_size_and_transform_their_children() {
    let mut t = Tree::default();
    let root = t.open(Style::column().w(400.0).h(300.0).items_start());
    // Content-sized scaled row: two 40x20 children with gap 10 -> 90x20 local, 45x10 in parent.
    let fit_box = t.open(Style::row().gap(10.0).p(5.0));
    t.set_child_transform(
        fit_box,
        Transform {
            scale: 0.5,
            x: 12.0,
            y: -4.0,
        },
    );
    let a = t.leaf(fixed(40.0, 20.0), (0.0, 0.0));
    let b = t.leaf(fixed(40.0, 20.0), (0.0, 0.0));
    // Absolute children are placed against the container's own box, padding excluded and
    // `translate` included, although the box itself is not transformed.
    let badge = t.leaf(
        fixed(10.0, 10.0).absolute().right(0.0).bottom(0.0),
        (0.0, 0.0),
    );
    t.close();

    // Fixed viewport scaled by 0.5 gives its children 2x the local room.
    let view = t.open(Style::row().w(200.0).h(100.0));
    t.set_child_transform(
        view,
        Transform {
            scale: 0.5,
            x: 20.0,
            y: 10.0,
        },
    );
    let fill = t.leaf(Style::default().w_fill().h_fill(), (0.0, 0.0));
    let abs = t.leaf(
        fixed(60.0, 30.0).absolute().left(100.0).top(40.0),
        (0.0, 0.0),
    );
    // A float inside escapes the transform and stays in window space.
    let float = t.open_float(fixed(50.0, 20.0), Place::At(10.0, 15.0));
    t.close();
    t.close();
    t.close();
    t.layout();

    assert_eq!(rect(&t, root), (0.0, 0.0, 400.0, 300.0));
    // Padding stays unscaled: 90 * 0.5 + 10 = 55 wide, 20 * 0.5 + 10 = 20 tall.
    assert_eq!(rect(&t, fit_box), (0.0, 0.0, 55.0, 20.0));
    assert_eq!(
        t.window_rect(a as usize),
        Rect::new(17.0, 1.0, 20.0, 10.0),
        "content origin (5, 5) + translate (12, -4) + local (0, 0) * 0.5"
    );
    assert_eq!(
        t.window_rect(b as usize),
        Rect::new(42.0, 1.0, 20.0, 10.0),
        "second child at local x=50 -> 17 + 25 = 42"
    );
    assert_eq!(
        t.window_rect(badge as usize),
        Rect::new(62.0, 11.0, 5.0, 5.0),
        "pinned to the box's bottom-right corner, moved by its translate"
    );

    // Viewport sits below fit_box at y=20.
    assert_eq!(rect(&t, view), (0.0, 20.0, 200.0, 100.0));
    // Filling child gets 400x200 local room, which maps back to 200x100 on screen.
    assert_eq!(rect(&t, fill), (0.0, 0.0, 400.0, 200.0));
    assert_eq!(
        t.window_rect(fill as usize),
        Rect::new(20.0, 30.0, 200.0, 100.0)
    );
    assert_eq!(
        t.window_rect(abs as usize),
        Rect::new(70.0, 50.0, 30.0, 15.0)
    );
    // Float escapes to identity transform at window coordinates.
    assert_eq!(t.transform_of(float as usize), Transform::IDENTITY);
    assert_eq!(
        t.window_rect(float as usize),
        Rect::new(10.0, 15.0, 50.0, 20.0)
    );
}

#[test]
fn nested_child_transforms_compose_and_sanitize_inputs() {
    assert_eq!(sanitize_scale(0.0), 1.0);
    assert_eq!(sanitize_scale(-2.0), 1.0);
    assert_eq!(sanitize_scale(f32::NAN), 1.0);
    assert_eq!(sanitize_scale(f32::INFINITY), 1.0);
    assert_eq!(sanitize_scale(0.001), MIN_SCALE);
    assert_eq!(sanitize_scale(100.0), MAX_SCALE);
    assert_eq!(sanitize_translate(f32::NAN), 0.0);
    assert_eq!(sanitize_translate(f32::NEG_INFINITY), 0.0);

    let mut t = Tree::default();
    t.open(Style::column().w(400.0).h(300.0).items_start());
    let outer = t.open(Style::stack().w(200.0).h(200.0));
    t.set_child_transform(
        outer,
        Transform {
            scale: 0.5,
            x: 40.0,
            y: 20.0,
        },
    );
    let inner = t.open(Style::column().absolute().left(20.0).top(10.0));
    t.set_child_transform(
        inner,
        Transform {
            scale: 2.0,
            x: 6.0,
            y: 4.0,
        },
    );
    let leaf = t.leaf(fixed(30.0, 12.0), (0.0, 0.0));
    t.close();
    t.close();
    t.close();
    t.layout();

    // Inner sits at local (20, 10) -> window (40 + 10, 20 + 5) = (50, 25).
    // Inner's translate (6, 4) in outer-local space -> window +(3, 2) -> (53, 27).
    // Effective scale is 0.5 * 2.0 = 1.0, so leaf is 30x12 at (53, 27).
    assert_eq!(
        t.window_rect(leaf as usize),
        Rect::new(53.0, 27.0, 30.0, 12.0)
    );
}
