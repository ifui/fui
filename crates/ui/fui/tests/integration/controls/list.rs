//! 列表行指针与右键菜单。

use super::*;

#[test]
fn a_hovered_row_shows_its_own_tooltip() {
    let mut harness = page();
    let tooltip = |harness: &Harness<Page>| {
        let tip = harness.all(Role::Tooltip).pop()?;
        let mut texts = harness.all(Role::Label).into_iter();
        let text = texts.find(|text| tip.node.children().contains(&text.id))?;
        text.name().map(str::to_owned)
    };
    harness.move_to(row_point(&harness, 1));
    harness.frame();
    assert_eq!(harness.app.hovered_row, Some(1));
    assert_eq!(tooltip(&harness), None, "not shown before the hover delay");

    harness.advance(Duration::from_millis(600));
    assert_eq!(tooltip(&harness).as_deref(), Some("第 1 行"));

    // Right after one tooltip the next shows without the wait.
    harness.move_to(row_point(&harness, 2));
    harness.frame();
    assert_eq!(harness.app.hovered_row, Some(2));
    assert_eq!(tooltip(&harness).as_deref(), Some("第 2 行"));

    // Away for a while, the wait is back.
    harness.leave();
    harness.advance(Duration::from_millis(2400));
    harness.move_to(row_point(&harness, 1));
    harness.frame();
    assert_eq!(tooltip(&harness), None);
    harness.advance(Duration::from_millis(400));
    assert_eq!(tooltip(&harness).as_deref(), Some("第 1 行"));
}

#[derive(Default)]
struct Listing {
    list: Option<fui::Response>,
    menu: bool,
    count: u64,
}

impl App for Listing {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let list = ui.list(100).row_height(20.0).h(200).show(|ui, row| {
            ui.button(format_args!("第 {row} 行")).ghost().small();
        });
        self.menu |= ui
            .context_menu(&list)
            .children(|ui| ui.menu_item("全部复制").clicked())
            .is_some();
        self.list = Some(list);
        ui.slider(&mut self.count, 0..=1000).step(1);
    }
}

#[test]
fn a_list_reports_the_pointer_over_its_rows_and_opens_its_menu() {
    let mut harness = sized(Listing::default(), 300.0, 300.0);
    let r = harness.app.list.unwrap().rect();
    assert!(r.h > 100.0, "{r:?}");
    // A button in a row counts as over the list.
    let on = (r.x + 20.0, r.y + 10.0);
    harness.move_to(on);
    harness.frame();
    assert!(harness.app.list.unwrap().hovered());
    harness.secondary_click_at(on);
    harness.frame();
    assert!(harness.app.menu, "right click opens the list's menu");
}
