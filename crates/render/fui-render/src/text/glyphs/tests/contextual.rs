// 上下文相关标点整形。

#[test]
fn contextual_quote_examples() {
    for (text, width) in [
        ("the word “你好” means", 10.0),
        ("使用“Rust”编写", 20.0),
        ("使用 “Rust” 编写", 20.0),
        ("他说“OK”就走了", 20.0),
        ("“Hello,” 他说", 20.0),
        ("“中文” is Chinese", 10.0),
        ("“你A”", 20.0),
        ("“A你”", 20.0),
        ("“Apple 的 iPhone”", 20.0),
        ("“Hello”", 10.0),
    ] {
        check_contextual_marks(text, &[width; 2]);
    }
}

#[test]
fn contextual_dash_and_other_mark_examples() {
    for (text, expected) in [
        ("处——不", &[20.0, 20.0][..]),
        ("处—不", &[20.0]),
        ("好…", &[20.0]),
        ("中文 — 中文", &[20.0]),
        ("中文—English", &[10.0]),
        ("English—中文", &[10.0]),
        ("wait…中文", &[10.0]),
        ("English——中文", &[20.0, 20.0]),
        ("English……中文", &[20.0, 20.0]),
        ("中文—–English", &[10.0, 10.0]),
        ("马丁·路德", &[20.0]),
        ("a·b", &[10.0]),
    ] {
        check_contextual_marks(text, expected);
    }
    for mark in "–—―‥…·‧※†‡•‰′″‵‾‐‖¡¿§¶․".chars() {
        check_contextual_marks(&format!("好 {mark} 不"), &[20.0]);
        let mixed = if matches!(mark, '·' | '‧') {
            20.0
        } else {
            10.0
        };
        check_contextual_marks(&format!("好 {mark} a"), &[mixed]);
    }
}

#[test]
fn contextual_nested_and_unpaired_quotes() {
    for (text, expected) in [
        ("好 “a “你” b” 不", &[20.0, 10.0, 10.0, 20.0][..]),
        ("a ‘好 ‘x’ 不’ b", &[10.0, 20.0, 20.0, 10.0]),
        ("“‘你好’”", &[20.0; 4]),
        ("“你好", &[20.0]),
        ("好“", &[20.0]),
        ("”好", &[20.0]),
        ("好”", &[20.0]),
        ("好“a", &[20.0]),
        ("好”a", &[10.0]),
        ("a“好", &[10.0]),
        ("a”好", &[20.0]),
    ] {
        check_contextual_marks(text, expected);
    }
}

#[test]
fn contextual_apostrophes() {
    for (text, expected) in [
        ("don’t", &[10.0][..]),
        ("中文’s", &[10.0]),
        ("你’好", &[20.0]),
        ("‘don’t’", &[10.0; 3]),
        ("好 ‘don’t’ 不", &[20.0, 10.0, 20.0]),
    ] {
        check_contextual_marks(text, expected);
    }
}

#[test]
fn contextual_search_stops_at_line_breaks_and_the_scan_limit() {
    for stop in ['\n', '\r', '\u{2028}', '\u{2029}'] {
        check_contextual_marks(&format!("好 “a{stop}a” b"), &[20.0, 10.0]);
        check_contextual_marks(&format!("好{stop} ——a"), &[10.0; 2]);
    }
    let edge = " ".repeat(255);
    check_contextual_marks(&format!("好 “{edge}” a"), &[20.0; 2]);
    check_contextual_marks(&format!("好{edge}——a"), &[20.0, 10.0]);
    check_contextual_marks(&format!("a——{edge}好"), &[10.0, 20.0]);
    let gap = " ".repeat(257);
    check_contextual_marks(&format!("好 “{gap}” a"), &[20.0, 10.0]);
    check_contextual_marks(&format!("好{gap}——"), &[10.0; 2]);
}

#[test]
fn contextual_punctuation_can_use_the_following_font() {
    check_run("——不仅", &[20.0; 4]);
    check_run("——不仅a", &[20.0, 20.0, 20.0, 20.0, 10.0]);
    for text in ["Ａ——", "・——", "ー——"] {
        check_run(text, &[20.0; 3]);
    }
    check_run("￩——a", &[20.0, 10.0, 10.0, 10.0]);
    check_run("好1—— 好", &[20.0, 10.0, 20.0, 20.0, 10.0, 20.0]);
}

#[test]
fn contextual_runs_keep_the_stack_order_for_other_neutral_characters() {
    check_run("好1 ±≤★×", &[20.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0]);
    check_run(
        "a好1 ±≤★×",
        &[10.0, 20.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0],
    );
    check_run("a好 不", &[10.0, 20.0, 10.0, 20.0]);
    check_run("aＡ1", &[10.0, 20.0, 10.0]);
}

