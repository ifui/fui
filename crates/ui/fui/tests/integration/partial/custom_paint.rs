//! 自定义绘制只重画受损区域。

use super::*;

/// A custom area with a revision, and a square elsewhere that may reach into it.
struct Chart {
    square: (f32, f32),
    revision: u32,
    painted: usize,
}

impl App for Chart {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let (x, y) = self.square;
        let square = Style::default().absolute().left(x).top(y).size(8, 8);
        ui.container(Style::stack().fill()).children(|ui| {
            ui.custom_area(0, 60, 40).revision(self.revision.into());
            ui.container(square.bg(Color::hex(0x28538b))).children(|_| {});
        });
    }

    fn paint(&mut self, _tag: u32, frame: &mut Frame<'_>, rect: Rect) {
        self.painted += 1;
        frame.rect(rect, Color::hex(0x438af2 + self.revision));
    }
}

#[test]
fn custom_paint_runs_only_for_what_is_redrawn() {
    let (apart, into) = ((150.0, 70.0), (56.0, 36.0));
    let chart = || Chart {
        square: (120.0, 20.0),
        revision: 0,
        painted: 0,
    };
    let mut t = Twins::new(chart, (200.0, 100.0), 1.25, 1);
    t.step(|_| {});
    // A change elsewhere, one reaching into the area and leaving it, and the area's own.
    for (square, revision, painted) in [(apart, 0, 0), (into, 0, 1), (apart, 0, 1), (apart, 1, 1)] {
        t.each(|_, app| (app.square, app.revision, app.painted) = (square, revision, 0));
        t.step(|_| {});
        assert_eq!(t.partial.2.painted, painted, "{square:?} {revision}");
    }
}
