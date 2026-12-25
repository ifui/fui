//! 填充宽度、双击、回车、次级点击与行提示。

use super::*;

#[derive(Default)]
struct Filled {
    text: String,
    number: f64,
    level: f64,
    choice: usize,
    widths: [f32; 5],
}

impl App for Filled {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().w(300).gap(8)).children(|ui| {
            let button = ui.button("确定").w_fill().response();
            let text = ui.text_input(&mut self.text).w_fill().response();
            let slider = ui.slider(&mut self.level, 0.0..=1.0).w_fill().response();
            let options = [(0, "甲"), (1, "乙")];
            let select = ui.select(&mut self.choice, &options).w_fill().response();
            let number = ui.number_input(&mut self.number, 0.0..=9.0).w_fill().response();
            self.widths = [button, text, slider, select, number].map(|r| r.rect().w);
        });
    }
}

#[test]
fn w_fill_makes_each_control_take_the_container_width() {
    let mut harness = window(Filled::default());
    harness.frame();
    let [button, text, slider, select, number] = harness.app.widths;
    assert_eq!([button, text, slider, select], [300.0; 4]);
    assert!((200.0..300.0).contains(&number), "{number}");
}

#[test]
fn double_click_activates_a_table_row() {
    let mut harness = page();
    let at = row_point(&harness, 2);
    harness.click_at(at);
    assert_eq!((harness.app.picked, harness.app.activated), (Some(2), None));
    harness.click_at(at);
    assert_eq!(
        (harness.app.picked, harness.app.activated),
        (Some(2), Some(2))
    );
    assert_eq!(
        (harness.app.row_clicks, harness.app.selection_changes),
        (2, 1)
    );
}

#[test]
fn enter_activates_the_selected_row_and_is_not_passed_on() {
    let mut harness = page();
    harness.click_at(row_point(&harness, 0));
    harness.key(Key::Down);
    // Arrow selection is not a click.
    assert_eq!((harness.app.picked, harness.app.row_clicks), (Some(1), 1));
    harness.key(Key::Enter);
    assert_eq!(harness.app.activated, Some(1));
    assert!(
        !harness.app.enter_leaked,
        "enter still reached the ui after the table"
    );
}

#[test]
fn secondary_click_selects_the_row_and_opens_the_table_menu() {
    let mut harness = page();
    harness.secondary_click_at(row_point(&harness, 3));
    harness.frame();
    assert_eq!((harness.app.picked, harness.app.activated), (Some(3), None));
    assert!(harness.app.menu_open);
    assert_eq!(harness.app.row_clicks, 0);

    harness.click_at(harness.only(Role::MenuItem).center());
    harness.frame();
    assert_eq!(harness.app.removed, Some(3));
    assert!(!harness.app.menu_open);
}
