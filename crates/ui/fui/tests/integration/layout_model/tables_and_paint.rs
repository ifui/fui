//! 表格高度上限、堆叠覆盖与标签布局缓存。

use super::*;

struct Tables;

impl App for Tables {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let columns = [fui::TableColumn::new("Name")];
        ui.column().w(300).gap(20).children(|ui| {
            ui.table(&columns, 3).show(|row, i| {
                row.text(i);
            });
            ui.table(&columns, 100).show(|row, i| {
                row.text(i);
            });
        });
    }
}

#[test]
fn a_table_is_as_tall_as_its_rows_up_to_a_limit() {
    use fui::accesskit::Role;
    let mut harness = window(Tables);
    harness.frame();
    harness.frame();
    let heights: Vec<f64> = (harness.all(Role::Table).iter())
        .map(|table| table.node.bounds().unwrap().height())
        .collect();
    let row = f64::from(harness.ctx.theme().row_height);
    assert_eq!(heights, [4.0 * row + 3.0, 240.0]);
}

#[test]
fn a_stack_draws_a_plain_box_over_what_comes_before_it() {
    const RED: Color = Color::hex(0xdc3d3d);
    const BLUE: Color = Color::hex(0x337aeb);
    struct Overlap;
    impl App for Overlap {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().children(|ui| {
                // Over a rounded box, which is not a base rect.
                ui.stack().size(120, 120).children(|ui| {
                    ui.container(Style::default().size(100, 100).rounded(12).bg(RED));
                    ui.container(Style::default().size(80, 80).offset(20, 20).bg(BLUE));
                });
                // Over text, drawn after the base rects.
                ui.stack().size(120, 60).children(|ui| {
                    ui.container(Style::column().size(120, 60).bg(RED)).children(|ui| {
                        ui.text("Covered");
                    });
                    ui.container(Style::default().size(120, 60).bg(BLUE));
                });
            });
        }
    }
    let harness = sized(Overlap, 200.0, 200.0);
    let image = harness.snapshot();
    let pixel = |x: u32, y: u32| image.pixels[(y * image.width + x) as usize] & 0xff_ffff;
    assert_eq!(pixel(50, 50), 0x33_7aeb);
    assert!((120..180).all(|y| (0..120).all(|x| pixel(x, y) == 0x33_7aeb)));
}

#[test]
fn kept_label_layouts_match_fresh_ones_as_labels_change() {
    #[derive(Clone, Copy)]
    struct Labels {
        first: &'static str,
        width: i32,
        clamp: u32,
        swap: bool,
    }
    impl App for Labels {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().gap(4).children(|ui| {
                let mut texts = [self.first, "AV kerning and trailing spaces  "];
                if self.swap {
                    texts.swap(0, 1);
                }
                ui.text(texts[0]).w(self.width);
                ui.text(texts[1]).text_sm().w(self.width + 15).line_clamp(self.clamp);
                // The same label at another width, in fewer lines.
                ui.text(self.first).w(self.width + 80);
            });
        }
    }
    let mut kept = Context::new(Theme::light());
    let mut out = Offscreen::new(240.0, 200.0, 1.0).unwrap();
    let mut fresh = Offscreen::new(240.0, 200.0, 1.0).unwrap();
    // Each step changes one thing: the text, the width, the line clamp, the order.
    for (first, width, clamp, swap) in [
        ("第一段中文说明文字，换行", 62, 3, false),
        ("第二段中文说明文字，换行", 62, 3, false),
        ("第二段中文说明文字，换行", 110, 3, false),
        ("第二段中文说明文字，换行", 110, 1, false),
        ("第二段中文说明文字，换行", 110, 1, true),
    ] {
        let mut labels = Labels {
            first,
            width,
            clamp,
            swap,
        };
        kept.frame(&mut out, &mut labels);
        Context::new(Theme::light()).frame(&mut fresh, &mut labels);
        let case = (first, width, clamp, swap);
        assert!(out.snapshot().pixels == fresh.snapshot().pixels, "{case:?}");
        let nodes = kept.accessibility().nodes;
        let heights: Vec<f64> = (nodes.iter())
            .filter(|(_, n)| n.value() == Some(first))
            .filter_map(|(_, n)| n.bounds().map(|b| b.height()))
            .collect();
        if !swap {
            assert!(heights[0] > heights[1], "{case:?}: {heights:?}");
        }
    }
}
