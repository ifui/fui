//! 滑块、文本输入、拖放与分割条在变换中的交互。

use super::*;

#[test]
fn dragging_uses_the_scaled_thumb_and_keeps_capture_outside() {
    struct SliderNode {
        value: u32,
    }
    impl App for SliderNode {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().scale(2.0).p(4).children(|ui| {
                ui.slider(&mut self.value, 0..=100).w(100);
            });
        }
    }

    let mut h = window(SliderNode { value: 0 });
    let slider = h.only(Role::Slider);
    // Thumb radius is 8 local -> 16 window at 2x; usable track width is (100 - 16) * 2 = 168.
    let x = slider.rect().x + 16.0;
    let y = slider.center().1;
    h.press_at((x, y));
    h.move_to((x + 42.0, y));
    assert_eq!(h.app.value, 25);
    h.move_to((x + 210.0, y));
    assert_eq!(h.app.value, 100);
    h.release();
    h.move_to((x, y));
    assert_eq!(h.app.value, 100);
}

#[test]
fn slider_text_input_ime_and_cursor_work_inside_transformed_subtree() {
    struct NodeApp {
        scale: f32,
        pan: (f32, f32),
        gain: f32,
        name: String,
        slider_rect: Rect,
        input_rect: Rect,
    }
    impl App for NodeApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.stack()
                .fill()
                .overflow_hidden()
                .scale(self.scale)
                .translate(self.pan.0, self.pan.1)
                .children(|ui| {
                    ui.card().absolute().left(20).top(20).w(200).gap(8).children(|ui| {
                        self.slider_rect =
                            ui.slider(&mut self.gain, 0.0..=100.0).w(160).response().rect();
                        self.input_rect = ui
                            .text_input(&mut self.name)
                            .w(160)
                            .placeholder("Label")
                            .response()
                            .rect();
                    });
                });
        }
    }

    let mut harness = sized(
        NodeApp {
            scale: 0.5,
            pan: (60.0, 40.0),
            gain: 0.0,
            name: String::from("abc"),
            slider_rect: Rect::default(),
            input_rect: Rect::default(),
        },
        400.0,
        300.0,
    );

    // Drag slider from left track edge to exact midpoint, then right track edge.
    let sr = harness.app.slider_rect;
    assert_eq!(sr.w, 80.0);
    let sy = sr.y + sr.h / 2.0;
    harness.drag_at((sr.x + 4.0, sy), (sr.x + sr.w / 2.0, sy));
    assert_eq!(harness.app.gain, 50.0);
    harness.drag_at((sr.x + sr.w / 2.0, sy), (sr.right() - 4.0, sy));
    assert_eq!(harness.app.gain, 100.0);

    // Hovering text input sets I-beam cursor; clicking focuses, types and sets transformed IME.
    let ir = harness.app.input_rect;
    let out = harness.move_to((ir.x + ir.w / 2.0, ir.y + ir.h / 2.0));
    assert_eq!(out.cursor, CursorIcon::Text);

    let out = harness.click_at((ir.right() - 4.0, ir.y + ir.h / 2.0));
    assert!(out.ime, "text input should enable IME");
    let ime = out.ime_area.expect("focused input should report IME area");
    assert!(
        ir.contains(ime.x, ime.y),
        "IME area {ime:?} should fall inside transformed input rect {ir:?}"
    );
    harness.type_text("!");
    assert_eq!(harness.app.name, "abc!");
}

#[test]
fn drag_and_drop_and_track_pointer_work_inside_transformed_subtree() {
    #[derive(Default)]
    struct DragApp {
        source: Rect,
        target: Rect,
        area: Rect,
        dropped: Option<u32>,
        moves: u32,
    }
    impl App for DragApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.stack().fill().scale(0.5).translate(40.0, 20.0).children(|ui| {
                ui.row().absolute().left(20).top(20).gap(40).children(|ui| {
                    let src = ui.button("Source").w(100).response();
                    self.source = src.rect();
                    ui.drag_source(&src, || 7_u32);
                    let dst = ui.button("Target").w(100).response();
                    self.target = dst.rect();
                    if let Some(v) = ui.drop_target::<u32>(&dst).drop() {
                        self.dropped = Some(v);
                    }
                    let canvas = ui.canvas(100, 40).track_pointer().paint(|_| {});
                    self.area = canvas.rect();
                    if canvas.hovered() {
                        self.moves += 1;
                        ui.set_cursor(CursorIcon::Crosshair);
                    }
                });
            });
        }
    }

    let mut harness = window(DragApp::default());
    let src = rect_center(harness.app.source);
    let dst = rect_center(harness.app.target);
    harness.drag_at(src, dst);
    assert_eq!(harness.app.dropped, Some(7));

    let area = harness.app.area;
    let out = harness.move_to((area.x + 10.0, area.y + 10.0));
    assert_eq!(out.cursor, CursorIcon::Crosshair);
    harness.ctx.input.pointer = Some((area.x + 15.0, area.y + 10.0));
    assert!(
        harness.ctx.pointer_moved(),
        "track_pointer inside transformed canvas should request frames on motion"
    );
}

#[test]
fn a_drag_can_leave_the_scaled_subtree() {
    struct Board(bool);
    impl App for Board {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().scale(2.0).children(|ui| {
                let card = ui.button("Card").w(80).response();
                ui.drag_source(&card, || 1_u8);
            });
            let bin = ui.button("Bin").response();
            self.0 |= ui.drop_target::<u8>(&bin).drop() == Some(1);
        }
    }

    let mut h = window(Board(false));
    let card = h.get(Role::Button, "Card").center();
    let bin = h.get(Role::Button, "Bin").center();
    h.press_at((card.0 + 40.0, card.1));
    assert_eq!(h.move_to(bin).cursor, CursorIcon::Grabbing);
    h.release();
    assert!(h.app.0);
}

#[test]
fn a_divider_drag_changes_the_pane_size_in_local_pixels() {
    struct Panes(f32);
    impl App for Panes {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().scale(2.0).fill().children(|ui| {
                ui.resizable(&mut self.0).min(20).first(|_| {}).second(|_| {});
            });
        }
    }

    let mut h = window(Panes(70.0));
    let (x, y) = h.only(Role::Splitter).center();
    h.drag_at((x, y), (x + 40.0, y));
    assert_eq!(h.app.0, 90.0);
}
