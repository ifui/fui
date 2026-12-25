//! 条件标签与重排键控项保持焦点。

use super::*;

struct Todos {
    items: Vec<(u32, String)>,
}

impl App for Todos {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        for (key, text) in &mut self.items {
            ui.key(*key, |ui| {
                ui.text_input(text).placeholder("待办");
            });
        }
    }
}

#[test]
fn keyed_items_keep_focus_when_reordered() {
    let mut harness = large(Todos {
        items: vec![(1, "买菜".into()), (2, "写代码".into())],
    });
    harness.frame();
    harness.frame();
    harness.click_at(harness.all(Role::TextInput)[1].center());

    // Focus follows the keyed item.
    harness.app.items.swap(0, 1);
    harness.type_text("！");
    assert_eq!(harness.app.items[0], (2, "写代码！".into()));
    assert_eq!(harness.app.items[1], (1, "买菜".into()));
}
