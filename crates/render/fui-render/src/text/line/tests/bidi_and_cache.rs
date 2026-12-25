// 双向文本、插入符、命中测试与行缓存。

#[test]
fn only_text_that_needs_it_is_complex() {
    // Laid out per character.
    for simple in ["中文，标点。", "12:30, 45%", "😀 ✓ →", "（１２３）", ""] {
        assert!(!is_complex(simple), "{simple}");
    }
    // Letters need kerning and ligatures.
    for letters in ["Hello", "中文和English", "Привет", "γειά", "é"] {
        assert!(is_complex(letters), "{letters}");
    }
    // Marks on characters that are not shaped alone, as the voicing mark of decomposed kana.
    for marked in ["か\u{3099}", "1\u{301}", "葛\u{E0100}"] {
        assert!(is_complex(marked), "{marked:?}");
    }
    for complex in ["שלום", "مرحبا", "1\u{200F}2", "नमस्ते", "١٢٣", "ที่", "ດີ"]
    {
        assert!(is_complex(complex), "{complex}");
    }
}

/// Monospaced `->` and `!=` form no ligatures: one cell per character.
#[test]
fn monospace_text_keeps_one_cell_per_character() {
    let r = renderer();
    let size = FACE.size;
    let width = |text: &str| r.font_system().measure(Font::mono(size), text);
    let cell = width("a");
    for code in ["->", "!=", ">=", "fi", "a -> b != c"] {
        let cells = code.chars().count() as f32;
        assert!((width(code) - cell * cells).abs() < 0.01, "{code}");
    }
}

#[test]
fn a_paragraph_takes_the_direction_of_its_first_strong_letter() {
    assert_eq!(Direction::of("Hello שלום"), Direction::Ltr);
    assert_eq!(Direction::of("שלום Hello"), Direction::Rtl);
    assert_eq!(Direction::of("123 مرحبا"), Direction::Rtl);
    assert_eq!(Direction::of("123 ..."), Direction::Ltr);
}

#[test]
fn hebrew_runs_right_to_left_inside_a_latin_line() {
    let r = renderer();
    let text = "abc אבג";
    let x = |i: usize| r.font_system().caret_x(FACE, text, Direction::Ltr, i);
    // `a` is leftmost. The first Hebrew letter `א` is right of `ג`, with the caret after it on
    // its left.
    assert!(x(0) < x(1));
    let after = |c: char| text.find(c).unwrap() + c.len_utf8();
    assert!(x(after('א')) > x(after('ג')));
    assert!(x(after('ג')) > x(text.find(' ').unwrap()));
}

#[test]
fn a_row_keeps_the_order_its_paragraph_gives_it() {
    let r = renderer();
    let fonts = r.font_system();
    // A row of a right-to-left paragraph: the bracket that opens the Latin word stays before it,
    // as the whole paragraph places it. Shaped on its own, the row takes the paragraph's
    // direction, and the bracket trails the word on its other side.
    let text = "שלום abc (def)";
    let dir = Direction::Rtl;
    let row = text.find("(def)").unwrap()..text.len();
    let (open, close) = (text.find('(').unwrap(), text.find(')').unwrap());
    let in_context = |at| fonts.caret_x_row(FACE, text, row.clone(), dir, at);
    assert!(in_context(open) < in_context(close));
    let alone = |at: usize| fonts.caret_x(FACE, &text[row.clone()], dir, at - row.start);
    assert!(alone(open) > alone(close));
    // The row is as wide as it is drawn, and hit testing places its left edge at its first byte.
    let width = fonts.measure_row(FACE, text, row.clone(), dir);
    assert!((width - in_context(row.end)).abs() < 0.01);
    assert_eq!(
        fonts.index_at_row(FACE, text, row.clone(), dir, 0.0),
        row.start
    );
}

#[test]
fn reusing_a_buffer_for_another_paragraph_does_not_reuse_its_bidi_levels() {
    let mut r = renderer();
    let dir = Direction::Rtl;
    let mut buf = String::from("a שלום bcd");
    let expected = renderer().font_system().caret_x_row(FACE, "אבגדהוז", 0..12, dir, 2);
    // Measure two equal-length paragraphs through the same buffer without advancing the frame.
    let _ = r.font_system().measure_row(FACE, &buf, 0..12, dir);
    let ptr = buf.as_ptr();
    buf.clear();
    buf.push_str("אבגדהוז");
    assert_eq!(buf.as_ptr(), ptr);
    let caret = r.font_system().caret_x_row(FACE, &buf, 0..12, dir, 2);
    assert!((caret - expected).abs() < 0.01);

    // Equal-length paragraphs with the same row bytes must still resolve their own levels.
    buf.clear();
    buf.push_str("abcdef (g)");
    assert_eq!(buf.as_ptr(), ptr);
    let open = buf.find('(').unwrap();
    let close = buf.find(')').unwrap();
    assert!(
        r.font_system().caret_x_row(FACE, &buf, open..buf.len(), dir, open)
            < r.font_system().caret_x_row(FACE, &buf, open..buf.len(), dir, close)
    );
    buf.clear();
    buf.push_str("אבג (g)");
    assert_eq!(buf.as_ptr(), ptr);
    assert!(
        r.font_system().caret_x_row(FACE, &buf, open..buf.len(), dir, open)
            > r.font_system().caret_x_row(FACE, &buf, open..buf.len(), dir, close)
    );

    // Same inside a single frame, where `Bidi::new_frame` has not run between calls.
    buf.clear();
    buf.push_str("a שלום bcd");
    r.draw(|frame| {
        let clip = frame.bounds();
        frame.text_row(FACE, (0.0, 20.0), (&buf, 0..12), dir, Color::hex(0), clip);
        buf.clear();
        buf.push_str("אבגדהוז");
        assert_eq!(buf.as_ptr(), ptr);
        frame.text_row(FACE, (0.0, 20.0), (&buf, 0..12), dir, Color::hex(0), clip);
    });
}

