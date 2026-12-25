//! 打开下拉框按查询过滤不分配内存。

use super::*;

/// A combobox with its list open on a typed query.
#[derive(Default)]
struct Searching {
    city: usize,
    field: Rect,
}

impl App for Searching {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(16.0)).children(|ui| {
            let combobox = ui.combobox(&mut self.city, &CITIES).w(200);
            self.field = combobox.response().rect();
        });
    }
}

#[test]
fn an_open_combobox_filtering_by_a_query_does_not_allocate() {
    translations();
    let mut renderer = Offscreen::new(400.0, 300.0, 2.0).unwrap();
    let mut ctx = Context::new(Theme::light());
    let mut app = Searching::default();
    ctx.frame(&mut renderer, &mut app);
    ctx.input.pointer = Some(center(app.field));
    ctx.input.pressed = true;
    ctx.frame(&mut renderer, &mut app);
    ctx.input.released = true;
    ctx.frame(&mut renderer, &mut app);
    ctx.input.text.push_str("li");
    for _ in 0..5 {
        ctx.frame(&mut renderer, &mut app);
    }
    let list = |ctx: &Context| {
        let nodes = ctx.accessibility().nodes;
        let options = nodes.iter().filter(|(_, n)| n.role() == fui::accesskit::Role::ListBoxOption);
        options.filter_map(|(_, n)| n.label().map(str::to_owned)).collect::<Vec<_>>()
    };
    assert_eq!(list(&ctx), ["Berlin", "Lisbon"], "open and filtered");

    // Over the options, and off the list.
    let below = app.field.bottom();
    let points = [(60.0, below + 20.0), (60.0, below + 50.0), (380.0, 280.0)];
    ALLOCATIONS.with(|n| n.set(0));
    COUNTING.with(|on| on.set(true));
    for i in 0..12 {
        ctx.input.pointer = Some(points[i % points.len()]);
        ctx.frame(&mut renderer, &mut app);
    }
    COUNTING.with(|on| on.set(false));
    let allocations = ALLOCATIONS.with(Cell::get);
    assert_eq!(list(&ctx).len(), 2, "still open");
    assert_eq!(
        allocations, 0,
        "{allocations} allocations in 12 frames after settling"
    );
}
