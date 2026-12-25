//! 窗口视图的单元测试：装饰切换、文件对话框、注意力请求、缩放边缘与帧间隔。

use super::*;

#[test]
fn decorations_change_only_when_the_setting_changes() {
    assert_eq!(decoration_change(true, None, false), None);
    for current in [true, false] {
        assert_eq!(decoration_change(current, Some(current), false), None);
        let supported = !MOBILE && !cfg!(target_arch = "wasm32");
        assert_eq!(
            decoration_change(current, Some(!current), false),
            supported.then_some(!current)
        );
        assert_eq!(
            decoration_change(current, Some(!current), true),
            (supported && !cfg!(windows)).then_some(!current)
        );
    }
}

#[test]
fn an_old_dialog_cannot_consume_a_new_request_with_the_same_id() {
    let id = Id::ROOT.with("open");
    let old = Arc::new(id);
    let current = Arc::new(id);
    let mut pending = Some(Arc::clone(&current));
    assert_eq!(finish_file_dialog(&mut pending, &old), None);
    assert_eq!(finish_file_dialog(&mut pending, &current), Some(id));
    assert_eq!(finish_file_dialog(&mut pending, &current), None);
}

#[test]
fn asking_for_attention_every_frame_asks_once_until_the_window_is_focused() {
    let mut asked = Asked::default();
    let (critical, passing) = (Some(Attention::Critical), Some(Attention::Informational));
    assert_eq!(asked.ask(critical), Some(critical));
    assert_eq!(asked.ask(critical), None, "not restarted");
    assert_eq!(asked.ask(passing), Some(passing));
    asked.focus(true);
    assert_eq!(asked.ask(passing), None, "a focused window does not ask");
    asked.focus(false);
    assert_eq!(asked.ask(passing), Some(passing), "focus ended it");
    assert_eq!(asked.ask(None), Some(None));
    assert_eq!(asked.ask(None), None);
}

#[test]
fn the_edges_of_a_window_resize_by_the_nearest_edge_or_corner() {
    use ResizeDirection as To;
    let at = |x, y| edge_at((x, y), (400.0, 300.0));
    assert_eq!(at(200.0, 150.0), None);
    assert_eq!(at(200.0, EDGE), None, "just inside the top edge");
    assert_eq!(at(200.0, 2.0), Some(To::North));
    assert_eq!(at(398.0, 150.0), Some(To::East));
    // A corner reaches along both edges.
    assert_eq!(at(2.0, 10.0), Some(To::NorthWest));
    assert_eq!(at(390.0, 298.0), Some(To::SouthEast));
    assert_eq!(at(-1.0, 150.0), None, "outside the window");
}

#[test]
fn a_centered_window_stays_on_the_screen() {
    let screen = Rect::new(0.0, 0.0, 1600.0, 1000.0);
    assert_eq!(middle(screen, (800.0, 600.0), screen), (400.0, 200.0));
    // Over a parent near the right edge, and larger than the screen.
    let parent = Rect::new(1300.0, 100.0, 300.0, 200.0);
    assert_eq!(middle(parent, (400.0, 300.0), screen), (1200.0, 50.0));
    assert_eq!(middle(screen, (2000.0, 1200.0), screen), (0.0, 0.0));
}

#[test]
fn frame_interval_falls_back_for_unknown_rates() {
    let sixty = Duration::from_micros(16_666);
    for rate in [None, Some(0), Some(1), Some(1_000)] {
        assert_eq!(frame_interval(rate), sixty);
    }
    assert_eq!(frame_interval(Some(120_000)), Duration::from_micros(8_333));
}
