//! 矢量路径的栅格化、描边覆盖率和直接绘制。

use super::stroke::{round_stroke, write_stroke};
use super::*;

/// Computes the exact clipped physical bounds of `path` under `style` and `transform`.
pub(crate) fn raster_bounds(
    path: (&[Point], &[Verb]),
    style: zeno::Style<'_>,
    transform: Transform,
    scratch: &mut zeno::Scratch,
) -> Option<IRect> {
    if path.1.is_empty() {
        return None;
    }
    let b = scratch.bounds(path, style, Some(transform));
    // Also false for NaN and infinities.
    let near = [b.min.x, b.min.y, b.max.x, b.max.y].iter().all(|v| v.abs() <= MAX_COORDINATE);
    if !near {
        return None;
    }
    let area = IRect {
        x0: pixel(b.min.x.floor()),
        y0: pixel(b.min.y.floor()),
        x1: pixel(b.max.x.ceil()),
        y1: pixel(b.max.y.ceil()),
    };
    (!area.is_empty()).then_some(area)
}

/// Rasterizes `path` into `scratch.mask` for the visible area `area` (moved by `shift` whole
/// physical pixels) and composites it onto `canvas`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn rasterize_to_canvas(
    canvas: &mut Canvas<'_>,
    path: (&[Point], &[Verb]),
    style: zeno::Style<'_>,
    transform: Transform,
    shift: (i32, i32),
    ink: Ink<'_>,
    area: IRect,
    zeno: &mut zeno::Scratch,
    mask: &mut Vec<u8>,
) {
    let (w, h) = (area.width(), area.height());
    let len = w * h;
    if len == 0 {
        return;
    }
    if mask.len() < len {
        mask.resize(len, 0);
    }
    mask[..len].fill(0);
    zeno::Mask::with_scratch(path, zeno)
        .style(style)
        .transform(Some(transform))
        .origin(Origin::TopLeft)
        .size(w as u32, h as u32)
        .offset(Vector::new(
            (shift.0 - area.x0) as f32,
            (shift.1 - area.y0) as f32,
        ))
        .render_into(&mut mask[..len], Some(w));
    match ink {
        Ink::Color(color) => canvas.coverage(area, &mask[..len], color, area),
        Ink::Shade(shade) => canvas.shade_coverage(area, &mask[..len], shade, area),
    }
}

/// Rasterizes `shapes` one at a time into `mask`, which is clear and covers `area`, keeping the
/// larger coverage where they meet. Rasterized as one path, the partly covered pixels of
/// overlapping ends add up, and the joints of an icon or an outline come out as blots.
fn stroke_coverage(
    shapes: &[Stroke],
    width: f32,
    scale: f32,
    area: IRect,
    mask: &mut [u8],
    scratch: &mut VectorScratch,
) {
    let transform = Transform::new(scale, 0.0, 0.0, scale, 0.0, 0.0);
    let style = zeno::Style::Stroke(round_stroke(width, scale));
    let VectorScratch {
        zeno,
        piece,
        verbs,
        points,
        ..
    } = scratch;
    let mut first = true;
    for &shape in shapes {
        write_stroke(shape, scale, verbs, points);
        let path = (points.as_slice(), verbs.as_slice());
        let Some(own) = raster_bounds(path, style, transform, zeno) else {
            continue;
        };
        let own = own.intersect(area);
        if own.is_empty() {
            continue;
        }
        let (w, h) = (own.width(), own.height());
        let corner = (own.y0 - area.y0) as usize * area.width() + (own.x0 - area.x0) as usize;
        let mut one = zeno::Mask::with_scratch(path, zeno);
        one.style(style)
            .transform(Some(transform))
            .origin(Origin::TopLeft)
            .size(w as u32, h as u32)
            .offset(Vector::new(-own.x0 as f32, -own.y0 as f32));
        if std::mem::take(&mut first) {
            one.render_into(&mut mask[corner..], Some(area.width()));
            continue;
        }
        piece.clear();
        piece.resize(w * h, 0);
        one.render_into(piece, Some(w));
        for (row, from) in piece.chunks_exact(w).enumerate() {
            let at = corner + row * area.width();
            for (to, &covered) in mask[at..at + w].iter_mut().zip(from) {
                *to = (*to).max(covered);
            }
        }
    }
}

/// Rasterizes [`Stroke`] primitives into an owned coverage mask matching `area`, for `StrokeCache`.
pub(crate) fn rasterize_stroke_mask(
    shapes: &[Stroke],
    width: f32,
    scale: f32,
    area: IRect,
    scratch: &mut VectorScratch,
) -> Box<[u8]> {
    let mut data = vec![0u8; area.width() * area.height()];
    stroke_coverage(shapes, width, scale, area, &mut data, scratch);
    data.into_boxed_slice()
}

/// Draws [`Stroke`] primitives directly onto `canvas`, moved by `shift` whole physical pixels and
/// reusing `scratch`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_strokes_direct(
    canvas: &mut Canvas<'_>,
    shapes: &[Stroke],
    width: f32,
    scale: f32,
    shift: (i32, i32),
    color: u32,
    clip: IRect,
    scratch: &mut VectorScratch,
) {
    let Some(bounds) = stroke_area(shapes, width, scale) else {
        return;
    };
    let Some(v) = canvas.visible(bounds.translate(shift), clip) else {
        return;
    };
    let mut mask = std::mem::take(&mut scratch.mask);
    mask.clear();
    mask.resize(v.width() * v.height(), 0);
    let area = v.translate((-shift.0, -shift.1));
    stroke_coverage(shapes, width, scale, area, &mut mask, scratch);
    canvas.coverage(v, &mask, color, v);
    scratch.mask = mask;
}
