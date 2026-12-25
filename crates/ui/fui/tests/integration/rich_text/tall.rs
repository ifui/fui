//! Tab 逐一把高段落的链接滚入视野。

use super::*;

/// A paragraph taller than its scroll area, with a link on every line.
struct Tall;

const WORDS: [&str; 8] = [
    "one", "two", "three", "four", "five", "six", "seven", "eight",
];

impl App for Tall {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.scroll().w(200).h(60).children(|ui| {
            ui.rich_text(|t| {
                for (i, word) in WORDS.into_iter().enumerate() {
                    t.text("Line ");
                    t.link(word, i);
                    t.text("\n");
                }
            });
        });
    }
}

#[test]
fn tab_scrolls_each_link_of_a_tall_paragraph_into_view() {
    let mut harness = window(Tall);
    for (i, word) in WORDS.into_iter().chain([WORDS[0]]).enumerate() {
        if i == WORDS.len() {
            // Wrap from the last link to the first, even though the first has scrolled away.
            let (_, y0, _, y1) = bounds(&harness.get(Role::Link, word).node);
            assert!(y0 < 0.0 && y1 <= 0.0);
        }
        harness.key(Key::Tab);
        let link = harness.focused().expect("a link has focus").node;
        assert_eq!(link.label(), Some(word));
        let (_, y0, _, y1) = bounds(&link);
        assert!(y0 >= 0.0 && y1 <= 60.5, "{word} at {y0}–{y1}, in view");
    }
}
