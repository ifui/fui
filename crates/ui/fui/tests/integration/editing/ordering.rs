//! 按键、文本与标点按到达顺序进入输入框。

use super::*;

#[test]
fn select_all_then_typing_replaces_everything() {
    let mut harness = form("旧的内容", false);
    harness.focus();
    harness.keys(&[Key::SelectAll]);
    harness.type_text("新");
    assert_eq!(harness.app.value, "新");
    assert!(harness.app.changed > 0);
}

#[test]
fn keys_and_text_apply_in_the_order_they_arrived() {
    // Each step is a key or text, delivered in one frame or one per frame.
    enum Step {
        Key(Key),
        Text(&'static str),
    }
    use Step::{Key as K, Text as T};
    for (steps, expected) in [
        (&[K(Key::Backspace), T("x")][..], "Ax"),
        (&[T("x"), K(Key::Backspace)], "AB"),
        (
            &[T("x"), K(Key::Left), T("y"), K(Key::End), T("z")],
            "AByxz",
        ),
        (
            &[
                K(Key::Backspace),
                K(Key::Backspace),
                T("xy"),
                K(Key::Backspace),
            ],
            "x",
        ),
        // Space arrives both as a key and as text.
        (&[K(Key::Backspace), K(Key::Space), T(" "), T("x")], "A x"),
    ] {
        for split in [false, true] {
            let mut harness = form("AB", false);
            harness.focus();
            harness.keys(&[Key::End]);
            for step in steps {
                match step {
                    K(key) => harness.ctx.input.push_key(*key),
                    T(text) => harness.ctx.input.text.push_str(text),
                }
                if split {
                    harness.frame();
                }
            }
            harness.frame();
            assert_eq!(harness.app.value, expected, "split: {split}");
        }
    }
}

#[test]
fn input_beyond_the_passes_of_a_frame_waits_for_the_next() {
    let mut harness = form("AB", false);
    harness.focus();
    harness.keys(&[Key::End]);
    for c in ['a', 'b', 'c', 'd', 'e'] {
        harness.ctx.input.text.push(c);
        harness.ctx.input.push_key(Key::Backspace);
    }
    let out = harness.type_text("f");
    assert!(out.repaint, "the rest is drawn right away");
    assert_ne!(harness.app.value, "ABf");
    harness.frame();
    harness.frame();
    assert_eq!(harness.app.value, "ABf");
}

#[test]
fn keys_pushed_directly_come_after_the_frames_text() {
    let mut harness = form("AB", false);
    harness.focus();
    harness.keys(&[Key::End]);
    harness.ctx.input.keys.push(Key::Backspace);
    harness.type_text("x");
    assert_eq!(harness.app.value, "AB");
}
