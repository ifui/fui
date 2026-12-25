//! Tests of `Canvas`.

use super::*;

const ALL: IRect = IRect {
    x0: i32::MIN,
    y0: i32::MIN,
    x1: i32::MAX,
    y1: i32::MAX,
};

fn canvas(px: &mut [u32], w: usize, h: usize) -> Canvas<'_> {
    Canvas::new(px, w, h, w)
}

include!("tests/blending.rs");
include!("tests/strokes_and_paths.rs");
