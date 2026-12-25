//! 从右到左文字在输入框内的对齐。

use super::*;

struct Rtl {
    text: String,
}

impl App for Rtl {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.text_input(&mut self.text).w_fill();
    }
}

#[test]
fn a_right_to_left_line_sits_at_the_right_of_its_input() {
    let harness = sized(
        Rtl {
            text: "مرحبا".to_owned(),
        },
        200.0,
        40.0,
    );
    let image = harness.snapshot();
    let (w, h) = (image.width as usize, image.height as usize);
    let bg = image.pixels[0];
    let left = (h / 3..2 * h / 3)
        .flat_map(|y| (4..w - 4).map(move |x| y * w + x))
        .filter(|&i| image.pixels[i] != bg)
        .map(|i| i % w)
        .min();
    assert!(
        left.is_some_and(|x| x > w / 2),
        "an RTL line sits at the right of the input, not at {left:?}"
    );
}
