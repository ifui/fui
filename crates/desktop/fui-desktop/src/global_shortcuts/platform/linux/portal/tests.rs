//! 需要模拟桌面门户（scripts/portal-test.sh）的集成测试。

use std::time::{Duration, Instant};

use super::*;

/// Needs the mock portal of `scripts/portal-test.sh`, which binds every shortcut but one with
/// "f12" in its name and presses each it bound.
#[test]
#[ignore = "needs the mock desktop portal"]
fn the_portal_presses_what_it_binds_and_what_it_refuses_is_rejected() {
    let accepted = Shortcut::parse("mod-shift-space").unwrap();
    let refused = Shortcut::parse("alt-f12").unwrap();
    let inbox = Arc::new(Mailbox::default());
    let backend = Backend::new(&inbox, "com.example.FuiTest").unwrap();
    for shortcut in [accepted, refused] {
        let target = Target::of(shortcut).unwrap();
        backend.register(shortcut, target, "A test").unwrap();
    }
    let until = Instant::now() + Duration::from_secs(5);
    let mut events = Vec::new();
    while events.len() < 2 && Instant::now() < until {
        events.extend(inbox.take());
        std::thread::sleep(Duration::from_millis(50));
    }
    events.sort_by_key(|event| matches!(event, Event::Rejected(_)));
    assert_eq!(events, [Event::Pressed(accepted), Event::Rejected(refused)]);
}

/// Needs the mock portal, which never answers a bind with "f11" in a shortcut's id.
#[test]
#[ignore = "needs the mock desktop portal"]
fn a_question_the_user_leaves_open_does_not_hold_up_a_change() {
    let unanswered = Shortcut::parse("alt-f11").unwrap();
    let later = Shortcut::parse("mod-shift-space").unwrap();
    let inbox = Arc::new(Mailbox::default());
    let backend = Backend::new(&inbox, "com.example.FuiTest").unwrap();
    backend.register(unanswered, Target::of(unanswered).unwrap(), "A test").unwrap();
    std::thread::sleep(Duration::from_millis(500));
    backend.unregister(unanswered);
    backend.register(later, Target::of(later).unwrap(), "A test").unwrap();
    let until = Instant::now() + Duration::from_secs(5);
    let mut events = Vec::new();
    while events.is_empty() && Instant::now() < until {
        events.extend(inbox.take());
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(events, [Event::Pressed(later)]);
}
