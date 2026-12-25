//! Toast 键盘测试：Tab 与 Shift+Tab 可达关闭按钮，Enter / Escape 可关闭。

use super::*;

#[test]
fn tab_and_shift_tab_reach_the_close_button_of_an_actionless_toast() {
    #[derive(Default)]
    struct Buttons(bool);

    impl App for Buttons {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.button("Before");
            ui.button("After");
            if !self.0 {
                self.0 = true;
                ui.toast("Offline").persistent();
            }
        }
    }

    let mut target = Offscreen::new(800.0, 600.0, 1.0).unwrap();
    let mut theme = Theme::light();
    theme.motion = 0.0;
    let mut ctx = Context::new(theme);
    let mut app = Buttons::default();
    let settle = |ctx: &mut Context, target: &mut Offscreen, app: &mut Buttons| {
        for _ in 0..3 {
            ctx.frame(target, app);
        }
    };
    let press =
        |ctx: &mut Context, target: &mut Offscreen, app: &mut Buttons, key: Key, shift: bool| {
            ctx.input.shift = shift;
            ctx.input.keys.push(key);
            ctx.frame(target, app);
            ctx.input.shift = false;
            settle(ctx, target, app);
        };

    settle(&mut ctx, &mut target, &mut app);
    let close = ctx.toasts[0].buttons[1].expect("has a close button");
    let close_node = ctx.focus_target(close).expect("close is focusable").1 as usize;
    assert_eq!(ctx.opacities[close_node], 0.0);

    // Tab: Before -> After -> Close, revealing the button; Escape dismisses the toast.
    for _ in 0..3 {
        press(&mut ctx, &mut target, &mut app, Key::Tab, false);
    }
    assert_eq!(ctx.focus, Some(close));
    let close_node = ctx.focus_target(close).expect("close is focusable").1 as usize;
    assert_eq!(ctx.opacities[close_node], 1.0);
    press(&mut ctx, &mut target, &mut app, Key::Escape, false);
    assert!(ctx.toasts.is_empty());

    // Shift+Tab reaches a fresh persistent toast directly and Enter dismisses it.
    app.0 = false;
    ctx.focus = None;
    settle(&mut ctx, &mut target, &mut app);
    let close = ctx.toasts[0].buttons[1].expect("has a close button");
    press(&mut ctx, &mut target, &mut app, Key::Tab, true);
    assert_eq!(ctx.focus, Some(close));
    press(&mut ctx, &mut target, &mut app, Key::Enter, false);
    assert!(ctx.toasts.is_empty());
}
