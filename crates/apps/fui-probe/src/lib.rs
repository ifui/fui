//! FUI 真机兼容性探针。
//!
//! The probe is a local diagnostic application for Phase 0. It draws with
//! `fui` on the CPU, exercises the input and system-integration paths that
//! matter on real desktops, and never contacts the network.

mod pages;
mod report;

#[cfg(test)]
mod tests;

use std::path::PathBuf;

use fui::{App, Appearance, FileDialogOutcome, Locale, Options, Ui};

use report::Report;

const APPEARANCES: [(Appearance, &str); 3] = [
    (Appearance::System, "跟随系统"),
    (Appearance::Light, "浅色"),
    (Appearance::Dark, "深色"),
];

const PAGES: [(Page, &str); 5] = [
    (Page::Overview, "概览"),
    (Page::Input, "文本输入"),
    (Page::Controls, "鼠标与动画"),
    (Page::Files, "文件与剪贴板"),
    (Page::Stress, "虚拟列表"),
];

const MAX_EVENTS: usize = 6;
const ANIMATION_SECS: f64 = 4.0;
const LIST_ROWS: usize = 10_000;
const CLIPBOARD_SAMPLE: &str = "FUI 真机探针剪贴板测试 123 ABC";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Overview,
    Input,
    Controls,
    Files,
    Stress,
}

impl Page {
    fn label(self) -> &'static str {
        PAGES
            .iter()
            .find_map(|(page, label)| (*page == self).then_some(*label))
            .unwrap_or("未知页面")
    }
}

fn appearance_label(appearance: Appearance) -> &'static str {
    APPEARANCES
        .iter()
        .find_map(|(value, label)| (*value == appearance).then_some(*label))
        .unwrap_or("未知外观")
}

/// The app state. Everything here is local to this process and is never uploaded.
struct Probe {
    report: Report,
    page: Page,
    appearance: Appearance,
    events: Vec<String>,
    event_seq: u64,
    single: String,
    multi: String,
    submissions: u32,
    clicks: u32,
    checked: bool,
    enabled: bool,
    volume: f64,
    progress: f64,
    animation_started: Option<f64>,
    animation_done: bool,
    dropped: Vec<PathBuf>,
    clipboard_status: String,
    file_dialog_status: String,
    dialog_paths: Vec<PathBuf>,
    list_selected: Option<usize>,
}

impl Probe {
    fn new(report: Report) -> Self {
        Self {
            report,
            page: Page::Overview,
            appearance: Appearance::System,
            events: Vec::new(),
            event_seq: 0,
            single: String::new(),
            multi: String::new(),
            submissions: 0,
            clicks: 0,
            checked: false,
            enabled: true,
            volume: 35.0,
            progress: 0.0,
            animation_started: None,
            animation_done: false,
            dropped: Vec::new(),
            clipboard_status: "尚未读取剪贴板。".into(),
            file_dialog_status: "尚未打开文件对话框。".into(),
            dialog_paths: Vec::new(),
            list_selected: None,
        }
    }

    fn record(&mut self, message: impl Into<String>) {
        self.event_seq += 1;
        self.events.push(format!("#{:03} {}", self.event_seq, message.into()));
        if self.events.len() > MAX_EVENTS {
            let excess = self.events.len() - MAX_EVENTS;
            self.events.drain(..excess);
        }
    }

    fn page_content(&mut self, ui: &mut Ui<'_>, events: &mut Vec<String>, now: f64) {
        match self.page {
            Page::Overview => self.overview(ui, events),
            Page::Input => self.input(ui, events),
            Page::Controls => self.controls(ui, events, now),
            Page::Files => self.files(ui, events),
            Page::Stress => self.stress(ui, events),
        }
    }
}

impl App for Probe {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let now = ui.elapsed().as_secs_f64();
        let mut events = Vec::new();

