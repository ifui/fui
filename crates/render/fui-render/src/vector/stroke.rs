//! 描边原语到 zeno 路径的转换与可复用缓冲。

use super::path::push_arc;
use super::*;

/// Reusable `zeno` buffers owned by the renderer so vector rasterization stays allocation-free.
#[derive(Default)]
pub(crate) struct VectorScratch {
    pub(crate) zeno: zeno::Scratch,
    pub(crate) mask: Vec<u8>,
    /// One shape of several, before it joins `mask`.
    pub(super) piece: Vec<u8>,
    pub(crate) verbs: Vec<Verb>,
    pub(crate) points: Vec<Point>,
    pub(crate) dashes: Vec<f32>,
}

/// Strokes reaching no further than this from where they start, in physical pixels, are dots.
const DOT: f32 = 0.05;

fn near(a: Point, b: Point, reach: f32) -> bool {
    (a.x - b.x).abs() <= reach && (a.y - b.y).abs() <= reach
}

/// Appends a subpath of no length at `at`, closed, which strokes as its caps: a dot with round
/// ones, a square with square ones and nothing with butt ones, as SVG draws one. The rasterizer
/// drops segments shorter than a hundredth of a pixel, and the caps of a subpath made of them.
fn push_dot(verbs: &mut Vec<Verb>, points: &mut Vec<Point>, at: Point) {
    verbs.extend([Verb::MoveTo, Verb::Close]);
    points.push(at);
}

/// The point of `shape` if it is no more than `reach` across.
fn dot(shape: Stroke, reach: f32) -> Option<Point> {
    match shape {
        Stroke::Line(x0, y0, x1, y1) => {
            let from = Point::new(x0, y0);
            near(from, Point::new(x1, y1), reach).then_some(from)
        }
        Stroke::Circle(cx, cy, r) => (0.0..=reach).contains(&r).then_some(Point::new(cx, cy)),
        Stroke::Arc(cx, cy, r, from, to) => {
            let small = (0.0..=reach).contains(&r) || r * (to - from) <= reach;
            let (sin, cos) = from.sin_cos();
            (to >= from && r >= 0.0 && small).then_some(Point::new(cx + r * cos, cy + r * sin))
        }
    }
}

/// Converts a [`Stroke`] primitive (of an icon, a checkmark, an outline) into `zeno`
/// verbs/points, drawn at `scale`.
pub(super) fn write_stroke(
    shape: Stroke,
    scale: f32,
    verbs: &mut Vec<Verb>,
    points: &mut Vec<Point>,
) {
    verbs.clear();
    points.clear();
    if let Some(at) = dot(shape, DOT / scale) {
        push_dot(verbs, points, at);
        return;
    }
    match shape {
        Stroke::Line(x0, y0, x1, y1) => {
            verbs.push(Verb::MoveTo);
            points.push(Point::new(x0, y0));
            verbs.push(Verb::LineTo);
            points.push(Point::new(x1, y1));
        }
        Stroke::Circle(cx, cy, r) => {
            push_arc(verbs, points, (cx, cy), r, 0.0, TAU, false, true);
        }
        Stroke::Arc(cx, cy, r, from, to) => {
            if to >= from {
                push_arc(verbs, points, (cx, cy), r, from, to, false, true);
            }
        }
    }
}

/// The subpaths of a path, each with its points.
fn subpaths<'a>(
    mut points: &'a [Point],
    mut verbs: &'a [Verb],
) -> impl Iterator<Item = (&'a [Point], &'a [Verb])> {
    std::iter::from_fn(move || {
        let next = verbs.iter().skip(1).position(|&v| matches!(v, Verb::MoveTo));
        let (own, rest) = verbs.split_at(next.map_or(verbs.len(), |n| n + 1));
        let count: usize = own
            .iter()
            .map(|v| match v {
                Verb::MoveTo | Verb::LineTo => 1,
                Verb::QuadTo => 2,
                Verb::CurveTo => 3,
                Verb::Close => 0,
            })
            .sum();
        let (at, after) = points.split_at(count.min(points.len()));
        (verbs, points) = (rest, after);
        (!own.is_empty()).then_some((at, own))
    })
}

/// Whether a subpath draws something no more than `reach` across.
fn is_dot((points, verbs): (&[Point], &[Verb]), reach: f32) -> bool {
    let small = |&start: &Point| points.iter().all(|&p| near(p, start, reach));
    verbs.len() > 1 && points.first().is_some_and(small)
}

/// If a subpath of `path`, stroked at `scale`, is a dot, writes the path with its dots as
/// [`push_dot`] does into `verbs` and `points` and returns `true`.
pub(crate) fn with_dots(
    (points_in, verbs_in): (&[Point], &[Verb]),
    scale: f32,
    verbs: &mut Vec<Verb>,
    points: &mut Vec<Point>,
) -> bool {
    let reach = DOT / scale;
    if !subpaths(points_in, verbs_in).any(|sub| is_dot(sub, reach)) {
        return false;
    }
    verbs.clear();
    points.clear();
    for sub in subpaths(points_in, verbs_in) {
        if is_dot(sub, reach) {
            push_dot(verbs, points, sub.0[0]);
        } else {
            points.extend_from_slice(sub.0);
            verbs.extend_from_slice(sub.1);
        }
    }
    true
}

/// Returns the rounded-cap/join `zeno::Stroke` used by [`Frame::stroke`](crate::Frame::stroke).
pub(crate) fn round_stroke(width: f32, scale: f32) -> zeno::Stroke<'static> {
    let mut stroke = zeno::Stroke::new(width * scale);
    stroke.scale(false);
    stroke.cap(zeno::Cap::Round);
    stroke.join(zeno::Join::Round);
    stroke
}