#[test]
fn contextual_quotes_squeeze_using_the_drawn_glyph() {
    check_run("好。”a", &[20.0, 20.0, 10.0, 10.0]);
    check_run("好。”", &[20.0, 10.0, 20.0]);
}

#[test]
fn contextual_carets_use_the_full_run() {
    use crate::{Color, Direction, Font, Renderer};

    let renderer =
        Renderer::offscreen_with(250.0, 40.0, 1.0, Color::hex(0), &contextual_fonts()).unwrap();
    let fonts = renderer.font_system();
    let font = Font::ui(20.0);
    for (text, expected) in [("——好", [0.0, 20.0, 40.0]), ("好。”", [0.0, 20.0, 30.0])] {
        for ((at, _), x) in text.char_indices().zip(expected) {
            let actual = fonts.caret_x(font, text, Direction::Ltr, at);
            assert!(
                (actual - x).abs() < 0.01,
                "{text:?} at {at}: {actual} vs {x}"
            );
            assert_eq!(
                fonts.index_at(font, text, Direction::Ltr, x),
                at,
                "{text:?}"
            );
        }
    }
}

#[test]
fn contextual_ranges_keep_the_whole_run_decisions() {
    use crate::{Color, Font, Renderer};

    let font = Font::ui(20.0);
    let ink = Color::hex(0xffffff);
    for scale in [1.0, 2.0] {
        let mut renderer =
            Renderer::offscreen_with(250.0, 40.0, scale, Color::hex(0), &contextual_fonts())
                .unwrap();
        renderer.draw(|frame| {
            for (text, split, mark_width) in [
                ("好——a", "好—", 20.0),
                ("a好\n——a", "a好\n", 10.0),
                ("a “你好” b", "a “", 10.0),
                ("“你好”", "“你", 20.0),
                ("你—\u{2003}好", "你", 20.0),
                // `。` loses its right blank against the `”` after the range.
                ("好。”", "好。", 20.0),
                ("a好。”", "a好。", 20.0),
            ] {
                let all = frame.bounds();
                let chars: Vec<_> = text.chars().collect();
                let widths = frame.advances(font, &chars);
                for (&c, &width) in chars.iter().zip(&widths) {
                    if contextual(c) {
                        assert_eq!(width, mark_width, "{text:?}");
                    }
                }
                let width = frame.measure(font, text);
                let mut pen = 0.0;
                for range in [0..split.len(), split.len()..text.len()] {
                    let font = if range.start == 0 {
                        font
                    } else {
                        font.italic()
                    };
                    let start = text[..range.start].chars().count();
                    let end = text[..range.end].chars().count();
                    let advances = frame.advances_in(font, text, range.clone());
                    assert_eq!(advances, widths[start..end], "{text:?} {range:?}");
                    let measured = frame.measure_in(font, text, range.clone());
                    assert!((measured - advances.iter().sum::<f32>()).abs() < 0.01);
                    let next = frame.text_in(font, (pen, 30.0), text, range, ink, all);
                    assert!((next - pen - measured).abs() < 0.01, "{text:?}");
                    pen = next;
                }
                assert!((pen - width).abs() < 0.01, "{text:?}");
            }
        });
    }
}

#[test]
fn contextual_slices_do_not_share_a_line_with_different_fonts() {
    use crate::{Color, Font, Renderer};

    let font = Font::ui(20.0);
    let ink = Color::hex(0xffffff);
    let text = "好——a";
    let range = "好—".len()..text.len();
    for contextual_first in [false, true] {
        let mut renderer =
            Renderer::offscreen_with(250.0, 40.0, 1.0, Color::hex(0), &contextual_fonts()).unwrap();
        renderer.draw(|frame| {
            let all = frame.bounds();
            for use_context in [contextual_first, !contextual_first, contextual_first] {
                let (width, advances, pen, dash) = if use_context {
                    (
                        frame.measure_in(font, text, range.clone()),
                        frame.advances_in(font, text, range.clone()),
                        frame.text_in(font, (0.0, 30.0), text, range.clone(), ink, all),
                        20.0,
                    )
                } else {
                    let slice = &text[range.clone()];
                    (
                        frame.measure(font, slice),
                        frame.advances(font, &['—', 'a']),
                        frame.text(font, (0.0, 30.0), slice, ink, all),
                        10.0,
                    )
                };
                assert_eq!(advances, [dash, 10.0]);
                assert_eq!(width, dash + 10.0);
                assert_eq!(pen, width);
            }
        });
    }
}

