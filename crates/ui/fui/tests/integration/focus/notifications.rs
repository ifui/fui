//! 焦点离开通知、部件内定位与滚动显现。

use super::*;

/// A field and a button as one widget of the app's own, returning the button's response.
struct Search<'a>(&'a mut String, &'a mut Vec<&'static str>);

impl Widget for Search<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.text_input(self.0);
        let go = ui.button("搜索").response();
        if go.focused() || go.lost_focus() {
            self.1.push("search");
        }
        go
    }
}

/// A combobox, whose input holds the keyboard for it, between a text input and a slider of two
/// thumbs.
#[derive(Default)]
struct Told {
    name: String,
    fruit: usize,
    low: f64,
    high: f64,
    query: String,
    lost: Vec<&'static str>,
    released: Vec<&'static str>,
}

impl App for Told {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let name = ui.text_input(&mut self.name).response();
        let fruit = ui.combobox(&mut self.fruit, &[(0, "苹果"), (1, "香蕉")]);
        let fruit = fruit.response();
        let volume = ui.range_slider(&mut self.low, &mut self.high, 0.0..=10.0);
        let volume = volume.aria_label("音量").response();
        ui.add(Search(&mut self.query, &mut self.lost));
        for (widget, response) in [("name", name), ("fruit", fruit), ("volume", volume)] {
            if response.lost_focus() {
                self.lost.push(widget);
            }
            if response.released() {
                self.released.push(widget);
            }
        }
    }
}

#[test]
fn widgets_are_told_when_the_keyboard_leaves_and_when_a_press_ends() {
    let mut harness = window(Told::default());
    // Into the name, then through its edit menu and out of it again.
    harness.key(Key::Tab);
    harness.secondary_click_at(harness.all(Role::TextInput)[0].center());
    harness.key(Key::Down);
    harness.key(Key::Escape);
    harness.frame();
    assert!(harness.app.lost.is_empty(), "the menu is the name's own");
    // On to the combobox, down its list and choosing there, then on.
    for key in [Key::Tab, Key::Down, Key::Down, Key::Enter, Key::Tab] {
        harness.key(key);
        harness.frame();
    }
    assert_eq!(harness.app.lost, ["name", "fruit"], "once each, on leaving");
    // From one thumb to the other is not leaving.
    harness.key(Key::Tab);
    harness.frame();
    assert_eq!(harness.app.lost, ["name", "fruit"]);
    // Typing in the app's own widget says nothing of the button beside the field.
    harness.key(Key::Tab);
    harness.type_text("a");
    assert_eq!(harness.app.query, "a");
    assert_eq!(harness.app.lost, ["name", "fruit", "volume"]);
    // Dragged and let go far from the slider.
    let at = harness.get(Role::Group, "音量").center();
    harness.press_at(at);
    harness.move_to((390.0, 290.0));
    assert!(harness.app.released.is_empty(), "still held");
    harness.release();
    harness.frame();
    assert_eq!(harness.app.released, ["volume"]);
}

/// Widgets whose own id is no Tab stop, and items that Tab passes over, each below the fold of a
/// dialog, where focus asked for waits for layout and then scrolls.
#[derive(Default)]
struct Deep {
    which: u8,
    at: Option<fui::Time>,
    fruit: usize,
    row: Option<u8>,
    opened: bool,
    ask: bool,
    scrolled: f32,
    asked: Option<fui::Response>,
}

impl App for Deep {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if !std::mem::replace(&mut self.opened, true) {
            ui.open_dialog("d");
        }
        ui.dialog("d").title("Deep").children(|ui| {
            let area = ui.scroll().h(100).children_with_response(|ui| {
                ui.column().h(200).children(|_| {});
                let options = [(0, "Apple"), (1, "Pear")];
                match self.which {
                    0 => ui.time_input(&mut self.at).response(),
                    1 => ui.combobox(&mut self.fruit, &options).response(),
                    2 => {
                        ui.radio(&mut self.fruit, 0, "Apple");
                        ui.radio(&mut self.fruit, 1, "Pear").response()
                    }
                    _ => {
                        let mut second = None;
                        ui.tree(&mut self.row).children(|tree| {
                            tree.item(0, "one").show();
                            second = Some(tree.item(1, "two").show());
                        });
                        second.expect("declared")
                    }
                }
            });
            (self.asked, self.scrolled) = (Some(area.0), ui.scroll_offset(&area.1));
            if std::mem::take(&mut self.ask) {
                ui.focus(&area.0);
            }
        });
    }
}

#[test]
fn focus_asked_of_a_widget_reaches_its_part_or_item_and_scrolls_to_it() {
    for which in 0..4 {
        let app = Deep {
            which,
            ..Deep::default()
        };
        let mut harness = window(app);
        harness.app.ask = true;
        for _ in 0..3 {
            harness.frame();
        }
        assert!(
            harness.app.asked.is_some_and(|r| r.focused()),
            "widget {which}"
        );
        // The 100 pixel area reaches past the 200 above the widget.
        assert!(
            harness.app.scrolled > 120.0,
            "widget {which}: {}",
            harness.app.scrolled
        );
    }
}
