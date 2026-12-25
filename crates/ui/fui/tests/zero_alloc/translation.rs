//! 翻译文本绘制不分配内存。

use super::*;

/// Translated text in every frame.
#[cfg(feature = "i18n")]
struct Translated;

#[cfg(feature = "i18n")]
impl App for Translated {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(16.0).gap(8.0)).children(|ui| {
            ui.heading(fui::t!("title"));
            ui.button(fui::t!("save")).tooltip(fui::t!("save.tooltip"));
        });
    }
}

#[cfg(feature = "i18n")]
#[test]
fn translated_text_does_not_allocate() {
    translations();
    let mut renderer = Offscreen::new(400.0, 300.0, 2.0).unwrap();
    let mut ctx = Context::new(Theme::light());
    let mut app = Translated;
    let points = [(30.0, 30.0), (200.0, 200.0), (40.0, 70.0)];
    for point in points {
        ctx.input.pointer = Some(point);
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
    assert_eq!(allocations, 0, "{allocations} allocations in 12 frames");
}
