//! 稳定帧不分配内存。

use super::*;

#[test]
fn steady_frames_do_not_allocate() {
    translations();
    let mut renderer = Offscreen::new(800.0, 600.0, 2.0).unwrap();
    let mut ctx = Context::new(Theme::light());
    ctx.set_keymap(Keymap::new().bind("mod-s", Command::Save).bind("f5", Command::Rescan));
    let mut app = Everything {
        name: "已有内容 שלום".into(),
        selected: Some(2),
        picked: [2, 3].into_iter().collect(),
        sort: Some(fui::Sort::descending(1)),
        secret: "x".repeat(80),
        ..Everything::default()
    };

    for _ in 0..3 {
        ctx.frame(&mut renderer, &mut app);
    }
    ctx.input.pointer = Some(center(app.input));
    ctx.input.pressed = true;
    ctx.frame(&mut renderer, &mut app);
    ctx.input.released = true;
    ctx.frame(&mut renderer, &mut app);
    ctx.input.pointer = Some((400.0, 500.0));
    ctx.input.scroll = 2400.0;
    ctx.input.shortcuts.push(Shortcut::command('s'));
    for _ in 0..5 {
        ctx.frame(&mut renderer, &mut app);
    }

    // Check that the counter counts.
    COUNTING.with(|on| on.set(true));
    std::hint::black_box(Box::new(1u64));
    COUNTING.with(|on| on.set(false));
    assert_eq!(ALLOCATIONS.with(Cell::get), 1);
    ALLOCATIONS.with(|n| n.set(0));

    let points = [
        center(app.input),
        (400.0, 500.0),
        (60.0, 90.0),
        (10.0, 10.0),
    ];
    let mut outputs = Vec::with_capacity(16);
    COUNTING.with(|on| on.set(true));
    for i in 0..16 {
        ctx.input.pointer = Some(points[i % points.len()]);
        if i % 4 == 0 {
            ctx.input.shortcuts.push(Shortcut::command('s'));
        }
        outputs.push(ctx.frame(&mut renderer, &mut app));
    }
    COUNTING.with(|on| on.set(false));

    let allocations = ALLOCATIONS.with(Cell::get);
    assert!(
        outputs.iter().all(|o| o.drawn),
        "offscreen drawing always completes"
    );
    assert!(outputs.iter().all(|o| o.ime), "the input should keep focus");
    assert_eq!(app.saved, 5, "each ⌘S saves once");
    assert_eq!(
        allocations, 0,
        "{allocations} allocations in 16 frames after settling"
    );
}
