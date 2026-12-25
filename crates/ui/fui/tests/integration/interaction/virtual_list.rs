//! 虚拟列表、滚动定位与滚动到可见。

use super::*;

#[test]
fn virtual_list_builds_only_visible_rows_and_clamps_scroll() {
    let mut harness = large(Rows {
        count: 100_000,
        built: Vec::new(),
        offset: 0.0,
    });
    harness.frame();
    harness.frame();
    // 20 rows fit; one more is partly visible.
    assert_eq!(harness.app.built.first(), Some(&0));
    assert!(
        harness.app.built.len() <= 22,
        "built {} rows",
        harness.app.built.len()
    );

    harness.scroll_at((100.0, 100.0), 0.0, 20.0 * 50_000.0);
    harness.frame();
    assert_eq!(harness.app.built.first(), Some(&50_000));

    harness.scroll_at((100.0, 100.0), 0.0, 1.0e9);
    harness.frame();
    assert_eq!(harness.app.built.last(), Some(&99_999));
    assert!(harness.app.built.len() <= 22);

    harness.scroll_at((100.0, 100.0), 0.0, -1.0e9);
    harness.frame();
    assert_eq!(harness.app.built.first(), Some(&0));
}

/// A list of buttons that scrolls to `jump` when set, every pass while `keep` is.
struct Jump {
    built: Vec<usize>,
    jump: Option<usize>,
    keep: bool,
}

impl App for Jump {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.built.clear();
        let built = &mut self.built;
        let list = ui.list(100_000).row_height(32.0).style(Style::column().fill()).show(|ui, i| {
            built.push(i);
            ui.button(format_args!("Row {i}"));
        });
        if let Some(row) = self.jump {
            ui.scroll_to_row(&list, row);
            self.jump = self.jump.filter(|_| self.keep);
        }
    }
}

#[test]
fn scroll_to_row_shows_a_far_row_and_builds_only_rows_near_it() {
    let mut harness = large(Jump {
        built: Vec::new(),
        jump: None,
        keep: false,
    });
    harness.frame();
    harness.frame();

    // Below the view: the row ends at the bottom, in the same frame.
    harness.app.jump = Some(90_000);
    harness.frame();
    assert!(
        harness.app.built.contains(&90_000),
        "built {:?}",
        harness.app.built
    );
    assert!(
        harness.app.built.len() <= 15,
        "built {} rows",
        harness.app.built.len()
    );
    let (top, bottom) = extent(&harness, "Row 90000");
    assert!(
        top >= 0.0 && (bottom - 400.0).abs() < 0.5,
        "{top}..{bottom}"
    );

    // Already in view: nothing moves. Kept in view every pass, the window idles.
    let first = harness.app.built[0];
    (harness.app.jump, harness.app.keep) = (Some(89_995), true);
    harness.frame();
    assert!(!harness.frame().repaint);
    assert_eq!(harness.app.built[0], first);
    (harness.app.jump, harness.app.keep) = (None, false);

    // Above the view: the row starts at the top.
    harness.app.jump = Some(10);
    harness.frame();
    assert_eq!(harness.app.built.first(), Some(&10));
    assert_eq!(extent(&harness, "Row 10").0, 0.0);

    // Past the end: the last row.
    harness.app.jump = Some(usize::MAX);
    harness.frame();
    assert_eq!(harness.app.built.last(), Some(&99_999));
    let (_, bottom) = extent(&harness, "Row 99999");
    assert!((bottom - 400.0).abs() < 0.5, "{bottom}");
}
