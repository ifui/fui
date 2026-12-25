//! Containers with `clip` and a corner radius clip their children to the rounded corners.

use std::time::{Duration, Instant};

use fui::{
    App, Bitmap, Color, Context, FillRule, Frame, Offscreen, Path, Rect, Sizing, Style, Theme, Ui,
};
use fui_test::{Harness, Setup};

fn pixel(target: &Offscreen, x: u32, y: u32) -> u32 {
    let snap = target.snapshot();
    snap.pixels[(y * snap.width + x) as usize]
}

mod borders;
mod clipping;
mod focus;
mod partial;
mod scale;
