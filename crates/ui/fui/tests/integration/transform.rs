//! Subtree 2D scale and translate transforms: layout, painting, partial redraws, pointer
//! interaction, drags, focus, scrolling, popups, IME, accessibility and widget coverage.

use std::time::Duration;

use crate::common::{rect_center, sized, window};
use fui::accesskit::Role;
use fui::{
    App, Color, Context, CursorIcon, IconName, Key, Offscreen, Place, Rect, TableColumn, Theme, Ui,
};
use fui_test::{Harness, Setup};

const FRUITS: [(u8, &str); 3] = [(1, "Apple"), (2, "Banana"), (3, "Cherry")];

fn pixel(snap: &fui::Snapshot, x: u32, y: u32) -> u32 {
    snap.pixels[(y * snap.width + x) as usize]
}

fn color_rgb(c: Color) -> u32 {
    let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (ch(c.r) << 16) | (ch(c.g) << 8) | ch(c.b)
}

mod drag;
mod equivalence;
mod focus_overlays;
mod layers;
mod painting;
mod pointer;
mod rich_text;
mod widgets;
