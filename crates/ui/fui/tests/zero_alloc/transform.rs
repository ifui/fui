//! 变换子树绘制不分配内存。

use super::*;

struct ScaledCanvas {
    zoom: f32,
    pan: (f32, f32),
    gain: f32,
    button: Rect,
}

impl App for ScaledCanvas {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.stack()
            .fill()
            .overflow_hidden()
            .scale(self.zoom)
            .translate(self.pan.0, self.pan.1)
            .children(|ui| {
                ui.card().absolute().left(20).top(20).w(200).gap(8).children(|ui| {
                    ui.heading("Node");
                    ui.slider(&mut self.gain, 0.0..=1.0);
                    self.button = ui.button("Run").response().rect();
                });
            });
    }
}

#[test]
fn a_transformed_subtree_does_not_allocate() {
    translations();
    let mut renderer = Offscreen::new(400.0, 300.0, 2.0).unwrap();
    let mut ctx = Context::new(Theme {
        motion: 0.0,
        ..Theme::light()
    });
    let mut app = ScaledCanvas {
        zoom: 0.5,
        pan: (40.0, 20.0),
        gain: 0.5,
        button: Rect::new(0.0, 0.0, 0.0, 0.0),
    };
    for _ in 0..3 {
        ctx.frame(&mut renderer, &mut app);
    }
    let hit = center(app.button);
    let points = [hit, (10.0, 10.0)];
    for at in points {
        ctx.input.pointer = Some(at);
        ctx.frame(&mut renderer, &mut app);
    }

    ALLOCATIONS.with(|n| n.set(0));
    COUNTING.with(|on| on.set(true));
    for i in 0..12 {
        ctx.input.pointer = Some(points[i % points.len()]);
        ctx.frame(&mut renderer, &mut app);
    }
    COUNTING.with(|on| on.set(false));
    let allocations = ALLOCATIONS.with(Cell::get);
    assert_eq!(
        allocations, 0,
        "{allocations} allocations in 12 frames with transformed subtree"
    );
}
