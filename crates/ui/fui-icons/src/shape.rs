//! 图标的笔画图元。

/// One stroke of an icon, in grid units: x to the right, y downwards.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// A straight line.
    Line {
        /// The start point.
        from: (f32, f32),
        /// The end point.
        to: (f32, f32),
    },
    /// A full circle.
    Circle {
        /// The center.
        center: (f32, f32),
        /// The radius.
        radius: f32,
    },
    /// A circular arc from `start` to `end`, in degrees clockwise from the positive x axis.
    /// `end` is greater than `start`.
    Arc {
        /// The center.
        center: (f32, f32),
        /// The radius.
        radius: f32,
        /// The start angle, in degrees.
        start: f32,
        /// The end angle, in degrees.
        end: f32,
    },
}
