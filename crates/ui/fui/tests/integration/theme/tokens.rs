//! 绘制交互状态、控件高度与语义颜色。

use super::*;

#[derive(Default)]
struct Drawn {
    hovered: bool,
}

impl App for Drawn {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.canvas(100, 40).paint(|p| self.hovered = p.response().hovered());
    }
}

#[test]
fn painter_reports_the_interaction_state() {
    let mut harness = light(Drawn::default());
    harness.frame();
    assert!(!harness.app.hovered);
    harness.move_to((10.0, 10.0));
    assert!(harness.app.hovered);
}

#[derive(Default)]
struct Sizes {
    text: String,
    number: f64,
    choice: usize,
    heights: Vec<f32>,
}

impl App for Sizes {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let mut heights = Vec::new();
        ui.column().w(400).gap(4).children(|ui| {
            heights.push(ui.button("小").small().response().rect().h);
            heights.push(ui.button("中").response().rect().h);
            heights.push(ui.button("大").large().response().rect().h);
            heights.push(ui.text_input(&mut self.text).response().rect().h);
            heights.push(ui.text_input(&mut self.text).small().response().rect().h);
            let options = [(0, "甲"), (1, "乙")];
            heights.push(ui.select(&mut self.choice, &options).response().rect().h);
            heights.push(ui.number_input(&mut self.number, 0.0..=9.0).response().rect().h);
            heights.push(ui.tabs(&mut self.choice, &options).response().rect().h);
        });
        self.heights = heights;
    }
}

fn heights(theme: Theme) -> Vec<f32> {
    themed(theme, Sizes::default()).app.heights
}

#[test]
fn controls_take_their_height_from_the_theme() {
    let t = Theme::light();
    let (sm, md, lg) = (t.control_height_sm, t.control_height, t.control_height_lg);
    assert_eq!(heights(t), [sm, md, lg, md, sm, md, md, md]);

    let dense = Theme::light().compact();
    assert!(dense.control_height < md);
    let (sm, md, lg) = (
        dense.control_height_sm,
        dense.control_height,
        dense.control_height_lg,
    );
    assert_eq!(heights(dense), [sm, md, lg, md, sm, md, md, md]);
    // Rows shrink with the controls.
    assert_eq!(dense.row_height, 24.0);
    assert!(dense.row_height < t.row_height && dense.row_height <= dense.control_height);
}

#[test]
fn pressed_danger_differs_from_hovered_as_accent_does() {
    let sum = |c: Color| c.r + c.g + c.b;
    for t in [Theme::light(), Theme::dark()] {
        assert_ne!(t.danger_active, t.danger_hover);
        assert_ne!(t.danger_active, t.danger);
        // Pressed sits on the same side of the base color as the accent's.
        let accent = sum(t.accent_active) < sum(t.accent);
        assert_eq!(sum(t.danger_active) < sum(t.danger), accent);
    }
    let light = Theme::light();
    assert!(sum(light.danger_active) < sum(light.danger_hover));
}
