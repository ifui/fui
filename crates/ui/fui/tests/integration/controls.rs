//! Switches, radios, collapsibles, number inputs and tables.

use std::time::Duration;

use crate::common::{sized, window};

use fui::accesskit::{Role, Toggled};
use fui::{Align, App, Key, Style, TableColumn, Theme, Ui};
use fui_test::{Harness, Setup};

#[test]
fn switch_owns_its_enlarged_target_without_stretching_the_track() {
    #[derive(Default)]
    struct Settings {
        on: bool,
        large: bool,
        disabled: bool,
        changes: u32,
        row_clicks: u32,
    }
    impl App for Settings {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let (_, row) = ui.row().w(120).h(64).center().children_with_response(|ui| {
                let switch = ui.switch(&mut self.on, "").aria_label("Sync").disabled(self.disabled);
                let switch = if self.large {
                    switch.min_w(72).min_h(40)
                } else {
                    switch
                };
                self.changes += u32::from(switch.changed());
            });
            self.row_clicks += u32::from(row.clicked());
        }
    }

    let mut h = Harness::with(Setup::new().size(160, 100).scale(2.0), Settings::default());
    let compact = h.only(Role::Switch);
    assert_eq!((compact.rect().w, compact.rect().h), (44.0, 20.0));
    h.app.large = true;
    h.frame();
    let switch = h.only(Role::Switch);
    let r = switch.rect();
    assert_eq!((r.w, r.h), (72.0, 40.0));
    assert_eq!(switch.id, compact.id);
    assert_eq!(switch.name(), Some("Sync"));
    let (x, y) = switch.center();

    let image = h.snapshot();
    let pixel = |x: f32, y: f32| {
        let (x, y) = ((2.0 * x) as u32, (2.0 * y) as u32);
        image.pixels[(y * image.width + x) as usize]
    };
    let background = image.pixels[0];
    for (inside, outside) in [(y - 9.5, y - 11.0), (y + 9.5, y + 11.0)] {
        assert_ne!(pixel(x, inside), background, "at the centered track edge");
        assert_eq!(pixel(x, outside), background, "outside the track edge");
    }
    assert_ne!(pixel(x + 17.5, y), background);
    assert_eq!(pixel(x + 19.0, y), background);

    let side = (r.x + 2.0, y);
    let top = (x, r.y + 2.0);
    h.press_at(side);
    assert_eq!(h.focused().map(|element| element.id), Some(switch.id));
    h.release_at((x, y));
    assert_eq!((h.app.on, h.app.changes), (true, 1));
    assert_eq!(h.only(Role::Switch).node.toggled(), Some(Toggled::True));
    h.press_at((x, y));
    h.release_at(top);
    assert_eq!((h.app.on, h.app.changes), (false, 2));
    h.press_at(top);
    h.release_at((x, r.y - 2.0));
    assert_eq!((h.app.on, h.app.changes, h.app.row_clicks), (false, 2, 0));
    h.key(Key::Space);
    assert_eq!((h.app.on, h.app.changes), (true, 3));

    h.app.disabled = true;
    h.frame();
    h.click_at(top);
    assert_eq!((h.app.on, h.app.changes), (true, 3));
}

#[derive(Default)]
struct Page {
    plan: u8,
    open: bool,
    body_built: u32,
    amount: f64,
    amount_changes: u32,
    picked: Option<usize>,
    activated: Option<usize>,
    row_clicks: u32,
    selection_changes: u32,
    enter_leaked: bool,
    menu_open: bool,
    hovered_row: Option<usize>,
    removed: Option<usize>,
    cells: Vec<(usize, usize)>,
}

impl App for Page {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.cells.clear();
        ui.container(Style::column().p(20).gap(10).w(360)).children(|ui| {
            for (value, name) in [(0u8, "免费"), (1, "专业"), (2, "团队")] {
                ui.radio(&mut self.plan, value, name);
            }
            let open = ui.collapsible("高级设置").children(|ui| {
                self.body_built += 1;
                ui.text("折叠的内容");
            });
            self.open = open.is_some();
            let amount = ui.number_input(&mut self.amount, 0.0..=10.0).response();
            self.amount_changes += u32::from(amount.changed());
            let columns = [
                TableColumn::new("名称"),
                TableColumn::new("大小").w(80).align(Align::End),
            ];
            let cells = &mut self.cells;
            let table = ui.table(&columns, 100).row_height(20.0).h(120);
            let result = table.selected(&mut self.picked).show(|row, i| {
                for column in 0..2 {
                    cells.push((i, column));
                    row.text(format_args!("{i}-{column}"));
                }
                row.tooltip(format_args!("第 {i} 行"));
            });
            if result.activated().is_some() {
                self.activated = result.activated();
            }
            self.row_clicks += u32::from(result.response().clicked());
            self.selection_changes += u32::from(result.response().changed());
            self.enter_leaked |= ui.key_pressed(Key::Enter);
            let menu = ui.context_menu(&result.response());
            let remove = menu.children(|ui| ui.menu_item("删除").clicked());
            self.menu_open = remove.is_some();
            self.hovered_row = result.hovered();
            if remove == Some(true) {
                self.removed = self.picked;
            }
        });
    }
}

fn page() -> Harness<Page> {
    let app = Page {
        amount: 5.0,
        ..Page::default()
    };
    sized(app, 400.0, 500.0)
}

mod basics;
mod disabled;
mod list;
mod table;
mod table_core;

/// A point in row `row`: a 20 px header, a 1 px line, then 20 px rows.
fn row_point(harness: &Harness<Page>, row: usize) -> (f32, f32) {
    let b = harness.only(Role::Table).node.bounds().unwrap();
    (
        b.x0 as f32 + 40.0,
        b.y0 as f32 + 21.0 + (row as f32 + 0.5) * 20.0,
    )
}
