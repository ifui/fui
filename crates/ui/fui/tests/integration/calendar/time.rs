//! 时间输入、分段步进与十二小时制。

use super::*;

/// A time between 9 and 18, in a field.
#[derive(Default)]
struct Opening {
    time: Option<Time>,
    lost: u32,
}

impl App for Opening {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.field("开门").children(|ui| {
            let time = ui.time_input(&mut self.time).step(15);
            let time = time.min(Time::new(9, 0).unwrap());
            let time = time.max(Time::new(18, 0).unwrap()).response();
            self.lost += u32::from(time.lost_focus());
        });
    }
}

fn typed<A: App>(harness: &mut Harness<A>, text: &str) {
    for c in text.chars() {
        harness.type_text(c.encode_utf8(&mut [0; 4]));
    }
}

#[test]
fn a_time_is_typed_or_stepped_in_its_segments() {
    let mut harness = window(Opening::default());
    harness.ctx.set_locale(Locale::zh_cn());
    harness.frame();
    // The field's label names the whole, and each segment has its own name.
    harness.get(Role::Group, "开门");
    harness.key(Key::Tab);
    // A digit that no other can follow moves on; an input method's full width counts too.
    typed(&mut harness, "９");
    assert_eq!(harness.app.time, None, "the minute is still to come");
    typed(&mut harness, "30");
    assert_eq!(harness.app.time, Time::new(9, 30));
    harness.key(Key::Up);
    assert_eq!(harness.app.time, Time::new(9, 45));
    harness.key(Key::Left);
    typed(&mut harness, "20");
    assert_eq!(harness.app.time, Time::new(18, 0), "kept within the limits");
    assert_eq!(
        harness.app.lost, 0,
        "moving between segments stays in the field"
    );
    harness.key(Key::Backspace);
    assert_eq!(harness.app.time, None);
    // Without the keyboard, the buttons step the segment last focused, the minute here.
    harness.click(Role::Button, Locale::zh_cn().decrease);
    harness.frame();
    assert_eq!(harness.app.time, Time::new(18, 0), "45, kept within");
}

#[test]
fn a_locale_that_counts_to_12_adds_the_morning_or_afternoon() {
    // Written after the time in English, and before it in Traditional Chinese.
    for (locale, keys) in [(Locale::en(), "930p"), (Locale::zh_tw(), "下930")] {
        let mut harness = window(Opening::default());
        harness.ctx.set_locale(locale);
        harness.frame();
        harness.key(Key::Tab);
        for (n, c) in keys.chars().enumerate() {
            typed(&mut harness, c.encode_utf8(&mut [0; 4]));
            if n == 0 && locale.day_period_first {
                harness.key(Key::Right);
            }
        }
        // 21:30, kept to the latest.
        assert_eq!(harness.app.time, Time::new(18, 0), "{keys}");
        let period = harness.get(Role::SpinButton, locale.day_period).node;
        assert_eq!(period.value(), Some(locale.pm), "{keys}");
        // Assistive technology sets the hour as the segment reads: of the afternoon here.
        let request = ActionRequest {
            action: Action::SetValue,
            target_tree: TreeId::ROOT,
            target_node: harness.get(Role::SpinButton, locale.hour).id,
            data: Some(ActionData::Value("3".into())),
        };
        assert!(harness.ctx.accessibility_action(request));
        harness.frame();
        harness.frame();
        assert_eq!(harness.app.time, Time::new(15, 30), "{keys}");
    }
}

#[test]
fn a_time_input_without_steppers_keeps_typing_and_arrow_stepping() {
    struct Compact(Option<Time>);
    impl App for Compact {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.time_input(&mut self.0).step(15).no_steppers();
        }
    }
    let mut harness = window(Compact(None));
    harness.ctx.set_locale(Locale::zh_cn());
    harness.frame();
    assert!(harness.all(Role::Button).is_empty());
    harness.key(Key::Tab);
    typed(&mut harness, "0930");
    assert_eq!(harness.app.0, Time::new(9, 30));
    harness.key(Key::Up);
    assert_eq!(harness.app.0, Time::new(9, 45));
}
