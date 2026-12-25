//! The renderer and frame drawing.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use winit::window::Window;

use crate::cache::StrokeCache;
use crate::draw::canvas::{Canvas, IRect, Scratch, Wall};
use crate::draw::frame::Pending;
use crate::geometry::{pixel, pixel_round};
use crate::parallel;
use crate::present::{self, Presenter};
use crate::region::Region;
use crate::text::Metrics;
use crate::text::font::Fonts;
use crate::text::glyphs::GlyphCache;
use crate::text::line::{Direction, TextCluster};
use crate::wallpaper::{Map, Wallpaper};
use crate::{
    Color, Covered, DesktopTextSettings, Error, Font, FontSet, Frame, Rect, TextAntialias,
};

mod config;
mod damage;
mod draw;
mod fonts;
mod lifecycle;
mod text;

/// Holds the fonts, glyph cache and presentation target, and draws whole frames.
pub struct Renderer {
    pub(crate) target: Target,
    /// The fonts and glyph cache, which the other windows of the thread may share.
    pub(crate) fonts: FontSystem,
    pub(crate) strokes: StrokeCache,
    scratch: Scratch,
    /// See [`Self::set_transparent`].
    transparent: bool,
    /// Coverage tables: `[0]` for dark ink (light surfaces), `[1]` for light ink (dark surfaces).
    pub(crate) gamma: [[u8; 256]; 2],
    /// Last contrast applied to `gamma`; synced from `fonts` each frame.
    contrast: Option<u16>,
    /// See [`Self::set_text_antialias`].
    text_antialias: TextAntialias,
    /// The system scale factor times [`Self::zoom`]; see [`Self::resize`] and [`Self::set_zoom`].
    pub(crate) scale: f32,
    /// The system scale factor: kept, since dividing the zoom back out of `scale` drifts.
    display: f32,
    zoom: f32,
    /// `0xAARRGGBB`.
    pub(crate) background: u32,
    /// See [`Self::cover_next_frame`].
    pub(crate) cover: Option<Rect>,
    /// Physical pixels; see [`Self::base_next_frame`].
    pub(crate) base: Vec<(IRect, u32)>,
    pending: Pending,
    /// 0 chooses automatically.
    threads: usize,
    /// Declared damage in physical pixels; `None` means the whole frame.
    damage: Option<Region>,
    /// Pixels declared to move next frame; see [`Self::scroll_next_frame`].
    moved: Option<Move>,
    /// Changes of recent frames, `[0]` the last; `None` means everything. Buffers rotate, so a
    /// redraw must catch up on them.
    history: [Option<Change>; HISTORY],
    /// The next frame must be redrawn whole.
    stale: bool,
    /// See [`Self::set_wallpaper`]; windows may share one.
    wallpaper: Option<Arc<Wallpaper>>,
    /// Image columns and rows of the canvas, and the image area and scale they were made for.
    wall_map: Map,
    wall_span: (IRect, f32),
    /// Buffers reused every frame: base rectangles as image tints, one row, and rows saved while
    /// moving pixels in parallel, released when idle.
    wall_rects: Vec<(IRect, u32)>,
    row: Vec<u32>,
    seam: Vec<u32>,
}

/// The loaded fonts and their glyph cache, which measure text and which renderers draw with.
///
/// It exists apart from any window, so text can be measured before one is created, as when a
/// window's size is counted in character cells. Renderers given the same one
/// ([`Renderer::with_font_system`]) share a single copy of the fonts and the rasterized glyphs.
/// A clone is another handle to the same fonts. It stays on the thread that created it.
///
/// # Examples
///
/// ```
/// use fui_render::{Color, Font, FontSet, FontSystem, Renderer};
///
/// # fn main() -> Result<(), fui_render::Error> {
/// let fonts = FontSystem::new(&FontSet::default())?;
/// // A window for 80 columns and 24 rows of 13 pixel text.
/// let cell = fonts.metrics(Font::mono(13.0));
/// let size = (80.0 * cell.cell, 24.0 * (cell.ascent + cell.descent));
///
/// let mut renderer = Renderer::offscreen(size.0, size.1, 1.0, Color::hex(0xffffff))?;
/// renderer.set_font_system(fonts.clone());
/// assert_eq!(renderer.font_system().metrics(Font::mono(13.0)).cell, cell.cell);
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct FontSystem(pub(crate) Rc<RefCell<GlyphCache>>);

/// Fonts loaded on any thread ahead of a [`FontSystem`].
///
/// [`FontPreload::new`] discovers and opens the fonts, which can be slow; call it on a background
/// thread during startup, then hand the result to [`FontSystem::from_preload`] on the thread that
/// draws. It is [`Send`] and holds no glyph cache, so moving it to another thread is cheap.
///
/// # Examples
///
/// ```
/// use fui_render::{Font, FontPreload, FontSet, FontSystem};
///
/// # fn main() -> Result<(), fui_render::Error> {
/// let set = FontSet::default();
/// let preload = std::thread::spawn(move || FontPreload::new(&set))
///     .join()
///     .expect("the preload thread panicked")?;
/// let fonts = FontSystem::from_preload(preload);
/// assert!(fonts.metrics(Font::ui(14.0)).cell > 0.0);
/// # Ok(())
/// # }
/// ```
pub struct FontPreload {
    fonts: Fonts,
}

/// At least the number of presentation buffers.
const HISTORY: usize = 4;

/// The pixels of a rectangle moved by `(dx, dy)`, in physical pixels.
type Move = (IRect, (i32, i32));

/// What a drawn frame changed: the pixels it moved, then the areas it redrew.
#[derive(Clone, Copy)]
struct Change {
    damage: Region,
    moved: Option<Move>,
}

