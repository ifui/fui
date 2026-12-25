//! Drawing a frame: converts logical to physical pixels for [`Canvas`].

use crate::text::emoji as sequence;

use std::mem::take;
use std::ops::Range;
use std::sync::Arc;

use crate::cache::StrokeCache;
use crate::draw::canvas::{
    BLEND_COST, Canvas, Covered, IRect, Ink, Scratch, Shade, Stroke, Tinted, Wall, corner_tiles,
    stroke_area,
};
use crate::geometry::{Corners, pixel, pixel_round, round_half_up};
use crate::gradient::{self, ColorStop, Fine, GradientShape, Layout};
use crate::parallel;
use crate::text::antialias::Raster;
use crate::text::glyphs::{GlyphCache, GlyphFormat, GlyphKey, RangeLine, Shaped};
use crate::text::line::{Direction, LineGlyph, ShapedLine, needs_line};
use crate::text::punctuation::PunctuationContext;
use crate::text::{FontStyle, Metrics};
use crate::vector::{Paint, push_rounded_rect, raster_bounds, rasterize_to_canvas, with_dots};
use crate::{Color, FillRule, Font, FontKind, Path, Rect, StrokeStyle, TextAntialias};

mod cells;
mod effects;
mod glyphs;
mod paint_rects;
mod paths;
mod state;
mod text;
mod text_metrics;

pub use cells::CellSpan;
pub use effects::Capture;

/// Pending glyphs are blended on reaching this count.
const PENDING_LIMIT: usize = 4096;

pub(crate) struct GlyphOp {
    data: Arc<[u8]>,
    /// Bitmap area in physical pixels.
    area: IRect,
    clip: IRect,
    /// `0xAARRGGBB`, or opacity (0–255) for color glyphs.
    color: u32,
    format: GlyphFormat,
}

/// Values shared by the glyphs of one run of cells, computed once for the run.
struct GlyphRun {
    color: Color,
    clip: IRect,
    scale: f32,
    baseline_px: i32,
    size: f32,
    size_px: f32,
    /// Physical pixel font size in quarter pixels.
    size_quarters: u32,
}

/// Glyphs queued for parallel blending; blend them before drawing anything that overlaps.
#[derive(Default)]
pub(crate) struct Pending {
    ops: Vec<GlyphOp>,
    /// Bounds of the visible parts.
    bounds: Option<IRect>,
    pixels: usize,
}

/// The drawing context of one frame: canvas, glyph cache, coverage tables and clip.
///
/// Draws in call order, within the clip of [`Frame::within`] and the opacity of
/// [`Frame::with_opacity`].
///
/// # Examples
///
/// ```
/// # use fui_render::{Color, Rect};
/// # fui_render::doctest::frame(|frame| {
/// let card = Rect::new(20.0, 20.0, 160.0, 80.0);
/// frame.rounded(card, 8.0, Color::hex(0xf4f4f5));
/// frame.rect(Rect::new(20.0, 60.0, 160.0, 1.0), Color::hex(0xe4e4e7));
/// # });
/// ```
pub struct Frame<'a> {
    pub(crate) canvas: Canvas<'a>,
    /// Caches, buffers and tables borrowed from [`Renderer`](crate::Renderer).
    pub(crate) glyphs: &'a mut GlyphCache,
    pub(crate) strokes: &'a mut StrokeCache,
    pub(crate) scratch: &'a mut Scratch,
    /// Coverage tables: `[0]` for dark ink (light surfaces), `[1]` for light ink (dark surfaces).
    pub(crate) gamma: &'a [[u8; 256]; 2],
    pub(crate) antialias: TextAntialias,
    /// Whether the canvas is opaque, as subpixel text needs.
    pub(crate) opaque: bool,
    /// Scale factor.
    pub(crate) scale: f32,
    /// In logical pixels.
    pub(crate) bounds: Rect,
    /// Nothing draws outside it, in physical pixels; see [`Frame::within`].
    pub(crate) limit: IRect,
    /// Whole physical pixels everything drawn moves by; see [`Frame::shifted`].
    pub(crate) shift: (i32, i32),
    /// 0–1; see [`Frame::with_opacity`].
    pub(crate) opacity: f32,
    /// `0xAARRGGBB`.
    pub(crate) background: u32,
    /// Base rectangles already filled with the background; see [`Frame::base`].
    pub(crate) based: &'a [(IRect, u32)],
    /// `Some` queues glyphs for parallel blending.
    pub(crate) pending: Option<&'a mut Pending>,
    /// Backdrop colors move toward and the share of the own color kept; see [`Frame::with_fade`].
    pub(crate) toward: Option<(Color, f32)>,
    /// The background image layer, if any.
    pub(crate) wall: Option<Wall<'a>>,
}

impl<'a> Frame<'a> {
    /// Returns what a surface of the faded `color` writes with the background image showing
    /// through it; `None` without an image, or when the color is not opaque and is blended.
    fn tinted(&self, color: Color) -> Option<Tinted<'a>> {
        let wall = self.wall?;
        (color.a >= 1.0).then(|| wall.tinted(color))
    }
}

impl Frame<'_> {}

/// East Asian wide characters snap to whole pixels, so thousands of ideographs are not cached
/// once per subpixel position.
fn full_width(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x115F | 0x2E80..=0x303E | 0x3041..=0x33FF | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF | 0xA000..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x20000..=0x3FFFD)
}

/// Whether `color` has light Rec. 709 luminance (typically drawn on a dark surface).
pub(super) fn is_light_ink(color: Color) -> bool {
    0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b >= 0.5
}

/// Whether every color of a gradient's table is transparent, so that it draws nothing.
fn clear(ramp: &[Fine]) -> bool {
    ramp.iter().all(|color| color[0] == 0)
}
