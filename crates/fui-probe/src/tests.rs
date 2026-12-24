//! Headless checks for the probe state and its input paths.

use std::time::Duration;

use fui::Key;
use fui::accesskit::Role;
use fui_test::{Harness, Setup};

use super::{CLIPBOARD_SAMPLE, Page, Probe};
use crate::report::Report;

fn showing(page: Page) -> Harness<Probe> {
    let mut harness = Harness::with(
        Setup::new().size(1100.0, 860.0),
        Probe::new(Report::collect()),
    );
    harness.app.page = page;
    harness.frame();
    harness
}

#[test]
fn the_overview_names_the_probe_and_its_system_report() {
    let harness = showing(Page::Overview);
    assert!(
        harness.find(Role::Heading, "FUI 真机探针").is_some(),
        "the title is a heading"
    );
    assert!(
        harness.find(Role::Button, "退出探针（关闭窗口）").is_some(),
        "the exit action is available"
    );
    assert!(
        harness.app.report.rows.iter().any(|(key, _)| key == "构建目标"),
        "the report includes its exact build target"
    );
    assert!(
        harness.find(Role::Heading, "测试机信息（启动时读取一次）").is_some(),
        "the report is on screen"
    );
}

#[test]
fn a_select_switches_the_page() {
    let mut harness = showing(Page::Overview);
    let selects = harness.all(Role::ComboBox);
    assert_eq!(selects.len(), 2, "page and appearance selects");

    harness.click_at(selects[0].center());
    harness.click_at(harness.get(Role::ListBoxOption, "文本输入").center());

    assert_eq!(harness.app.page, Page::Input);
    assert!(
        harness.find(Role::TextInput, "单行输入（测试中文输入法）").is_some(),
        "the input page is now visible"
    );
}

#[test]
fn an_ime_composition_is_not_state_until_it_commits() {
    let mut harness = showing(Page::Input);
    assert_eq!(
        harness.all(Role::TextInput).len(),
        1,
        "one single-line field"
    );
    assert!(
        harness
            .find(Role::MultilineTextInput, "多行输入（测试换行、插入与粘贴）")
            .is_some(),
        "the multiline field is on the same page"
    );

    harness.click(Role::TextInput, "单行输入（测试中文输入法）");
    let composing = harness.compose("kylin");
    assert!(composing.ime, "the focused editable input enables the IME");
    assert_eq!(
        harness.app.single, "",
        "pre-edit text is not the app's state yet"
    );

    harness.type_text("麒麟输入法");
    assert_eq!(harness.app.single, "麒麟输入法");
    harness.key(Key::Enter);
    assert_eq!(harness.app.submissions, 1);
    assert!(
        harness
            .app
            .events
            .last()
            .is_some_and(|line| line.contains("单行输入按 Enter 提交")),
        "the submission is recorded in the recent-event log"
    );
}

#[test]
fn the_controls_change_their_state() {
    let mut harness = showing(Page::Controls);
    harness.click(Role::Button, "点击计数：0");
    assert_eq!(harness.app.clicks, 1);
    assert!(harness.find(Role::Button, "点击计数：1").is_some());

    harness.click(Role::CheckBox, "复选框（点击勾选）");
    assert!(harness.app.checked);
    harness.click(Role::Switch, "开关（键盘空格也可操作）");
    assert!(!harness.app.enabled);
}

#[test]
fn the_progress_animation_ends_and_stops_asking_for_frames() {
    let mut harness = showing(Page::Controls);
    let started = harness.click(Role::Button, "开始进度动画（约 4 秒）");
    assert!(harness.app.animation_started.is_some());
    assert!(
        started.wake.is_some(),
        "the animation schedules its next frame"
    );

    harness.advance(Duration::from_secs(1));
    assert!(
        harness.app.progress > 0.0 && harness.app.progress < 1.0,
        "the bar is partway at one second, got {}",
        harness.app.progress
    );
    harness.advance(Duration::from_secs(4));
    assert!(harness.app.animation_done);
    assert!(harness.app.animation_started.is_none());
    assert_eq!(harness.app.progress, 1.0);
    let after = harness.frame();
    assert!(!after.repaint, "no continuous repaint is requested");
    assert!(after.wake.is_none(), "no timer is left behind");
}

#[test]
fn copying_is_a_user_action_and_not_logged_as_clipboard_content() {
    let mut harness = showing(Page::Files);
    let click = harness.click(Role::Button, "复制测试文本");
    assert_eq!(click.clipboard.as_deref(), Some(CLIPBOARD_SAMPLE));
    assert!(harness.app.clipboard_status.contains("已安排复制"));
    let last = harness.app.events.last().expect("an event is recorded");
    assert!(last.contains("已请求复制测试文本"));
    assert!(
        !last.contains(CLIPBOARD_SAMPLE),
        "the sample text is not copied into the event log"
    );
}
