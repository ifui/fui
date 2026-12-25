//! 图标绘制缓冲区：在固定容量的 `Shape` 数组上累积线段、圆和圆弧。

use crate::MAX_SHAPES;
use crate::shape::Shape;

/// The shapes of one icon while they are drawn into the table.
pub(crate) struct Drawing {
    pub(crate) items: [Shape; MAX_SHAPES],
    pub(crate) len: usize,
}

impl Drawing {
    pub(crate) const EMPTY: Drawing = Drawing {
        items: [Shape::Line {
            from: (0.0, 0.0),
            to: (0.0, 0.0),
        }; MAX_SHAPES],
        len: 0,
    };

    pub(super) const fn push(&mut self, shape: Shape) {
        assert!(self.len < MAX_SHAPES, "too many shapes in an icon");
        self.items[self.len] = shape;
        self.len += 1;
    }

    pub(super) const fn line(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.push(Shape::Line { from, to });
    }

    pub(super) const fn path(&mut self, points: &[(f32, f32)]) {
        let mut at = 1;
        while at < points.len() {
            self.line(points[at - 1], points[at]);
            at += 1;
        }
    }

    /// A closed outline through `points`.
    pub(super) const fn polygon(&mut self, points: &[(f32, f32)]) {
        self.path(points);
        if let (Some(&first), Some(&last)) = (points.first(), points.last()) {
            self.line(last, first);
        }
    }

    pub(super) const fn circle(&mut self, center: (f32, f32), radius: f32) {
        self.push(Shape::Circle { center, radius });
    }

    pub(super) const fn dot(&mut self, center: (f32, f32)) {
        self.circle(center, 0.25);
    }

    /// Angles in degrees, clockwise, with 0 pointing right.
    pub(super) const fn arc(&mut self, center: (f32, f32), radius: f32, start: f32, end: f32) {
        self.push(Shape::Arc {
            center,
            radius,
            start,
            end,
        });
    }

    pub(super) const fn rounded(&mut self, (x, y): (f32, f32), (w, h): (f32, f32), r: f32) {
        let (right, bottom) = (x + w, y + h);
        self.line((x + r, y), (right - r, y));
        self.line((right, y + r), (right, bottom - r));
        self.line((right - r, bottom), (x + r, bottom));
        self.line((x, bottom - r), (x, y + r));
        self.arc((x + r, y + r), r, 180.0, 270.0);
        self.arc((right - r, y + r), r, 270.0, 360.0);
        self.arc((right - r, bottom - r), r, 0.0, 90.0);
        self.arc((x + r, bottom - r), r, 90.0, 180.0);
    }

    /// A page with its top right corner folded over in a curve, under the file icons.
    pub(super) const fn page(&mut self) {
        self.arc((9.375, 7.5), 4.5, 180.0, 270.0);
        self.path(&[(9.375, 3.0), (14.85, 3.0), (19.125, 7.275), (19.125, 16.5)]);
        self.arc((14.625, 16.5), 4.5, 0.0, 90.0);
        self.line((14.625, 21.0), (9.375, 21.0));
        self.arc((9.375, 16.5), 4.5, 90.0, 180.0);
        self.line((4.875, 16.5), (4.875, 7.5));
        // The fold is smaller than its rounding, so the curve bulges past the corner.
        self.arc((19.35, 2.775), 4.5, 90.0, 180.0);
    }

    /// An open tray with rounded bottom corners, under the download and upload icons.
    pub(super) const fn tray(&mut self) {
        self.line((4.0, 15.0), (4.0, 18.0));
        self.arc((6.0, 18.0), 2.0, 90.0, 180.0);
        self.line((6.0, 20.0), (18.0, 20.0));
        self.arc((18.0, 18.0), 2.0, 0.0, 90.0);
        self.line((20.0, 18.0), (20.0, 15.0));
    }
}
