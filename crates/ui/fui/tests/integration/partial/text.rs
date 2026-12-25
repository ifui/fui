//! 文本被挤压溢出与紧排文字换色后的完整重绘。

use super::*;

/// Wrapped text squeezed shorter than its lines leaves no stale lines behind.
#[test]
fn text_overflowing_its_squeezed_box_is_fully_redrawn() {
    struct Squeezed {
        text: &'static str,
    }
    impl App for Squeezed {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.container(Style::column().p(10)).children(|ui| {
                ui.container(Style::row().w(120).h(20).items_stretch()).children(|ui| {
                    ui.text(self.text);
                });
            });
        }
    }
    let first = "aaaa bbbb cccc dddd eeee ffff gggg";
    let second = "zzzz yyyy xxxx wwww vvvv uuuu tttt";
    let theme = Theme {
        motion: 0.0,
        ..Theme::light()
    };
    let mut partial = Offscreen::new(200.0, 120.0, 1.0).unwrap();
    let mut ctx = Context::new(theme);
    let mut app = Squeezed { text: first };
    ctx.frame(&mut partial, &mut app);
    ctx.frame(&mut partial, &mut app);
    app.text = second;
    ctx.frame(&mut partial, &mut app);

    let mut full = Offscreen::new(200.0, 120.0, 1.0).unwrap();
    let mut fresh = Context::new(theme);
    fresh.frame(&mut full, &mut Squeezed { text: second });
    let (a, b) = (partial.snapshot(), full.snapshot());
    let differ = a.pixels.iter().zip(&b.pixels).filter(|(x, y)| x != y).count();
    assert_eq!(differ, 0, "partial repaint left {differ} stale pixels");
}

/// Glyphs taller than their lines or tightly tracked still repaint completely on a color change.
#[test]
fn tight_text_is_fully_redrawn_when_its_color_changes() {
    struct Tight(Color);
    impl App for Tight {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().p(20).gap(24).children(|ui| {
                ui.text("Ågjpqy").text_size(28).line_height(8).text_color(self.0);
                ui.text("Wi").text_size(16).letter_spacing(-25).text_color(self.0);
            });
        }
    }
    let mut twins = Twins::new(|| Tight(Color::hex(0x111111)), (480.0, 360.0), 2.0, 1);
    twins.step(|_| {});
    twins.each(|_, app| app.0 = Color::hex(0x2563eb));
    twins.step(|_| {});
}
