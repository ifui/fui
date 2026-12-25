//! 记录并绘制多条路径的 `PathList`。

use super::path::copy;
use super::*;

/// How a path is painted.
#[derive(Clone, Copy)]
pub(crate) enum Paint<'a> {
    Fill(FillRule),
    Stroke(StrokeStyle<'a>),
}

impl Paint<'_> {
    /// The style of `points` in physical pixels, dashes scaled into `dashes`.
    pub(crate) fn to_zeno<'b>(
        self,
        scale: f32,
        dashes: &'b mut Vec<f32>,
        points: &[Point],
    ) -> zeno::Style<'b> {
        match self {
            Paint::Fill(rule) => zeno::Style::Fill(rule.to_zeno()),
            Paint::Stroke(style) => zeno::Style::Stroke(style.to_zeno(scale, dashes, points)),
        }
    }
}

/// Paths copied as a canvas paints them, drawn when its frame is. For the canvases of `fui`.
#[doc(hidden)]
#[derive(Default)]
pub struct PathList {
    verbs: Vec<Verb>,
    points: Vec<Point>,
    dashes: Vec<f32>,
    stops: Vec<ColorStop>,
    ops: Vec<PathOp>,
}

/// What a recorded path is painted with.
#[derive(Clone, Copy)]
enum Tone {
    Solid(Color),
    /// The stops in `PathList::stops` from `.2.0` to `.2.1`, laid out over an area.
    Gradient(GradientShape, Rect, (u32, u32)),
}

struct PathOp {
    /// Where its verbs, points and dashes end.
    ends: (u32, u32, u32),
    /// Without its dashes.
    paint: Paint<'static>,
    tone: Tone,
}

impl PathList {
    /// Forgets the paths, keeping the buffers.
    pub fn clear(&mut self) {
        self.verbs.clear();
        self.points.clear();
        self.dashes.clear();
        self.stops.clear();
        self.ops.clear();
    }

    /// Copies `path` filled with `rule`: returns its index and a hash of what it draws.
    pub fn fill(&mut self, path: &Path, rule: FillRule, color: Color) -> (u32, u64) {
        self.push(copy(path), Paint::Fill(rule), &[], Tone::Solid(color))
    }

    /// Adds `rect` rounded by `radius`, filled with `color`: returns its index and a hash of what
    /// it draws.
    pub fn fill_rounded(&mut self, rect: Rect, radius: Corners, color: Color) -> (u32, u64) {
        let outline = |v: &mut Vec<Verb>, p: &mut Vec<Point>| push_rounded_rect(rect, radius, v, p);
        self.push(
            outline,
            Paint::Fill(FillRule::NonZero),
            &[],
            Tone::Solid(color),
        )
    }

    /// Copies `path` filled with `rule` and a gradient of `stops` over `area` as `shape`: returns
    /// its index and a hash of what it draws.
    pub fn fill_gradient(
        &mut self,
        path: &Path,
        rule: FillRule,
        gradient: (GradientShape, &[ColorStop]),
        area: Rect,
    ) -> (u32, u64) {
        let tone = self.gradient(gradient, area);
        self.push(copy(path), Paint::Fill(rule), &[], tone)
    }

    /// Adds `rect` rounded by `radius`, filled with a gradient of `stops` over it as `shape`:
    /// returns its index and a hash of what it draws.
    pub fn fill_rounded_gradient(
        &mut self,
        rect: Rect,
        radius: Corners,
        gradient: (GradientShape, &[ColorStop]),
    ) -> (u32, u64) {
        let tone = self.gradient(gradient, rect);
        let outline = |v: &mut Vec<Verb>, p: &mut Vec<Point>| push_rounded_rect(rect, radius, v, p);
        self.push(outline, Paint::Fill(FillRule::NonZero), &[], tone)
    }

