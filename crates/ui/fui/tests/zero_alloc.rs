//! A settled frame allocates nothing.

#![allow(unsafe_code)] // The counting global allocator.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::BTreeSet;

use fui::{
    App, BoxShadow, Color, Context, FillRule, Frame, Keymap, Offscreen, Path, Rect, Shortcut,
    Sizing, StrokeStyle, Style, Theme, Ui,
};

fui::actions! {
    enum Command {
        Save = "save",
        Rescan = "rescan",
    }
}

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

// SAFETY: forwards to the system allocator, only counting on this thread.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        // SAFETY: the caller upholds the `GlobalAlloc::alloc` contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` came from this allocator (the system one) with `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count();
        // SAFETY: the caller upholds the `GlobalAlloc::realloc` contract.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

/// Installs the translations `translated_text_does_not_allocate` reads, once for the whole
/// program and before any test draws: installed while another test counts, they would change its
/// built-in text then, which allocates.
fn translations() {
    #[cfg(feature = "i18n")]
    {
        static INSTALLED: std::sync::Once = std::sync::Once::new();
        INSTALLED.call_once(|| {
            fui::i18n::Translations::new()
                .add(
                    "en-US",
                    "title = Notes\nsave = Save\n    .tooltip = Save the note",
                )
                .install();
        });
    }
}

