//! 长标签换行、列表省略、行高、行数限制与对齐。

use super::*;

struct Paragraph {
    wrap: bool,
    after: Rect,
}

impl App for Paragraph {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().w(200).gap(4)).children(|ui| {
            let text =
                "CPU 渲染的立即模式 UI 框架：不创建 GPU 上下文，常驻内存更少，中文排版一流。";
            if self.wrap {
                ui.text(text);
            } else {
                ui.text(text).truncate();
            }
            self.after = ui.button("之后").response().rect();
        });
    }
}

#[test]
fn long_labels_wrap_to_their_container() {
    let mut y = [0.0; 2];
    for (k, wrap) in [false, true].into_iter().enumerate() {
        let mut harness = large(Paragraph {
            wrap,
            after: Rect::new(0.0, 0.0, 0.0, 0.0),
        });
        harness.frame();
        harness.frame();
        y[k] = harness.app.after.y;
    }
    // Wraps to at least three lines.
    let line = Theme::light().font_size * 1.5;
    assert!(
        y[1] >= y[0] + 2.0 * line,
        "before wrapping {}, after wrapping {}",
        y[0],
        y[1]
    );
}

struct LongRow {
    button: Rect,
}

impl App for LongRow {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let text = "第 1 行：CPU 合成，只画看得见的部分，其余的一概不画";
        ui.list(1).row_height(30.0).style(Style::column().w(200).h(120)).show(|ui, _| {
            ui.text(text);
            self.button = ui.button("选中").response().rect();
        });
    }
}

#[test]
fn list_rows_keep_text_on_one_line_with_an_ellipsis() {
    let mut harness = large(LongRow {
        button: Rect::new(0.0, 0.0, 0.0, 0.0),
    });
    harness.frame();
    harness.frame();
    assert!(
        harness.app.button.x + harness.app.button.w <= 200.5,
        "button pushed out of the row: {:?}",
        harness.app.button
    );
    let image = harness.snapshot();
    let px = |x: usize, y: usize| image.pixels[y * image.width as usize + x];
    let background = px(590, 390);
    let spilled = (32..120).any(|y| (0..200).any(|x| px(x, y) != background));
    assert!(!spilled, "text spilled out of the fixed-height row");
    let text_right = harness.app.button.x as usize;
    let ends_near_button =
        (0..30).any(|y| (text_right - 20..text_right).any(|x| px(x, y) != background));
    assert!(
        ends_near_button,
        "truncated text should reach the button (ellipsis)"
    );
}

struct Spaced;

const LONG: &str = "每一行都是三十像素高，换行以后也一样。";

impl App for Spaced {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().w(200).line_height(30).children(|ui| {
            ui.text("一行");
            ui.text(LONG);
            ui.rich_text::<()>(|t| {
                t.text("运行 ");
                t.code("cargo test");
            });
            ui.text("自己的").line_height(12);
            ui.heading("标题一");
            ui.sidebar_label("分组一");
        });
        ui.heading("标题二");
        ui.sidebar_label("分组二");
    }
}

#[test]
fn a_line_height_sets_the_height_of_each_line() {
    let mut harness = window(Spaced);
    harness.frame();
    // Text takes no pointer, so read heights from the accessibility tree.
    let tall = |role: Role, text: &str| f64::from(harness.get(role, text).rect().h);
    let height = |text: &str| tall(Role::Label, text);
    let heights = [height("一行"), height("运行 cargo test"), height("自己的")];
    assert_eq!(heights, [30.0, 30.0, 12.0]);
    let wrapped = height(LONG);
    assert!(wrapped >= 60.0 && wrapped % 30.0 == 0.0, "{wrapped}");
    // Headings and the text of built-in widgets keep their own.
    assert_eq!(tall(Role::Heading, "标题一"), tall(Role::Heading, "标题二"));
    assert_eq!(height("分组一"), height("分组二"));
}

struct Clamped;

const BODY: &str = "这条消息很长，会换成好几行，但最多只显示两行，其余的部分以省略号结尾。";

impl App for Clamped {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().w(160).children(|ui| {
            ui.text(BODY).line_height(20).line_clamp(2);
            let rich = ui.rich_text::<()>(|t| {
                t.bold("通知：");
                t.text(BODY);
            });
            rich.line_height(20).line_clamp(2);
        });
    }
}

#[test]
fn a_line_clamp_keeps_text_to_its_lines() {
    let mut harness = window(Clamped);
    harness.frame();
    // Text takes no pointer, so read heights from the accessibility tree.
    let height = |text: &str| f64::from(harness.get(Role::Label, text).rect().h);
    assert_eq!(
        [height(BODY), height(&format!("通知：{BODY}"))],
        [40.0, 40.0]
    );
}

struct Aligned(Align);

impl App for Aligned {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().w(200)).children(|ui| {
            ui.text("对齐的段落会按行对齐：最后一行比较短。").text_align(self.0);
        });
    }
}

#[test]
fn wrapped_lines_follow_the_text_alignment() {
    // The leftmost inked x of the last line.
    let last_line_start = |align: Align| {
        let mut harness = large(Aligned(align));
        harness.frame();
        let image = harness.snapshot();
        let (w, bg) = (image.width as usize, image.pixels[0]);
        let inked = |y: usize| (0..w).find(|&x| image.pixels[y * w + x] != bg);
        let last = (0..image.height as usize).rev().find(|&y| inked(y).is_some());
        inked(last.unwrap()).unwrap()
    };
    let (start, center, end) = (
        last_line_start(Align::Start),
        last_line_start(Align::Center),
        last_line_start(Align::End),
    );
    assert!(start < center && center < end, "{start} {center} {end}");
}