/// Plans how to bring a buffer `age` frames old up to a frame that moves `moved` and redraws
/// `damage`: the areas to redraw, and the pixels to move first. `None` redraws everything.
///
/// When every frame that moves pixels moves the same rectangle, their moves add up to one, and
/// what an earlier frame redrew inside it moves along with the later frames. Otherwise, and with
/// a wallpaper, which stays in place behind the content, the moved rectangles are redrawn.
fn plan(
    damage: Region,
    moved: Option<Move>,
    age: Option<u32>,
    wall: bool,
    all: IRect,
    history: &[Option<Change>; HISTORY],
) -> Option<(Region, Option<Move>)> {
    let missed = history.get(..age?.checked_sub(1)? as usize)?;
    if missed.iter().any(Option::is_none) {
        return None;
    }
    let changes = || missed.iter().flatten();
    let mut region = damage;
    let mut moves = moved.iter().chain(changes().filter_map(|c| c.moved.as_ref()));
    let shared = match moves.next() {
        Some(&(first, _)) if !wall && moves.all(|&(rect, _)| rect == first) => {
            Some(first.intersect(all))
        }
        Some(_) => {
            let moved = moved.iter().chain(changes().filter_map(|c| c.moved.as_ref()));
            moved.for_each(|&(rect, _)| region.add(rect));
            None
        }
        None => None,
    };
    let Some(rect) = shared.filter(|rect| !rect.is_empty()) else {
        changes().for_each(|c| region.merge(&c.damage));
        return Some((region, None));
    };
    let mut by = moved.map_or((0, 0), |(_, by)| by);
    for change in changes() {
        for &area in change.damage.iter() {
            let inside = area.intersect(rect);
            if inside != area {
                region.add(area);
            }
            region.add(inside.translate(by).intersect(rect));
        }
        if let Some((_, (dx, dy))) = change.moved {
            by = (by.0 + dx, by.1 + dy);
        }
    }
    if by.0.unsigned_abs() >= rect.width() as u32 || by.1.unsigned_abs() >= rect.height() as u32 {
        region.add(rect);
        return Some((region, None));
    }
    Some((region, (by != (0, 0)).then_some((rect, by))))
}

/// The parts of `rect` that moving its pixels by `(dx, dy)` leaves behind.
fn left_behind(rect: IRect, (dx, dy): (i32, i32)) -> [IRect; 2] {
    let rows = if dy > 0 {
        IRect {
            y1: rect.y0 + dy,
            ..rect
        }
    } else {
        IRect {
            y0: rect.y1 + dy,
            ..rect
        }
    };
    let columns = if dx > 0 {
        IRect {
            x1: rect.x0 + dx,
            ..rect
        }
    } else {
        IRect {
            x0: rect.x1 + dx,
            ..rect
        }
    };
    [rows, columns]
}

/// Damage reaching this many tenths of the window redraws it whole.
const PARTIAL_LIMIT: i64 = 6;

/// Smallest redrawn area, in physical pixels, that uses helper threads.
const PARALLEL_PIXELS: usize = 1 << 21;

/// Threads to draw `pixels` with: `threads` if set, else helpers for a large enough area.
fn thread_count(threads: usize, pixels: usize) -> usize {
    match threads {
        0 if pixels >= PARALLEL_PIXELS => parallel::threads(),
        0 => 1,
        n => n,
    }
}

pub(crate) enum Target {
    /// Boxed: a presenter holds a platform connection, far more than an offscreen target, and
    /// one renderer has exactly one.
    Window(Arc<Window>, Box<Presenter>),
    Image(Images),
}

/// Offscreen images, used in turn.
pub(crate) struct Images {
    images: Vec<Snapshot>,
    last: usize,
    /// Frame serial last drawn into each image; 0 means never.
    pub(crate) drawn: Vec<u64>,
    pub(crate) serial: u64,
}

/// A frame rendered offscreen; each pixel is `0xAARRGGBB`.
///
/// # Examples
///
/// ```
/// use fui_render::{Color, Rect, Renderer};
///
/// let Ok(mut renderer) = Renderer::offscreen(4.0, 2.0, 1.0, Color::hex(0xffffff)) else {
///     return;
/// };
/// renderer.draw(|frame| frame.rect(Rect::new(0.0, 0.0, 2.0, 2.0), Color::hex(0xff0000)));
/// let snapshot = renderer.snapshot().unwrap();
/// assert_eq!((snapshot.width, snapshot.height), (4, 2));
/// assert_eq!(snapshot.pixels[0] & 0x00ff_ffff, 0xff0000);
/// assert_eq!(snapshot.pixels[3] & 0x00ff_ffff, 0xffffff);
/// ```
pub struct Snapshot {
    /// The pixel data in row-major order.
    pub pixels: Vec<u32>,
    /// The width in physical pixels.
    pub width: u32,
    /// The height in physical pixels.
    pub height: u32,
}

/// Coverage tables for dark ink (`[0]`, light surfaces) and light ink (`[1]`, dark surfaces).
///
/// An optional `ClearType` `contrast` (`1000..=2200`, Windows default `1400`) scales the base
/// exponents proportionally so system contrast tuning takes effect while stock Windows matches
/// `[1.1, 1.25]`.
fn gammas_for(contrast: Option<u16>) -> [[u8; 256]; 2] {
    let table = |base: f32| {
        let exponent = match contrast {
            Some(value) => (base * (value.clamp(1000, 2200) as f32 / 1400.0)).clamp(0.85, 2.2),
            None => base,
        };
        std::array::from_fn(|i| {
            let coverage = i as f32 / 255.0;
            ((1.0 - (1.0 - coverage).powf(exponent)) * 255.0 + 0.5) as u8
        })
    };
    [table(1.1), table(1.25)]
}

#[cfg(test)]
mod tests;
