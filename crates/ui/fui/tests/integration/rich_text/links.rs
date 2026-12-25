//! 富文本换行、标签、链接点击、键盘、无障碍、复制与主题色。

use super::*;

#[test]
fn runs_wrap_as_the_same_plain_text_does() {
    let cases: [(&str, &[usize]); 3] = [
        // Cuts inside words and beside the spaces.
        (
            "Lines break after spaces and nowhere inside a word",
            &[3, 11, 12, 30],
        ),
        ("中文在字与字之间换行，标点不会出现在行首。", &[6, 15, 30]),
        ("Mixed 中文 and English, cut mid word", &[2, 9, 20]),
    ];
    for (text, cuts) in cases {
        let harness = window(Page::new(text, cuts));
        let (plain, runs) = (harness.size_of("plain"), harness.size_of("runs"));
        assert_eq!(plain, runs, "{text}");
        assert!(runs.1 > 30.0, "{text} wraps: {runs:?}");
    }
}

/// Tags with spaces in them near the ends of lines.
struct Tags;

impl App for Tags {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().w(150).children(|ui| {
            ui.rich_text(|t| {
                t.text("Ask ");
                t.tag("@ada lovelace", 1);
                t.text(" or ");
                t.tag("@grace hopper", 2);
            });
        });
    }
}

#[test]
fn a_tag_stays_on_one_line() {
    let harness = window(Tags);
    let (_, py0, _, py1) = bounds(&harness.only(Role::Label).node);
    assert!(py1 - py0 > 30.0, "the paragraph wraps");
    for name in ["@ada lovelace", "@grace hopper"] {
        let (x0, y0, x1, y1) = bounds(&harness.get(Role::Link, name).node);
        assert!(y1 - y0 < 30.0, "{name} on one line: {}", y1 - y0);
        assert!(
            x0 >= 0.0 && x1 <= 150.5,
            "{name} inside the column: {x0}–{x1}"
        );
    }
}

#[test]
fn clicking_a_link_or_tag_reports_its_key() {
    let mut harness = window(Page::new("", &[]));
    harness.click(Role::Link, "the plan");
    harness.click(Role::Link, "@alice");
    assert_eq!(harness.app.clicked, [Target::Plan, Target::User(7)]);
    // Text between them is not a link.
    let (_, y0, x1, y1) = bounds(&harness.link("@alice"));
    harness.click_at(((x1 + 3.0) as f32, ((y0 + y1) / 2.0) as f32));
    assert_eq!(harness.app.clicked.len(), 2);
    // The middle button reports the key apart, and takes no focus.
    harness.middle_click_at(harness.get(Role::Link, "the plan").center());
    assert_eq!(harness.app.middle_clicked, [Target::Plan]);
    assert_eq!(harness.app.clicked.len(), 2);
    assert_ne!(
        harness.focused(),
        Some(harness.get(Role::Link, "the plan")),
        "no focus"
    );
}

#[test]
fn a_link_shows_a_hand_and_plain_text_an_i_beam() {
    let mut harness = window(Page::new("", &[]));
    assert_eq!(
        harness.hover(Role::Link, "the plan").cursor,
        CursorIcon::Pointer
    );
    let (x0, y0, _, y1) = bounds(&harness.link("@alice"));
    // On "Assigned to", in a selectable paragraph.
    let text = ((x0 - 20.0) as f32, ((y0 + y1) / 2.0) as f32);
    assert_eq!(harness.move_to(text).cursor, CursorIcon::Text);
}

#[test]
fn tab_reaches_links_and_tags_in_order_and_enter_or_space_activates() {
    let mut harness = window(Page::new("", &[]));
    harness.key(Key::Tab);
    assert_eq!(harness.focused().unwrap().name(), Some("@alice"));
    harness.key(Key::Enter);
    harness.key(Key::Tab);
    harness.key(Key::Space);
    assert_eq!(harness.app.clicked, [Target::User(7), Target::Plan]);
}