    /// Copies `path` stroked with `style`: returns its index and a hash of what it draws.
    pub fn stroke(&mut self, path: &Path, style: StrokeStyle<'_>, color: Color) -> (u32, u64) {
        let paint = Paint::Stroke(StrokeStyle {
            dashes: &[],
            ..style
        });
        self.push(copy(path), paint, style.dashes, Tone::Solid(color))
    }

    /// Keeps `stops` for a gradient over `area`.
    fn gradient(&mut self, (shape, stops): (GradientShape, &[ColorStop]), area: Rect) -> Tone {
        let start = self.stops.len() as u32;
        self.stops.extend_from_slice(stops);
        Tone::Gradient(shape, area, (start, self.stops.len() as u32))
    }

    /// Appends the geometry `outline` writes, painted with `paint`, `dashes` and `tone`.
    fn push(
        &mut self,
        outline: impl FnOnce(&mut Vec<Verb>, &mut Vec<Point>),
        paint: Paint<'static>,
        dashes: &[f32],
        tone: Tone,
    ) -> (u32, u64) {
        let (verbs, points) = (self.verbs.len(), self.points.len());
        outline(&mut self.verbs, &mut self.points);
        let mut h = FxHasher::default();
        self.verbs[verbs..].iter().for_each(|&v| (v as u8).hash(&mut h));
        let floats = self.points[points..].iter().flat_map(|p| [p.x, p.y]);
        let floats = floats.chain(dashes.iter().copied());
        let rgba = |c: Color| [c.r, c.g, c.b, c.a];
        let (color, gradient) = match tone {
            Tone::Solid(color) => (rgba(color), None),
            Tone::Gradient(shape, area, (from, to)) => {
                let stops = &self.stops[from as usize..to as usize];
                let stops = stops.iter().flat_map(move |s| [s.at].into_iter().chain(rgba(s.color)));
                let shape = match shape {
                    GradientShape::Linear(angle) => [1.0, angle],
                    GradientShape::Radial => [2.0, 0.0],
                };
                let area = [area.x, area.y, area.w, area.h];
                ([0.0; 4], Some(shape.into_iter().chain(area).chain(stops)))
            }
        };
        floats
            .chain(color)
            .chain(gradient.into_iter().flatten())
            .for_each(|f| f.to_bits().hash(&mut h));
        match paint {
            Paint::Fill(rule) => rule.hash(&mut h),
            Paint::Stroke(s) => {
                (s.cap, s.join).hash(&mut h);
                [s.width, s.miter_limit, s.dash_offset].map(f32::to_bits).hash(&mut h);
            }
        }
        self.dashes.extend_from_slice(dashes);
        let ends = (self.verbs.len(), self.points.len(), self.dashes.len());
        let ends = (ends.0 as u32, ends.1 as u32, ends.2 as u32);
        self.ops.push(PathOp { ends, paint, tone });
        (self.ops.len() as u32 - 1, h.finish())
    }

    /// Draws path `index` moved by `offset` logical pixels.
    pub fn draw(&self, index: u32, frame: &mut Frame<'_>, offset: (f32, f32), clip: Rect) {
        let index = index as usize;
        let start = index.checked_sub(1).map_or((0, 0, 0), |i| self.ops[i].ends);
        let PathOp { ends, paint, tone } = self.ops[index];
        let range = |a: u32, b: u32| a as usize..b as usize;
        let data = (
            &self.points[range(start.1, ends.1)],
            &self.verbs[range(start.0, ends.0)],
        );
        let paint = match paint {
            Paint::Stroke(style) => {
                Paint::Stroke(style.dash(&self.dashes[range(start.2, ends.2)], style.dash_offset))
            }
            fill => fill,
        };
        match tone {
            Tone::Solid(color) => frame.draw_path(data, offset, paint, color, clip),
            Tone::Gradient(shape, area, (from, to)) => {
                let stops = &self.stops[from as usize..to as usize];
                frame.draw_path_gradient(data, offset, paint, (shape, stops, area), clip)
            }
        }
    }
}
