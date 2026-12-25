//! 绘制几何与像素对齐：像素取整、物理像素边界、线宽、基线、选区横向分段和文本跨度工具。

use super::*;

/// Returns the selection's x spans in a line, at most [`SPANS`]; the rest are not drawn.
pub(crate) fn spans(
    frame: &mut Frame<'_>,
    face: Font,
    s: &str,
    dir: Direction,
    range: std::ops::Range<usize>,
) -> ([(f32, f32); SPANS], usize) {
    let mut bands = [(0.0, 0.0); SPANS];
    let mut n = 0;
    frame.selection_spans(face, s, dir, range, |x1, x2| {
        if n < SPANS {
            bands[n] = (x1, x2);
            n += 1;
        }
    });
    (bands, n)
}

/// Returns the selection's x spans in a row `row` of the paragraph `text`, at most [`SPANS`].
pub(crate) fn spans_row(
    frame: &mut Frame<'_>,
    face: Font,
    (text, row): (&str, std::ops::Range<usize>),
    dir: Direction,
    range: std::ops::Range<usize>,
) -> ([(f32, f32); SPANS], usize) {
    let mut bands = [(0.0, 0.0); SPANS];
    let mut n = 0;
    frame.selection_spans_row(face, (text, row), dir, range, |x1, x2| {
        if n < SPANS {
            bands[n] = (x1, x2);
            n += 1;
        }
    });
    (bands, n)
}

/// More direction changes in one line are very rare.
pub(crate) const SPANS: usize = 16;

/// Returns the baseline of text in a line box `line` tall that starts at `top`, on a physical
/// pixel; see [`baseline_in`].
///
/// A whole logical pixel would be sharp too, but on a dense screen it moves the text up or down
/// by half a pixel depending on where the box happens to start, and off the icon beside it.
pub(crate) fn baseline_of(frame: &Frame<'_>, top: f32, m: &fui_render::Metrics, line: f32) -> f32 {
    let scale = frame.scale();
    round_half_up((top + baseline_in(m, line)) * scale) / scale
}

/// Rounds a position in physical pixels half up, as the renderer does: halves rounded away from
/// zero would put content one pixel off after it scrolls across the window's top or left edge.
pub(crate) fn round_half_up(v: f32) -> f32 {
    let floor = v.floor();
    if v - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// Physical pixel edges `(x0, y0, x1, y1)`.
pub(crate) type Pixels = (i32, i32, i32, i32);

/// The thickness of a line `width` logical pixels thick at `scale`, in logical pixels: whole
/// physical pixels, so that lines of one width look alike wherever they are. At least one, and
/// else rounded down, as borders are on the web.
pub(crate) fn line_width(width: f32, scale: f32) -> f32 {
    if width > 0.0 {
        // Not one less for a product a hair under a whole number.
        (width * scale + 0.001).floor().max(1.0) / scale
    } else {
        width
    }
}

/// A line as thick as the shorter side of `rect`, on whole physical pixels at `scale`.
pub(crate) fn rule(rect: Rect, scale: f32) -> Rect {
    let mut line = snap(rect, scale);
    if rect.w > rect.h {
        line.h = line_width(rect.h, scale);
    } else {
        line.w = line_width(rect.w, scale);
    }
    line
}

/// Where a box in `rect` is drawn: one with a border on whole physical pixels, so that its border
/// is as thick on every side. Layout and input keep `rect`.
pub(crate) fn boxed(style: &Style, rect: Rect, scale: f32) -> Rect {
    match style.border {
        Some(_) => snap(rect, scale),
        None => rect,
    }
}

/// `rect` on the physical pixels it fills at `scale`.
fn snap(rect: Rect, scale: f32) -> Rect {
    let (x0, y0, x1, y1) = pixels(rect, scale);
    let logical = |v: i32| v as f32 / scale;
    Rect::new(logical(x0), logical(y0), logical(x1 - x0), logical(y1 - y0))
}

/// The physical pixels `rect` fills, each edge rounded as the renderer rounds them.
pub(crate) fn pixels(rect: Rect, scale: f32) -> Pixels {
    let edge = |v: f32| round_half_up(v * scale) as i32;
    (
        edge(rect.x),
        edge(rect.y),
        edge(rect.right()),
        edge(rect.bottom()),
    )
}

/// The physical pixels a clip `rect` keeps: those it covers even in part, as the renderer clips.
pub(crate) fn clip_pixels(rect: Rect, scale: f32) -> Pixels {
    if rect.w <= 0.0 || rect.h <= 0.0 {
        return (0, 0, 0, 0);
    }
    let (x0, y0) = ((rect.x * scale).floor(), (rect.y * scale).floor());
    let (x1, y1) = (
        (rect.right() * scale).ceil(),
        (rect.bottom() * scale).ceil(),
    );
    (x0 as i32, y0 as i32, x1 as i32, y1 as i32)
}

/// Returns where the baseline lies in a line box `line` tall, from its top: where the capital
/// letters are in the middle of the box.
///
/// The middle of ascent and descent is not the middle of what is seen: fonts leave more room
/// above capitals than below the baseline, each by its own amount, so text would sit low and
/// beside an icon or a checkbox look off by a pixel. Han characters land in the middle too.
pub(crate) fn baseline_in(m: &fui_render::Metrics, line: f32) -> f32 {
    match m.cap_height > 0.0 {
        true => (line + m.cap_height) / 2.0,
        // A font without capitals: the middle of its ascent and descent.
        false => (line - m.ascent - m.descent) / 2.0 + m.ascent,
    }
}
