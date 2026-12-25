//! 输入法组合与过滤键入顺序。

use super::*;

#[test]
fn composing_does_not_filter_until_mixed_text_is_committed() {
    #[derive(Default)]
    struct Picker {
        selected: u8,
    }

    impl App for Picker {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.button("Other");
            ui.combobox(
                &mut self.selected,
                &[
                    (1, "工具Tool"),
                    (2, "Tool软件Kit"),
                    (3, "TOOL软件下载"),
                    (4, "tool"),
                ],
            );
        }
    }

    let mut harness = window(Picker::default());
    open(&mut harness);
    harness.type_text("tOOL");
    harness.frame();
    assert_eq!(
        options(&harness),
        ["工具Tool", "Tool软件Kit", "TOOL软件下载", "tool"]
    );

    let preedit = "ruanjian";
    assert!(harness.compose(preedit).ime);
    assert_eq!(harness.only(Role::ComboBox).node.value(), Some("tOOL"));
    assert_eq!(
        options(&harness),
        ["工具Tool", "Tool软件Kit", "TOOL软件下载", "tool"]
    );

    harness.type_text("软件");
    harness.frame();
    assert_eq!(options(&harness), ["Tool软件Kit", "TOOL软件下载"]);

    harness.type_text("kIT");
    harness.frame();
    assert_eq!(options(&harness), ["Tool软件Kit"]);
    harness.key(Key::Enter);
    assert_eq!(harness.app.selected, 2);
}

#[test]
fn keys_the_list_takes_leave_the_typing_order_intact() {
    let mut harness = window(Page::default());
    open(&mut harness);
    // In one frame: the list takes Down, and Backspace still removes the `x` typed before it.
    harness.ctx.input.text.push_str("ap");
    harness.ctx.input.push_key(Key::Down);
    harness.ctx.input.text.push('x');
    harness.ctx.input.push_key(Key::Backspace);
    harness.type_text("r");
    harness.frame();
    assert_eq!(harness.only(Role::ComboBox).node.value(), Some("apr"));
}