#[test]
fn contextual_slices_reuse_their_line_where_the_context_agrees() {
    use std::rc::Rc;

    let mut cache = GlyphCache::new(Fonts::load(&contextual_fonts()).unwrap());
    let face = (FontKind::Ui, FontStyle::default(), 20.0);
    let (slice, text, other) = ("“OK”", "他说“OK”就走了", "他说“OK” then");
    let start = "他说".len();
    let first = cache.line_in(face, slice, (text, start), None);
    let again = cache.line_in(face, slice, (text, start), None);
    assert!(Rc::ptr_eq(&first, &again));
    // Still CJK quotes: `说` is outside the pair.
    let agreeing = cache.line_in(face, slice, (other, start), None);
    assert!(Rc::ptr_eq(&first, &agreeing));
    let alone = cache.line_in(face, slice, (slice, 0), None);
    assert!(!Rc::ptr_eq(&first, &alone));
    assert_eq!(first.width, 60.0);
    assert_eq!(alone.width, 40.0);
}

#[test]
fn monospaced_text_keeps_its_own_punctuation() {
    use crate::{Color, Font, Renderer};

    let fonts = FontSet {
        mono: contextual_fonts().ui,
        ..contextual_fonts()
    };
    let font = Font::mono(20.0);
    let mut renderer = Renderer::offscreen_with(250.0, 40.0, 1.0, Color::hex(0), &fonts).unwrap();
    renderer.draw(|frame| {
        for text in ["好—好“你”", "a\n好—好“你”"] {
            let chars: Vec<_> = text.chars().collect();
            let marks: Vec<_> = chars
                .iter()
                .zip(frame.advances(font, &chars))
                .filter_map(|(&c, width)| contextual(c).then_some(width))
                .collect();
            assert_eq!(marks, [10.0; 3], "{text:?}");
        }
    });
}

#[test]
fn contextual_ranges_require_valid_utf8_boundaries() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use crate::{Color, Font, Renderer};

    let font = Font::ui(20.0);
    let ink = Color::hex(0xffffff);
    let mut renderer =
        Renderer::offscreen_with(250.0, 40.0, 1.0, Color::hex(0), &contextual_fonts()).unwrap();
    renderer.draw(|frame| {
        let all = frame.bounds();
        let text = "a好";
        for range in [0..text.len() + 1, 0..2, Range { start: 1, end: 0 }] {
            assert!(
                catch_unwind(AssertUnwindSafe(|| {
                    frame.text_in(font, (0.0, 30.0), text, range.clone(), ink, all)
                }))
                .is_err()
            );
            assert!(
                catch_unwind(AssertUnwindSafe(|| {
                    frame.measure_in(font, text, range.clone())
                }))
                .is_err()
            );
            assert!(
                catch_unwind(AssertUnwindSafe(|| {
                    frame.advances_in(font, text, range)
                }))
                .is_err()
            );
        }
    });
}

#[test]
fn contextual_quotes_require_both_glyphs_in_the_chosen_font() {
    use std::sync::OnceLock;

    use crate::text::test_font::font_with_glyphs;
    use crate::{Color, Font, FontSpec, Renderer};

    static FOLLOWING: OnceLock<Vec<u8>> = OnceLock::new();
    let following = FOLLOWING.get_or_init(|| {
        let glyphs: Vec<_> = "文“”".chars().map(|c| (c, 750, [0, 0, 750, 700])).collect();
        font_with_glyphs("TestContextFollowing", &glyphs)
    });
    static PRECEDING: OnceLock<Vec<u8>> = OnceLock::new();
    let preceding = PRECEDING.get_or_init(|| {
        let glyphs: Vec<_> = "汉“".chars().map(|c| (c, 1000, [0, 0, 1000, 700])).collect();
        font_with_glyphs("TestContextPreceding", &glyphs)
    });
    let mut fonts = contextual_fonts();
    fonts.ui.truncate(1);
    fonts.ui.extend([FontSpec::Bytes(preceding), FontSpec::Bytes(following)]);
    let mut renderer = Renderer::offscreen_with(250.0, 40.0, 1.0, Color::hex(0), &fonts).unwrap();
    renderer.draw(|frame| {
        for text in ["汉“a”文", "汉“1”文", "文“a”汉", "文“1”汉"] {
            let indices = [1, 3];
            for font in [Font::ui(20.0), Font::ui(20.0).bold()] {
                let chars: Vec<_> = text.chars().collect();
                let advances = frame.advances(font, &chars);
                let drawn = frame.text(
                    font,
                    (0.0, 30.0),
                    text,
                    Color::hex(0xffffff),
                    frame.bounds(),
                );
                let width = frame.measure(font, text);
                assert!((width - drawn).abs() < 0.01, "{text:?}");
                assert!(
                    (width - advances.iter().sum::<f32>()).abs() < 0.01,
                    "{text:?}"
                );
                for index in indices {
                    let size = font.parts().2;
                    let widen = size * widening(font.parts().1.step.max(0) as u8);
                    assert!((advances[index] - 15.0 - widen).abs() < 0.01, "{text:?}");
                }
            }
        }
    });
}
