//! 可变行高列表、键控行与滚动位置保持。

use super::*;

/// A 200 high list of messages of one to four lines each, keyed by their number; or of rows of one
/// height, if `fixed`.
#[derive(Default)]
struct Chat {
    ids: Vec<u64>,
    stick: bool,
    fixed: bool,
    /// An estimate of a few pixels, far short of what the rows take.
    short: bool,
    jump: Option<usize>,
    offset: Option<f32>,
    /// A place to put at the top once, or every pass while `keep` is set.
    place: Option<(usize, f32)>,
    keep: bool,
    /// The place read.
    top: (usize, f32),
    built: usize,
}

impl App for Chat {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let (ids, built) = (&self.ids, &mut self.built);
        *built = 0;
        let mut list = ui.list(ids.len()).h(200);
        list = if self.fixed {
            list.row_height(20)
        } else {
            list.estimated_row_height(if self.short { 2 } else { 20 })
        };
        if self.stick {
            list = list.stick_to_end();
        }
        let list = list.row_key(|row| ids[row]).show(|ui, row| {
            *built += 1;
            let more = "\n…".repeat(ids[row] as usize % 4);
            ui.text(format_args!("{}{more}", ids[row]));
        });
        if let Some(row) = self.jump.take() {
            ui.scroll_to_row(&list, row);
        }
        if let Some(offset) = self.offset.take() {
            ui.set_scroll_offset(&list, offset);
        }
        if let Some((row, offset)) = self.place {
            ui.set_top_row(&list, row, offset);
            self.place = self.place.filter(|_| self.keep);
        }
        self.top = ui.top_row(&list);
    }
}

/// The built messages: number, node, top and bottom.
fn messages(harness: &Harness<Chat>) -> Vec<(u64, fui::accesskit::NodeId, f64, f64)> {
    let texts = harness.all(Role::Label).into_iter();
    let message = texts.filter_map(|text| {
        let number = text.name()?.lines().next()?.parse().ok()?;
        let bounds = text.node.bounds()?;
        Some((number, text.id, bounds.y0, bounds.y1))
    });
    message.collect()
}

fn message(harness: &Harness<Chat>, number: u64) -> Option<(fui::accesskit::NodeId, f64, f64)> {
    let found = messages(harness).into_iter().find(|m| m.0 == number);
    found.map(|(_, node, top, bottom)| (node, top, bottom))
}

#[test]
fn rows_of_their_own_heights_scroll_as_far_as_asked() {
    let mut harness = window(Chat {
        ids: (0..10_000).collect(),
        ..Chat::default()
    });
    assert!(harness.app.built <= 12, "built {} rows", harness.app.built);
    let (one, two) = (message(&harness, 1).unwrap(), message(&harness, 2).unwrap());
    assert_eq!(one.2, two.1, "rows touch");
    assert!(two.2 - two.1 > one.2 - one.1, "each as tall as its text");

    harness.app.jump = Some(5000);
    harness.frame();
    assert_eq!(message(&harness, 5000).unwrap().2, 200.0);

    // Up over rows never measured: what is in view moves by just as much.
    for step in 0..20 {
        let seen = messages(&harness).into_iter().find(|m| m.2 >= 0.0).unwrap();
        harness.scroll_at((50.0, 100.0), 0.0, -15.0);
        let top = message(&harness, seen.0).unwrap().1;
        assert!((top - seen.2 - 15.0).abs() < 0.5, "step {step}: {top}");
    }
    harness.app.offset = Some(f32::MAX);
    harness.frame();
    assert_eq!(message(&harness, 9999).unwrap().2, 200.0, "the end");

    // Sticking to its end, it starts there and follows what is added.
    let mut harness = window(Chat {
        ids: (0..100).collect(),
        stick: true,
        ..Chat::default()
    });
    harness.frame();
    harness.app.ids.push(103);
    harness.frame();
    assert_eq!(message(&harness, 103).unwrap().2, 200.0);
}

#[test]
fn a_keyed_list_keeps_its_place_as_rows_come_and_go_above() {
    for stick in [false, true] {
        let mut harness = window(Chat {
            ids: (1000..1300).collect(),
            stick,
            ..Chat::default()
        });
        harness.app.jump = Some(100);
        harness.frame();
        // The same node in the same place, so what a row holds went with it.
        let before = message(&harness, 1100);
        assert!(before.is_some());
        harness.app.ids.splice(0..0, 950..1000);
        harness.frame();
        assert_eq!(
            message(&harness, 1100),
            before,
            "added above, stick: {stick}"
        );
        harness.app.ids.drain(..80);
        harness.frame();
        assert_eq!(
            message(&harness, 1100),
            before,
            "removed above, stick: {stick}"
        );

        // At the start, only a list sticking to its end holds on to the rows it showed.
        harness.app.offset = Some(0.0);
        harness.frame();
        harness.app.ids.splice(0..0, 1025..1030);
        harness.frame();
        let top = if stick { 1030 } else { 1025 };
        assert_eq!(message(&harness, top).unwrap().1, 0.0, "stick: {stick}");
    }
}

#[test]
fn a_list_reopens_at_the_row_it_was_left_at() {
    for (fixed, stick, short) in [
        (false, false, false),
        (false, true, true),
        (true, false, false),
    ] {
        let chat = || Chat {
            ids: (0..100).collect(),
            fixed,
            stick,
            short,
            ..Chat::default()
        };
        let mut harness = window(chat());
        // Near the end, where estimates fall shortest of the content below.
        harness.app.jump = Some(90);
        assert!(!harness.frame().repaint, "fixed: {fixed}, stick: {stick}");
        harness.scroll_at((50.0, 100.0), 0.0, -7.0);
        let left = harness.app.top;
        let seen = message(&harness, left.0 as u64).unwrap().1;

        // In a list that has measured none of the rows above, and all within one frame.
        let mut harness = window(chat());
        harness.app.place = Some(left);
        assert!(!harness.frame().repaint, "fixed: {fixed}, stick: {stick}");
        assert_eq!(harness.app.top.0, left.0, "fixed: {fixed}, stick: {stick}");
        assert!(
            (harness.app.top.1 - left.1).abs() < 0.5,
            "{:?} {left:?}",
            harness.app.top
        );
        assert_eq!(message(&harness, left.0 as u64).unwrap().1, seen);

        // Past what the content allows, it stops at the end, and asked every pass it idles.
        (harness.app.place, harness.app.keep) = (Some((usize::MAX, 0.0)), true);
        assert!(!harness.frame().repaint, "fixed: {fixed}, stick: {stick}");
        assert!(!harness.frame().repaint, "fixed: {fixed}, stick: {stick}");
        assert!(message(&harness, 99).is_some_and(|m| m.2 <= 200.0));
        harness.app.ids.clear();
        harness.frame();
        assert!(!harness.frame().repaint, "empty, fixed: {fixed}");
    }
}
