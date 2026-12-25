//! 打开的子菜单不分配内存。

use super::*;

#[derive(Default)]
struct OpenSubmenu;

impl App for OpenSubmenu {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.menu_bar().children(|ui| {
            ui.menu("File").children(|ui| {
                ui.menu_item("New");
                ui.submenu("Recent").children(|ui| {
                    ui.menu_item("main.rs");
                    ui.menu_item("lib.rs");
                });
            });
        });
    }
}

#[test]
fn an_open_submenu_does_not_allocate() {
    translations();
    let mut renderer = Offscreen::new(600.0, 300.0, 2.0).unwrap();
    let mut ctx = Context::new(Theme {
        motion: 0.0,
        ..Theme::light()
    });
    let mut app = OpenSubmenu;
    ctx.frame(&mut renderer, &mut app);
    let find = |ctx: &Context, label: &str| {
        let nodes = ctx.accessibility().nodes;
        let (_, node) = nodes
            .iter()
            .find(|(_, n)| n.role() == fui::accesskit::Role::MenuItem && n.label() == Some(label))
            .unwrap();
        let b = node.bounds().unwrap();
        (((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
    };
    ctx.input.pointer = Some(find(&ctx, "File"));
    (ctx.input.pressed, ctx.input.down) = (true, true);
    ctx.frame(&mut renderer, &mut app);
    (ctx.input.released, ctx.input.down) = (true, false);
    ctx.frame(&mut renderer, &mut app);
    ctx.input.pointer = Some(find(&ctx, "Recent"));
    for _ in 0..4 {
        ctx.frame(&mut renderer, &mut app);
    }
    let item_a = find(&ctx, "main.rs");
    let item_b = find(&ctx, "lib.rs");
    for at in [item_a, item_b, item_a, item_b] {
        ctx.input.pointer = Some(at);
        ctx.frame(&mut renderer, &mut app);
    }

    ALLOCATIONS.with(|n| n.set(0));
    COUNTING.with(|on| on.set(true));
    for i in 0..12 {
        ctx.input.pointer = Some(if i % 2 == 0 { item_a } else { item_b });
        ctx.frame(&mut renderer, &mut app);
    }
    COUNTING.with(|on| on.set(false));
    let allocations = ALLOCATIONS.with(Cell::get);
    assert_eq!(
        allocations, 0,
        "{allocations} allocations in 12 frames with open submenu"
    );
}