#[test]
fn a_screen_reader_sees_one_text_and_each_link() {
    let mut harness = window(Page::new("", &[]));
    let text = &harness.message();
    let links = harness.all(Role::Link);
    let links: Vec<_> = links.iter().filter_map(|link| link.name()).collect();
    assert_eq!(links, ["@alice", "the plan"]);
    // Each link has its own bounds, inside the paragraph's.
    let (px0, py0, px1, py1) = bounds(text);
    let (x0, y0, x1, y1) = bounds(&harness.link("the plan"));
    assert!(px0 <= x0 && x1 <= px1 && py0 <= y0 && y1 <= py1);
    assert!(x1 - x0 < px1 - px0);
    let click = ActionRequest {
        action: Action::Click,
        target_tree: TreeId::ROOT,
        target_node: harness.get(Role::Link, "the plan").id,
        data: None,
    };
    assert!(harness.ctx.accessibility_action(click));
    harness.frame();
    assert_eq!(harness.app.clicked, [Target::Plan]);
}

#[test]
fn selecting_across_runs_copies_plain_text() {
    let mut harness = window(Page::new("", &[]));
    let (px0, py0, ..) = bounds(&harness.message());
    // A triple click on plain text selects everything.
    let (x0, y0, _, y1) = bounds(&harness.link("@alice"));
    let on_text = ((x0 - 20.0) as f32, ((y0 + y1) / 2.0) as f32);
    for _ in 0..3 {
        harness.click_at(on_text);
    }
    assert_eq!(harness.copied().as_deref(), Some(MESSAGE));
    // Dragging from the paragraph's start to past its end.
    harness.press_at((px0 as f32 + 1.0, py0 as f32 + 5.0));
    harness.move_to((390.0, 290.0));
    harness.release();
    assert_eq!(harness.copied().as_deref(), Some(MESSAGE));
    assert!(harness.app.clicked.is_empty(), "selecting clicks nothing");
}

#[test]
fn links_and_tags_take_their_colors_from_the_theme() {
    let accent = Color::hex(0xff0000);
    let mut harness = window(Page::new("", &[]));
    let theme = Theme {
        motion: 0.0,
        ..Theme::light().with_accent(accent)
    };
    harness.ctx.set_theme(theme);
    harness.frame();
    let image = harness.snapshot();
    let pixel = |x: f64, y: f64| {
        let p = image.pixels[y as usize * image.width as usize + x as usize];
        Color::hex(p & 0xff_ffff)
    };
    // Some of the link's ink is the accent.
    let (x0, y0, x1, y1) = bounds(&harness.link("the plan"));
    let mut ink =
        (x0 as usize..x1 as usize).flat_map(|x| (y0 as usize..y1 as usize).map(move |y| (x, y)));
    assert!(
        ink.any(|(x, y)| {
            let c = pixel(x as f64, y as f64);
            c.r > 0.9 && c.g < 0.3
        }),
        "the link is drawn in the accent"
    );
    // The tag's room left of its text is the muted color, as on a neutral badge.
    let (x0, y0, _, y1) = bounds(&harness.link("@alice"));
    let room = pixel(x0 + 2.0, (y0 + y1) / 2.0);
    let close = |a: f32, b: f32| (a - b).abs() < 0.02;
    let muted = theme.muted;
    assert!(
        close(room.r, muted.r) && close(room.g, muted.g) && close(room.b, muted.b),
        "{room:?}"
    );
}

#[test]
fn a_disabled_paragraph_has_no_reachable_links() {
    let mut page = Page::new("", &[]);
    page.disabled = true;
    let mut harness = window(page);
    harness.key(Key::Tab);
    harness.key(Key::Enter);
    let plan = harness.link("the plan");
    assert!(plan.is_disabled());
    // Its bounds are its own, not the paragraph's, so the click below lands on the link.
    let (x0, _, x1, _) = bounds(&plan);
    let (px0, _, px1, _) = bounds(&harness.message());
    assert!(x1 - x0 < (px1 - px0) / 3.0, "{x0}–{x1} in {px0}–{px1}");
    harness.click(Role::Link, "the plan");
    assert!(harness.app.clicked.is_empty());
}
