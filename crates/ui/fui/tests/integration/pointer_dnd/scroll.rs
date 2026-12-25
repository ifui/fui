//! 拖拽靠近滚动区域边缘自动滚动。

use super::*;

struct Rows {
    height: f32,
    count: usize,
    first: f32,
}

impl Default for Rows {
    fn default() -> Self {
        Self {
            height: 100.0,
            count: 20,
            first: 0.0,
        }
    }
}

impl App for Rows {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.scroll().h(self.height).w(200).children(|ui| {
            for i in 0..self.count {
                let row = ui.key(i, |ui| {
                    ui.button(format_args!("Row {i}")).w_fill().response()
                });
                ui.drag_source(&row, || i);
                if i == 0 {
                    self.first = row.rect().y;
                }
            }
        });
    }
}

#[test]
fn a_drag_near_the_edge_of_a_scroll_area_scrolls_it_to_the_end() {
    let mut harness = window(Rows::default());
    let row = harness.get(Role::Button, "Row 0").center();
    harness.press_at(row);
    let top = harness.app.first;
    assert!(
        harness.move_to((row.0, 95.0)).repaint,
        "frames come while it scrolls"
    );
    // And stop at the end.
    harness.settle();
    let last = harness.get(Role::Button, "Row 19").node.bounds().unwrap();
    assert!(
        harness.app.first < top && last.y1 <= 100.5,
        "scrolled to the end"
    );
}

#[test]
fn a_drag_past_the_end_of_a_scroll_area_keeps_scrolling_it() {
    let mut harness = window(Rows::default());
    let row = harness.get(Role::Button, "Row 0").center();
    harness.press_at(row);
    let top = harness.app.first;
    // Past the bottom of the area, where an item carried to the end takes the pointer.
    harness.move_to((row.0, 140.0));
    harness.settle();
    let last = harness.get(Role::Button, "Row 19").node.bounds().unwrap();
    assert!(
        harness.app.first < top && last.y1 <= 100.5,
        "the list the drag came from scrolls to the end"
    );
}

#[test]
fn a_tall_area_scrolls_from_further_off_than_a_short_one() {
    let tall = Rows {
        height: 600.0,
        count: 40,
        ..Rows::default()
    };
    let mut harness = sized(tall, 400.0, 700.0);
    let row = harness.get(Role::Button, "Row 0").center();
    harness.press_at(row);
    let top = harness.app.first;
    // 90 pixels from the bottom of a 600 pixel area: past the least reach, inside its band.
    harness.move_to((row.0, 510.0));
    harness.advance(Duration::from_millis(200));
    assert!(
        harness.app.first < top,
        "a tall area scrolls from further off"
    );
}
