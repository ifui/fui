//! 空片段、换行、截断与逐字换色布局。

use super::*;

/// Edge cases: nothing at all, empty runs, a line break and a truncated line.
struct Edges;

impl App for Edges {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().w(160).gap(8).children(|ui| {
            ui.rich_text::<()>(|_| {}).aria_label("nothing");
            ui.rich_text(|t| {
                t.text("");
                t.link("", 1);
                t.bold("first\n");
                t.code("second");
            })
            .selectable()
            .aria_label("lines");
            ui.rich_text::<()>(|t| {
                t.bold("Ada: ");
                t.text("a line much too long to fit in the column");
            })
            .truncate()
            .aria_label("truncated");
        });
    }
}

#[test]
fn empty_runs_line_breaks_and_truncation_lay_out() {
    let mut harness = window(Edges);
    let height = |harness: &Harness<Edges>, name| {
        let (_, y0, _, y1) = bounds(&harness.get(Role::Label, name).node);
        y1 - y0
    };
    let line = height(&harness, "truncated");
    assert!(line > 10.0 && line < 30.0, "one line: {line}");
    assert!(
        height(&harness, "lines") > 1.5 * line,
        "the line break starts a second line"
    );
    let (x0, _, x1, _) = bounds(&harness.get(Role::Label, "truncated").node);
    assert!(x1 - x0 <= 160.5, "{x0}–{x1}");
    // Triple click selects the runs around the line break.
    let (x0, y0, ..) = bounds(&harness.get(Role::Label, "lines").node);
    for _ in 0..3 {
        harness.click_at((x0 as f32 + 4.0, y0 as f32 + 4.0));
    }
    assert_eq!(
        harness.key(Key::Copy).clipboard.as_deref(),
        Some("first\nsecond")
    );
    // A link without text is neither listed nor reached.
    assert!(harness.all(Role::Link).is_empty());
    harness.key(Key::Tab);
    assert_eq!(harness.focused(), None, "nothing has focus");
}

#[test]
fn changing_color_between_letters_keeps_their_positions() {
    struct Letters {
        text: &'static str,
        tail: &'static str,
        split: bool,
    }

    impl App for Letters {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.rich_text::<()>(|rt| {
                if self.split {
                    for (i, ch) in self.text.chars().enumerate() {
                        let color = if i % 2 == 0 { 0xff0000 } else { 0x0000ff };
                        rt.text(ch.encode_utf8(&mut [0; 4])).text_color(Color::hex(color));
                    }
                } else {
                    rt.text(self.text).text_color(Color::hex(0));
                }
                for ch in self.tail.chars() {
                    rt.text(ch.encode_utf8(&mut [0; 4])).text_color(Color::hex(0));
                }
            })
            .text_size(12.0);
        }
    }

    let mut fonts = fui_test::fonts();
    fonts.ui.extend([
        fui::FontSpec::Bytes(include_bytes!(
            "../../../../../../assets/fonts/NotoSansSC-Subset.ttf"
        )),
        fui::FontSpec::Bytes(include_bytes!(
            "../../../../../../assets/fonts/NotoSansArabic-Subset.ttf"
        )),
    ]);
    for (text, tail) in [("与执行中…", " 2s"), ("（「中", " 2s"), ("العربية", "")] {
        let render = |split| {
            let setup = fui_test::Setup::new().size(180.0, 40.0).fonts(fonts.clone());
            Harness::with(setup, Letters { text, tail, split })
        };
        let whole = render(false);
        let colored = render(true);
        // Both inks have zero green, so this channel records coverage even across color changes.
        for (i, (&a, &b)) in
            whole.snapshot().pixels.iter().zip(&colored.snapshot().pixels).enumerate()
        {
            assert_eq!(a & 0xff00, b & 0xff00, "{text} at pixel {i}");
        }
    }
}
