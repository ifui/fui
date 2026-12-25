//! 拖拽进行中的指针移动不分配内存。

use super::*;

struct DragDemo {
    source: Rect,
    target: Rect,
}

impl App for DragDemo {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.row().p(16).gap(16).children(|ui| {
            let src = ui.button("Tab A").response();
            self.source = src.rect();
            ui.drag_source(&src, || 42_u32);
            let dst = ui.button("Tab B").response();
            self.target = dst.rect();
            let _ = ui.drop_target::<u32>(&dst).hovered();
        });
        if ui.drag_payload::<u32>().is_some() {
            ui.drag_preview(|ui| {
                ui.text("Tab A");
            });
        }
    }
}

#[test]
fn active_drag_motion_does_not_allocate() {
    translations();
    let mut renderer = Offscreen::new(400.0, 200.0, 2.0).unwrap();
    let mut ctx = Context::new(Theme {
        motion: 0.0,
        ..Theme::light()
    });
    let mut app = DragDemo {
        source: Rect::new(0.0, 0.0, 0.0, 0.0),
        target: Rect::new(0.0, 0.0, 0.0, 0.0),
    };
    ctx.frame(&mut renderer, &mut app);
    let src = center(app.source);
    let dst = center(app.target);
    ctx.input.pointer = Some(src);
    (ctx.input.pressed, ctx.input.down) = (true, true);
    ctx.frame(&mut renderer, &mut app);
    // Cross the drag threshold and warm up the preview overlay.
    for at in [dst, (dst.0 + 4.0, dst.1 + 4.0), dst] {
        ctx.input.pointer = Some(at);
        ctx.frame(&mut renderer, &mut app);
    }

    ALLOCATIONS.with(|n| n.set(0));
    COUNTING.with(|on| on.set(true));
    for i in 0..12 {
        ctx.input.pointer = Some((dst.0 + (i % 3) as f32 * 4.0, dst.1));
        ctx.frame(&mut renderer, &mut app);
    }
    COUNTING.with(|on| on.set(false));
    let allocations = ALLOCATIONS.with(Cell::get);
    assert_eq!(
        allocations, 0,
        "{allocations} allocations in 12 frames while dragging"
    );
}
