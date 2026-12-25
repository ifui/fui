//! 浮层方向与对齐位置。

use super::*;

/// A popover on `side`, aligned by `align`, around a button in the middle of the window.
struct Placed {
    side: fui::Side,
    align: fui::Align,
    /// Padding around the button, which moves it in the window.
    pad: f32,
}

impl App for Placed {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(self.pad)).children(|ui| {
            let r = ui.button("Open").response();
            ui.popover(&r).side(self.side).align(self.align).w(200).children(|ui| {
                ui.button("Inside").w_fill();
            });
        });
    }
}

fn placed(side: fui::Side, align: fui::Align, pad: f32) -> (Rect, Rect) {
    let mut harness = large(Placed { side, align, pad });
    harness.click(Role::Button, "Open");
    harness.frame();
    let rect = |name: &str| harness.get(Role::Button, name).rect();
    (rect("Open"), rect("Inside"))
}

#[test]
fn a_popover_goes_on_the_side_asked_for() {
    use fui::{Align, Side};
    let (button, panel) = placed(Side::Bottom, Align::Start, 160.0);
    assert!(panel.y > button.bottom() && panel.x >= button.x);
    let (button, panel) = placed(Side::Top, Align::Start, 160.0);
    assert!(panel.bottom() < button.y);
    let (button, panel) = placed(Side::Right, Align::Start, 160.0);
    assert!(panel.x > button.right());
    let (button, panel) = placed(Side::Left, Align::Start, 240.0);
    assert!(panel.right() < button.x);
    // Without room above, it goes below.
    let (button, panel) = placed(Side::Top, Align::Start, 20.0);
    assert!(panel.y > button.bottom());
}

#[test]
fn a_popover_is_aligned_along_its_side() {
    use fui::{Align, Side};
    let middle = |r: Rect| r.x + r.w / 2.0;
    let (button, start) = placed(Side::Bottom, Align::Start, 240.0);
    let (_, centered) = placed(Side::Bottom, Align::Center, 240.0);
    let (_, end) = placed(Side::Bottom, Align::End, 240.0);
    assert!((middle(centered) - middle(button)).abs() < 1.0);
    assert!(start.x > centered.x && centered.x > end.x);
    // The panel's padding and border are the same on both sides.
    let inset = start.x - button.x;
    assert!((button.right() - end.right() - inset).abs() < 1.0);
}
