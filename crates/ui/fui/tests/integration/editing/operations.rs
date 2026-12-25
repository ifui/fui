//! 撤销、应用直接读写、按键拦截与高亮滚动。

use super::*;

/// End and Home stay on the visual row of a soft wrap, and Up and Down follow the rows.
#[test]
fn end_and_home_stay_on_the_wrapped_row() {
    let mut harness = Harness::new(Area {
        text: "0123456789".repeat(5),
        ..Area::default()
    });
    harness.frame();
    for _ in 0..3 {
        harness.key(Key::Up);
    }
    harness.key(Key::Home);
    let start = harness.app.selection.unwrap();
    assert_eq!(start.caret, 0);
    harness.key(Key::End);
    let end = harness.app.selection.unwrap();
    harness.key(Key::Home);
    let home = harness.app.selection.unwrap();
    assert!(end.caret > 0 && end.caret < harness.app.text.len());
    assert_eq!(
        (end.caret_rect.y, home.caret, home.caret_rect.y),
        (start.caret_rect.y, 0, start.caret_rect.y)
    );
    harness.key(Key::Down);
    let down = harness.app.selection.unwrap();
    assert!(down.caret_rect.y > start.caret_rect.y);
}

#[test]
fn the_caret_reaches_past_trailing_spaces_in_multiline_inputs() {
    let mut harness = form("hello ", true);
    harness.focus();
    harness.keys(&[Key::Home, Key::End]);
    harness.type_text("world");
    assert_eq!(harness.app.value, "hello world");

    let mut harness = form("hello ", true);
    let r = harness.app.input;
    harness.single_click((r.right() - 6.0, r.y + 12.0));
    harness.type_text("world");
    assert_eq!(harness.app.value, "hello world");

    // Spaces hanging past the edge where the line wraps keep the caret inside.
    let mut harness = form(&format!("{}{}", "a".repeat(28), " ".repeat(30)), true);
    harness.focus();
    harness.keys(&[Key::End]);
    let caret = harness.frame().ime_area.unwrap();
    assert!(caret.right() <= harness.app.input.right(), "{caret:?}");
}

/// Typing undoes as one step and a paste as another.
#[test]
fn undo_takes_back_typing_and_pastes() {
    let mut harness = form("", false);
    harness.focus();
    harness.type_text("he");
    harness.type_text("llo");
    harness.ctx.input.shortcuts.push(Shortcut::command('v'));
    harness.type_text(" world");
    harness.keys(&[Key::Undo]);
    assert_eq!(harness.app.value, "hello");
    harness.keys(&[Key::Undo]);
    assert_eq!(harness.app.value, "");
}

#[test]
fn the_app_reads_replaces_and_selects_text_in_steps_of_its_own() {
    let mut harness = form("", false);
    harness.focus();
    harness.type_text("Some words");
    let selection = harness.app.selection.unwrap();
    assert_eq!((selection.caret, selection.range()), (10, 10..10));
    let (caret, input) = (selection.caret_rect, harness.app.input);
    assert!(caret.x > input.x && caret.right() < input.right() && caret.y > input.y);

    // A toolbar wraps the first word and keeps it selected; typing replaces it.
    (harness.app.replace, harness.app.select) = (Some((0..4, "**Some**".into())), Some(2..6));
    harness.frame();
    assert_eq!(harness.app.value, "**Some** words");
    assert_eq!(harness.app.selection.unwrap().range(), 2..6);
    harness.type_text("Many");
    assert_eq!(harness.app.value, "**Many** words");
    for before in ["**Some** words", "Some words", ""] {
        harness.keys(&[Key::Undo]);
        assert_eq!(harness.app.value, before);
    }
}

#[test]
fn a_key_taken_before_the_input_does_not_reach_it() {
    let mut harness = form("", true);
    harness.focus();
    harness.app.take = vec![Key::Enter];
    harness.keys(&[Key::Enter]);
    assert_eq!(harness.app.value, "");
    harness.app.take.clear();
    harness.keys(&[Key::Enter]);
    assert_eq!(harness.app.value, "\n");
}

#[test]
fn a_multiline_input_scrolls_by_wheel_and_back_to_the_caret_when_it_moves() {
    let lines = (1..=20).map(|n| format!("Line {n}")).collect::<Vec<_>>().join("\n");
    let mut harness = form(&lines, true);
    let scroll = harness.app.scroll.unwrap();
    assert!(
        scroll.offset == 0.0 && scroll.max_offset() > 100.0,
        "{scroll:?}"
    );

    // The wheel scrolls the text, not the caret.
    let input = harness.app.input;
    harness.scroll_at((input.x + 20.0, input.y + 20.0), 0.0, 40.0);
    harness.frame();
    assert_eq!(harness.app.scroll.unwrap().offset, 40.0);
    assert_eq!(harness.app.selection.unwrap().caret, lines.len());

    // Moving the caret brings it into view: to the first line, then the last.
    for (at, scrolled) in [(0, false), (lines.len(), true)] {
        harness.app.select = Some(at..at);
        harness.frame();
        harness.frame();
        assert_eq!(harness.app.scroll.unwrap().offset > 0.0, scrolled);
        let caret = harness.app.selection.unwrap().caret_rect;
        assert!(
            caret.y >= input.y && caret.bottom() <= input.bottom(),
            "{caret:?}"
        );
    }

    // A wheel does not move the text of a single line sideways.
    let mut harness = form(&"A long line ".repeat(10), false);
    let input = harness.app.input;
    harness.scroll_at((input.x + 20.0, input.y + 10.0), 0.0, 40.0);
    assert_eq!(harness.app.scroll.unwrap().offset, 0.0);
}

#[test]
fn highlights_paint_behind_their_bytes_but_not_behind_a_passwords_dots() {
    struct Found {
        value: String,
        password: bool,
    }
    impl App for Found {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let matches = self.value.match_indices("tent").map(|(at, s)| at..at + s.len());
            let matches: Vec<_> = matches.collect();
            let mut input = ui.text_input(&mut self.value).w(300);
            if self.password {
                input = input.password();
            }
            for range in matches {
                input = input.highlight(range, fui::Color::hex(0x00ff00));
            }
        }
    }

    let found = Found {
        value: "tent and tent".into(),
        password: false,
    };
    let mut harness = sized(found, 320.0, 60.0);
    // Runs of columns with the highlight in them.
    let runs = |harness: &mut Harness<Found>| {
        harness.frame();
        let image = harness.snapshot();
        let green = |x: u32| {
            (0..image.height)
                .any(|y| image.pixels[(y * image.width + x) as usize] & 0xffffff == 0x00ff00)
        };
        (0..image.width).filter(|&x| green(x) && (x == 0 || !green(x - 1))).count()
    };
    assert_eq!(runs(&mut harness), 2, "one behind each match");
    harness.app.password = true;
    assert_eq!(runs(&mut harness), 0);
}
