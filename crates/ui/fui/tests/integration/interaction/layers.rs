//! 叠加层指针命中与同帧点击。

use super::*;

#[derive(Default)]
struct Layers {
    menu_open: bool,
    scrim: bool,
    menu_clicks: u32,
    base_clicks: u32,
}

impl App for Layers {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20.0).w_fill()).children(|ui| {
            let anchor = Rect::new(20.0, 20.0, 100.0, 30.0);
            if self.menu_open {
                ui.overlay(Place::Below(anchor)).style(Style::column()).children(|ui| {
                    self.menu_clicks += u32::from(ui.button("浮层按钮").clicked());
                });
            }
            // The overlay is above, though the button below is declared later.
            ui.container(Style::column().padding(Edges::xy(0.0, 34.0))).children(|ui| {
                self.base_clicks += u32::from(ui.button("底层按钮").clicked());
            });
            if self.scrim {
                ui.overlay(Place::Fill).style(Style::default()).children(|_| {});
            }
        });
    }
}

#[test]
fn overlays_receive_the_pointer_before_the_base_layer() {
    let mut harness = large(Layers {
        menu_open: true,
        ..Layers::default()
    });
    harness.frame();
    harness.frame();
    let at = harness.get(Role::Button, "浮层按钮").center();
    harness.click_at(at);
    assert_eq!((harness.app.menu_clicks, harness.app.base_clicks), (1, 0));

    // An empty full-window overlay blocks everything below, like a dialog scrim.
    harness.app.scrim = true;
    harness.frame();
    harness.click_at(at);
    assert_eq!((harness.app.menu_clicks, harness.app.base_clicks), (1, 0));
}

#[test]
fn a_release_and_the_next_press_in_one_frame_count_as_two_clicks() {
    let mut harness = large(Form::default());
    harness.frame();
    let at = harness.get(Role::Button, "按钮").center();
    harness.press_at(at);
    (
        harness.ctx.input.released,
        harness.ctx.input.pressed,
        harness.ctx.input.down,
    ) = (true, true, true);
    harness.frame();
    assert_eq!(harness.app.clicks, 1);
    harness.release();
    assert_eq!(harness.app.clicks, 2);
}

#[test]
fn a_press_and_release_in_one_frame_is_one_click() {
    let mut harness = large(Form::default());
    harness.frame();
    harness.ctx.input.pointer = Some(harness.get(Role::Button, "按钮").center());
    (harness.ctx.input.pressed, harness.ctx.input.released) = (true, true);
    harness.frame();
    assert_eq!(harness.app.clicks, 1);
}