/// `FUI_ALLOC_TRACE` prints a backtrace for each counted allocation.
fn count() {
    let _ = COUNTING.try_with(|on| {
        if on.get() {
            ALLOCATIONS.with(|n| n.set(n.get() + 1));
            on.set(false);
            if std::env::var_os("FUI_ALLOC_TRACE").is_some() {
                let bt = std::backtrace::Backtrace::force_capture().to_string();
                let ours: Vec<&str> = bt.lines().filter(|l| l.contains("fui")).take(8).collect();
                eprintln!("ALLOC\n{}", ours.join("\n"));
            }
            on.set(true);
        }
    });
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[derive(Default)]
struct Everything {
    tasks: Vec<&'static str>,
    count: u32,
    agree: bool,
    mode: u8,
    page: usize,
    name: String,
    input: Rect,
    frames: u64,
    /// Not displayed: changed text would need shaping again.
    saved: u32,
    selected: Option<u32>,
    picked: BTreeSet<u32>,
    sort: Option<fui::Sort>,
    city: usize,
    card: fui_render::Capture,
    path: Path,
    time: Option<fui::Time>,
    amount: i32,
    /// Longer than most: its dots are kept from frame to frame.
    secret: String,
}

const CITIES: [(usize, &str); 4] = [(0, "北京"), (1, "Berlin"), (2, "Lisbon"), (3, "Oslo")];

impl App for Everything {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.frames += 1;
        if self.frames == 1 {
            ui.toast("已保存").description("所有更改都已写入磁盘。").persistent();
            self.tasks = vec!["写", "审", "发"];
        }
        ui.reorderable(&mut self.tasks, |task| *task).row().show(|ui, task, _| {
            ui.text(*task);
        });
        ui.set_action_enabled(Command::Rescan, self.saved > 0);
        // Set again each frame, unchanged.
        ui.set_title(format_args!("点了 {} 次", self.count));
        ui.set_badge(self.count);
        if ui.action(Command::Save) {
            self.saved += 1;
        }
        let muted = ui.theme().muted_foreground;
        ui.menu_bar().children(|ui| {
            ui.menu("文件").children(|ui| {
                ui.menu_item("保存").action(Command::Save);
            });
            ui.menu("帮助").children(|ui| {
                ui.menu_item("关于");
            });
        });
        ui.row().w_fill().h(100).gap(8).children(|ui| {
            ui.column().w(200).children(|ui| {
                ui.tree(&mut self.selected).selection(&mut self.picked).children(|tree| {
                    tree.item(1, "src").default_open(true).children(|tree| {
                        tree.item(2, "main.rs").show();
                        tree.item(3, "lib.rs").show();
                    });
                    tree.item(4, "README.md").show();
                });
            });
            let columns = [
                fui::TableColumn::new("名称").sortable(),
                fui::TableColumn::new("大小").w(600).sortable().resizable(),
            ];
            let table = ui.table(&columns, 50).h(100).sort(&mut self.sort);
            table.show(|row, i| {
                row.text(format_args!("文件 {i}"));
                row.text(i * 3);
            });
        });
        ui.container(Style::column().p(16.0).gap(10.0).w_fill()).children(|ui| {
            ui.heading("你好，FUI").letter_spacing(0.5);
            // Punctuation fonts decided from the text around them.
            ui.text("他说“你好”。");
            ui.text("中文——English “引用”");
            ui.text(format_args!("点了 {} 次", self.count)).text_color(muted);
            ui.row().gap(8).children(|ui| {
                if ui.button(format_args!("点击 {}", self.count)).clicked() {
                    self.count += 1;
                }
                ui.checkbox(&mut self.agree, "同意");
                ui.segmented(&mut self.mode).small().children(|group| {
                    group.item(0, "关闭");
                    group.item(1, "原生");
                });
                ui.icon(fui::IconName::Folder);
                // Dashes that move each frame: the paths are copied and drawn again.
                let (path, offset) = (&mut self.path, self.frames as f32);
                ui.canvas(40, 16).paint(|p| {
                    path.clear();
                    path.move_to(2.0, 2.0).line_to(14.0, 14.0).line_to(2.0, 14.0).close();
                    p.fill_path(path, FillRule::EvenOdd, muted);
                    path.clear();
                    path.move_to(18.0, 8.0).line_to(38.0, 8.0);
                    let dashes = [4.0, 2.0];
                    p.stroke_path(path, StrokeStyle::new(2.0).dash(&dashes, offset), muted);
                });
                let refresh = ui.button("刷新").icon(fui::IconName::Refresh);
                refresh.icon_only().tooltip("刷新");
                ui.button("保存").action(Command::Save);
                ui.button("重新扫描").action(Command::Rescan);
                ui.pagination(&mut self.page, 10);
                ui.breadcrumb().children(|path| {
                    path.item("主页");
                    path.current("设置");
                });
                ui.steps(1).children(|steps| {
                    steps.item("账户");
                    steps.item("资料").description("姓名和头像");
                });
                ui.description_list().children(|list| {
                    list.item("状态").text("已发货");
                    list.item("次数").text(self.count);
                });
                ui.spacer();
            });
            let t = ui.theme();
            let opened = ui.local("opened", || 0u32);
            ui.local_mut("opened", || 0u32, |n| *n = opened);
            let card = ui
                .row()
                .p(8)
                .rounded_md()
                .bordered()
                .box_shadow(BoxShadow::new(6, t.shadow).offset(3, 1).spread(-1))
                .overflow_hidden()
                .hover(|s| s.bg(t.muted));
            card.focus_within(|s| s.ring(3, t.ring)).children(|ui| {
                ui.row().px(4).rounded_sm().bg(t.muted).overflow_hidden().children(|ui| {
                    ui.text("悬停时变色");
                });
            });
            ui.text("مرحبا بالعالم 2026، English").w_fill().selectable();
            let opened = ui
                .rich_text(|t| {
                    t.text("指派给 ");
                    t.tag("@alice", 1);
                    t.text("，见");
                    t.link("计划", 2);
                    t.text("，运行 ");
                    t.code("cargo test");
                    t.bold(" now").italic();
                    t.text(" مرحبا ");
                    t.link("بالعالم", 3);
                })
                .selectable()
                .clicked_key();
            self.saved += u32::from(opened.is_some());
            self.input = ui.text_input(&mut self.name).placeholder("输入文字").response().rect();
            let cities = ui.combobox(&mut self.city, &CITIES).placeholder("城市");
            cities.disabled_options(&[CITIES[1].0]);
            let mut closed = None;
            ui.tabs(&mut self.city, &CITIES).closable(&mut closed);
            ui.badge("Design").success().closable().closed();
            ui.time_input(&mut self.time);
            ui.number_input(&mut self.amount, 0..=100);
            ui.text_input(&mut self.secret).password();
        });
        ui.custom_area(7, Sizing::Fixed(200.0), Sizing::Fixed(80.0)).opaque();
        ui.scroll().style(Style::column().w_fill().h(120.0)).children(|ui| {
            for i in 0..20 {
                ui.text(format_args!("滚动区域第 {i} 行"));
            }
        });
        let list = ui.list(1000).estimated_row_height(16).h(32);
        list.row_key(|i| i).show(|ui, i| {
            ui.text(i);
        });
        ui.list(1000).row_height(24.0).style(Style::column().fill()).show(|ui, i| {
            ui.button(format_args!("第 {i} 行"));
        });
    }

    fn paint(&mut self, _key: u32, frame: &mut Frame<'_>, rect: Rect) {
        frame.rect(rect, Color::hex(0x202020));
        let card = Rect::new(rect.x + 10.0, rect.y + 10.0, 50.0, 30.0);
        frame.rounded(card, 4.0, Color::hex(0x3080ff));
        // Faded, then zoomed, as a dialog is when it opens.
        frame.capture_into(card, &mut self.card);
        frame.blend(&self.card, 4.0, 0.5, 1.0);
        frame.blend(&self.card, 4.0, 0.5, 0.96);
    }
}

fn center(r: Rect) -> (f32, f32) {
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

#[path = "zero_alloc/drag.rs"]
mod drag;
#[path = "zero_alloc/filtering.rs"]
mod filtering;
#[path = "zero_alloc/shaped_lines.rs"]
mod shaped_lines;
#[path = "zero_alloc/steady.rs"]
mod steady;
#[path = "zero_alloc/submenu.rs"]
mod submenu;
#[path = "zero_alloc/transform.rs"]
mod transform;
#[path = "zero_alloc/translation.rs"]
mod translation;