        // Advance the one continuous animation. The repaint request is added
        // after drawing, and disappears as soon as the animation reaches 100%.
        if let Some(started) = self.animation_started {
            let progress = ((now - started) / ANIMATION_SECS).clamp(0.0, 1.0);
            self.progress = progress;
            if progress >= 1.0 {
                self.animation_started = None;
                self.animation_done = true;
                events.push(format!("进度动画完成（约 {ANIMATION_SECS:.0} 秒）"));
            }
        }

        // File dialog outcomes are delivered on exactly one frame, regardless
        // of which page the user is looking at when the dialog closes.
        if let Some(outcome) = ui.file_dialog_outcome("open") {
            match outcome {
                FileDialogOutcome::Chosen(paths) => {
                    let paths: Vec<PathBuf> = paths.to_vec();
                    self.dialog_paths = paths;
                    self.file_dialog_status =
                        format!("已选择 {} 个文件；下面显示路径。", self.dialog_paths.len());
                    events.push(format!(
                        "文件对话框：选择了 {} 个文件",
                        self.dialog_paths.len()
                    ));
                }
                FileDialogOutcome::Cancelled => {
                    self.file_dialog_status = "文件对话框已取消（这是有效结果）。".into();
                    events.push("文件对话框：已取消".into());
                }
                FileDialogOutcome::Unavailable => {
                    self.file_dialog_status =
                        "当前系统无法显示文件对话框（Unavailable）：记录桌面会话/portal。".into();
                    events.push("文件对话框：系统不可用（Unavailable）".into());
                }
                _ => {}
            }
        }

        let dropped_now = ui.dropped_files();
        if !dropped_now.is_empty() {
            self.dropped = dropped_now.to_vec();
            self.page = Page::Files;
            events.push(format!(
                "拖入文件：{} 个（已切到“文件与剪贴板”）",
                self.dropped.len()
            ));
        }

        ui.column().fill().p(20).gap(12).children(|ui| {
            ui.row().w_fill().gap(12).children(|ui| {
                ui.title("FUI 真机探针");
                ui.badge(format_args!(
                    "v{} · 基线 CPUI 19c602d",
                    env!("CARGO_PKG_VERSION")
                ))
                .primary();
            });
            ui.text("CPU 软件渲染 · Phase 0 兼容性测试 · 本地交互，不联网、不写配置。")
                .muted();

            ui.row().w_fill().gap(10).children(|ui| {
                ui.text("页面").muted();
                if ui.select(&mut self.page, &PAGES).changed() {
                    events.push(format!("切换到页面：{}", self.page.label()));
                }
                ui.text("外观").muted();
                if ui.select(&mut self.appearance, &APPEARANCES).changed() {
                    ui.set_appearance(self.appearance);
                    events.push(format!("外观：{}", appearance_label(self.appearance)));
                }
                ui.text("提示：先测概览与文本输入，再逐页操作。").muted();
            });

            ui.scroll().fill().w_fill().children(|ui| {
                self.page_content(ui, &mut events, now);
            });

            for event in events.drain(..) {
                self.record(event);
            }

            ui.column().w_fill().gap(2).children(|ui| {
                ui.text(format_args!("最近事件（最多 {MAX_EVENTS} 条）")).muted();
                if self.events.is_empty() {
                    ui.text("尚无操作。按钮点击、页面切换等会记在这里。").muted();
                } else {
                    for line in &self.events {
                        ui.text(line).muted();
                    }
                }
            });
        });

        if self.animation_started.is_some() {
            ui.request_repaint_after(std::time::Duration::from_millis(16));
        }
    }
}

/// Runs the real-machine compatibility probe on the current desktop session.
///
/// # Errors
///
/// Returns [`fui::Error`] when a window cannot be created or the desktop event
/// loop fails to start (for example, when no graphical session is available).
pub fn run() -> Result<(), fui::Error> {
    let options = Options::new("FUI 真机探针")
        .size(980.0, 760.0)
        .min_size(720.0, 560.0)
        .locale(Locale::zh_cn());
    fui::run(options, Probe::new(Report::collect()))
}
