//! 选择器展开菜单并选取选项。

use super::*;

#[derive(Default)]
struct Choose {
    selected: usize,
    changed: u32,
}

impl App for Choose {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20)).children(|ui| {
            let options = [(0, "苹果"), (1, "香蕉"), (2, "很长很长的橙子")];
            let select = ui.select(&mut self.selected, &options);
            self.changed += u32::from(select.changed());
        });
    }
}

#[test]
fn select_opens_a_menu_and_picks_an_option() {
    let mut harness = large(Choose {
        selected: 2,
        ..Choose::default()
    });
    let field = harness.only(Role::ComboBox).rect();
    assert!(
        field.w > 100.0,
        "width follows the longest option: {field:?}"
    );
    harness.click_at(harness.only(Role::ComboBox).center());
    // The first item touches the menu's top edge.
    let first = (field.x + 20.0, field.bottom() + 4.0 + 1.0 + 4.0 + 6.0);
    harness.click_at(first);
    assert_eq!((harness.app.selected, harness.app.changed), (0, 1));
    assert_eq!(
        harness.only(Role::ComboBox).rect(),
        field,
        "width stays when the selection changes"
    );
    harness.click_at(first);
    assert_eq!(harness.app.selected, 0);
    harness.click_at(harness.only(Role::ComboBox).center());
    harness.key(Key::Escape);
    harness.click_at(first);
    assert_eq!((harness.app.selected, harness.app.changed), (0, 1));
}
