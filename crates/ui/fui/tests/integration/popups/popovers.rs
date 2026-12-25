//! 浮层关闭、选择菜单与淡出。

use super::*;

#[derive(Default)]
struct Pop {
    open: bool,
    viewport: Option<Rect>,
    inside_clicks: u32,
}

impl App for Pop {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20)).children(|ui| {
            let r: Response = ui.button("更多").response();
            let shown = ui.popover(&r).children_with_viewport(|ui, view| {
                self.viewport = view;
                self.inside_clicks += u32::from(ui.button("面板里的按钮").clicked());
            });
            self.open = shown.is_some();
        });
    }
}

#[test]
fn popovers_close_on_escape_or_outside_press_and_fade_out() {
    let mut harness = animated(Pop::default());
    harness.click(Role::Button, "更多");
    harness.settle();
    assert!(harness.app.open);
    let button = harness.get(Role::Button, "面板里的按钮").rect();
    assert_eq!(harness.app.viewport.unwrap().intersect(button), button);
    harness.click(Role::Button, "面板里的按钮");
    assert!(harness.app.open);
    harness.click_at((590.0, 390.0));
    assert!(!harness.app.open);
    assert_eq!(harness.app.viewport, None, "no viewport during fade-out");
    harness.settle();
    harness.click(Role::Button, "更多");
    harness.settle();
    assert!(harness.app.open);
    // The button in it, drawn as it fades out, then gone.
    let at = harness.get(Role::Button, "面板里的按钮").center();
    let inside = |harness: &Harness<Pop>| {
        let image = harness.snapshot();
        image.pixels[at.1 as usize * image.width as usize + at.0 as usize]
    };
    let shown = inside(&harness);
    harness.key(Key::Escape);
    assert!(!harness.app.open);
    harness.advance(ms(16));
    let fading = inside(&harness);
    // A click there while it fades reaches nothing in it.
    let clicks = harness.app.inside_clicks;
    harness.click_at(at);
    assert_eq!(harness.app.inside_clicks, clicks);
    harness.settle();
    let gone = inside(&harness);
    assert!(
        shown != fading && fading != gone,
        "{shown:x} {fading:x} {gone:x}"
    );
    // A press on the toggle is not outside; its click closes.
    harness.click(Role::Button, "更多");
    harness.settle();
    assert!(harness.app.open);
    harness.click(Role::Button, "更多");
    assert!(!harness.app.open);
}
