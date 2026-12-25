//! 超出保留行数的文本排形不分配内存。

use super::*;

/// More lines of text than the renderer keeps shaped at once.
struct Lines(u32);

impl App for Lines {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.0 += 1;
        // A background that changes makes every frame draw all of the text.
        let bg = Color::hex(if self.0.is_multiple_of(2) {
            0xffffff
        } else {
            0xfefefe
        });
        ui.row().flex_wrap().w_fill().bg(bg).children(|ui| {
            for i in 0..700 {
                ui.text(format_args!("n{i}"));
            }
        });
    }
}

#[test]
fn drawing_more_lines_than_are_kept_shaped_does_not_allocate() {
    let mut renderer = Offscreen::new(1600.0, 1200.0, 1.0).unwrap();
    let mut ctx = Context::new(Theme::light());
    let mut app = Lines(0);
    for _ in 0..8 {
        ctx.frame(&mut renderer, &mut app);
    }
    ALLOCATIONS.with(|n| n.set(0));
    COUNTING.with(|on| on.set(true));
    for _ in 0..8 {
        ctx.frame(&mut renderer, &mut app);
    }
    COUNTING.with(|on| on.set(false));
    let allocations = ALLOCATIONS.with(Cell::get);
    assert_eq!(allocations, 0, "{allocations} allocations in 8 frames");
}