#[test]
fn the_caret_starts_at_the_right_of_a_right_to_left_paragraph() {
    let r = renderer();
    let text = "אבג";
    let width = r.font_system().measure(Font::ui(16.0), text);
    assert!((r.font_system().caret_x(FACE, text, Direction::Rtl, 0) - width).abs() < 0.01);
    assert!(r.font_system().caret_x(FACE, text, Direction::Rtl, text.len()).abs() < 0.01);
}

#[test]
fn hit_testing_finds_the_caret_it_drew() {
    let r = renderer();
    for (text, dir) in [
        ("אבג def", Direction::Rtl),
        ("abc אבג def", Direction::Ltr),
        ("مرحبا 123", Direction::Rtl),
    ] {
        for (i, _) in text.char_indices() {
            let x = r.font_system().caret_x(FACE, text, dir, i);
            let back = r.font_system().index_at(FACE, text, dir, x);
            // At a direction boundary one x maps to two positions.
            let again = r.font_system().caret_x(FACE, text, dir, back);
            assert!(
                (again - x).abs() < 0.01,
                "{text} at {i}: {x} -> {back} -> {again}"
            );
        }
    }
}

#[test]
fn a_selection_across_both_directions_is_two_pieces() {
    let r = renderer();
    let text = "abc אבג";
    // Select `c`, the space and `א`, which is at the far right of the Hebrew.
    let end = text.find('ב').unwrap();
    let mut pieces = Vec::new();
    r.font_system().selection_spans(FACE, text, Direction::Ltr, 2..end, |a, b| {
        pieces.push((a, b))
    });
    assert_eq!(pieces.len(), 2, "{pieces:?}");
    assert!(pieces[0].1 < pieces[1].0);
}

#[test]
fn arabic_letters_join() {
    let r = renderer();
    let one = r.font_system().measure(Font::ui(16.0), "ب");
    let four = r.font_system().measure(Font::ui(16.0), "بببب");
    assert!((four - 4.0 * one).abs() > 0.5, "{one} x 4 vs {four}");
}

#[test]
fn the_line_cache_is_bounded() {
    let r = renderer();
    for i in 0..LINE_HARD_LIMIT * 3 {
        r.font_system().measure(Font::ui(16.0), &format!("שלום {i}"));
    }
    let glyphs = r.fonts.0.borrow();
    assert!(glyphs.lines.count <= LINE_HARD_LIMIT);
}

/// One text at many sizes stays within the line cache limit.
#[test]
fn one_text_at_many_sizes_is_bounded_too() {
    let r = renderer();
    for i in 0..LINE_HARD_LIMIT * 3 {
        r.font_system().measure(Font::ui(8.0 + i as f32 * 0.25), "שלום עולם");
    }
    let glyphs = r.fonts.0.borrow();
    let variants: usize =
        glyphs.lines.generations.iter().flat_map(|g| g.values()).map(Vec::len).sum();
    assert!(variants <= 2 * LINE_HARD_LIMIT, "{variants}");
}

/// A frame that shows more lines than a generation holds shapes them once, not every frame.
#[test]
fn lines_of_a_large_frame_stay_cached_across_frames() {
    let r = renderer();
    let texts: Vec<String> = (0..LINE_ENTRIES * 2).map(|i| format!("Item {i}")).collect();
    let shape = || -> Vec<Rc<ShapedLine>> {
        let mut glyphs = r.fonts.0.borrow_mut();
        glyphs.new_frame();
        let style = FontStyle::default();
        (texts.iter())
            .map(|t| glyphs.line(FontKind::Ui, style, 16.0, t, None))
            .collect()
    };
    let first = shape();
    for _ in 0..3 {
        let again = shape();
        assert!(first.iter().zip(&again).all(|(a, b)| Rc::ptr_eq(a, b)));
    }
}
