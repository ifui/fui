//! 像素混合运算与圆角覆盖率。

use super::*;

/// `x / 255` rounded, exact for `0..=65025`.
#[inline(always)]
pub(super) fn div255(x: u32) -> u32 {
    (x + 128 + ((x + 128) >> 8)) >> 8
}

/// Blends the non-premultiplied `src` over `dst` with coverage `cov` (0–255); opaque result.
#[inline(always)]
pub(super) fn blend(dst: u32, src: u32, cov: u32) -> u32 {
    let a = (src >> 24) & 0xff;

    if a == 0 || cov == 0 {
        return dst;
    }

    let sa = div255(a * cov);

    if sa >= 255 {
        return src | 0xff00_0000;
    }
    mix(dst, src, sa)
}

/// Blends the color of `src` over `dst` with alpha `sa` (0–255), ignoring its own alpha.
///
/// Red and blue share one multiplication in 16-bit lanes. A lane peaks at 65025 and cannot
/// overflow with the carry, so results equal per-channel [`div255`].
#[inline(always)]
pub(super) fn mix(dst: u32, src: u32, sa: u32) -> u32 {
    let da = 255 - sa;
    let rb = (src & 0x00ff_00ff) * sa + (dst & 0x00ff_00ff) * da + 0x0080_0080;
    let rb = ((rb + ((rb >> 8) & 0x00ff_00ff)) >> 8) & 0x00ff_00ff;
    let g = div255(((src >> 8) & 0xff) * sa + ((dst >> 8) & 0xff) * da);
    0xff00_0000 | rb | (g << 8)
}

/// Blends the non-premultiplied `src` over `dst` with coverage `cov` (0–255), as src-over of
/// premultiplied pixels: `dst` keeps its alpha, moved toward opaque by `cov`.
#[inline(always)]
pub(super) fn blend_alpha(dst: u32, src: u32, cov: u32) -> u32 {
    let a = (src >> 24) & 0xff;

    if a == 0 || cov == 0 {
        return dst;
    }

    let sa = div255(a * cov);

    if sa >= 255 {
        return src | 0xff00_0000;
    }
    mix_alpha(dst, src, sa)
}

/// [`mix`] over premultiplied pixels, which keep their alpha: the colors add up as their
/// coverage does, and the alpha becomes `sa + dst_alpha * (255 - sa) / 255`.
#[inline(always)]
pub(super) fn mix_alpha(dst: u32, src: u32, sa: u32) -> u32 {
    let da = 255 - sa;
    let alpha = sa + div255((dst >> 24) * da);
    let rb = (src & 0x00ff_00ff) * sa + (dst & 0x00ff_00ff) * da + 0x0080_0080;
    let rb = ((rb + ((rb >> 8) & 0x00ff_00ff)) >> 8) & 0x00ff_00ff;
    let g = div255(((src >> 8) & 0xff) * sa + ((dst >> 8) & 0xff) * da);
    (alpha << 24) | rb | (g << 8)
}

/// Linearly blends premultiplied `dst` toward premultiplied `src` by `sa` (0–255).
#[inline(always)]
pub(super) fn mix_premul(dst: u32, src: u32, sa: u32) -> u32 {
    let da = 255 - sa;
    let rb = (src & 0x00ff_00ff) * sa + (dst & 0x00ff_00ff) * da + 0x0080_0080;
    let rb = ((rb + ((rb >> 8) & 0x00ff_00ff)) >> 8) & 0x00ff_00ff;
    let ag = ((src >> 8) & 0x00ff_00ff) * sa + ((dst >> 8) & 0x00ff_00ff) * da + 0x0080_0080;
    let ag = ((ag + ((ag >> 8) & 0x00ff_00ff)) >> 8) & 0x00ff_00ff;
    (ag << 8) | rb
}

/// Blends the color of `src` over `dst` with alphas (0–255) per channel, ignoring its own alpha.
#[inline(always)]
pub(super) fn mix_channels(dst: u32, src: u32, [ar, ag, ab]: [u32; 3]) -> u32 {
    let channel = |shift: u32, a: u32| {
        let (s, d) = ((src >> shift) & 0xff, (dst >> shift) & 0xff);
        div255(s * a + d * (255 - a)) << shift
    };
    0xff00_0000 | channel(16, ar) | channel(8, ag) | channel(0, ab)
}

/// Moves the opaque `d` toward `s` by weight `a` (1/256 units, 0–256).
///
/// Red and blue share one multiplication in 16-bit lanes that peak at 65280, so results equal
/// per-channel arithmetic.
#[inline(always)]
pub(super) fn lerp(d: u32, s: u32, a: u32) -> u32 {
    let da = 256 - a;
    let rb = ((d & 0x00ff_00ff) * da + (s & 0x00ff_00ff) * a) >> 8;
    let g = ((d & 0x0000_ff00) * da + (s & 0x0000_ff00) * a) >> 8;
    0xff00_0000 | (rb & 0x00ff_00ff) | (g & 0x0000_ff00)
}

/// [`lerp`] including the alpha channel, for premultiplied pixels.
#[inline(always)]
pub(super) fn lerp_alpha(d: u32, s: u32, a: u32) -> u32 {
    let da = 256 - a;
    let channel =
        |shift: u32| ((((d >> shift) & 0xff) * da + ((s >> shift) & 0xff) * a) >> 8) << shift;
    channel(24) | channel(16) | channel(8) | channel(0)
}

/// `radii`: top left, top right, bottom right, bottom left.
#[inline(always)]
pub(super) fn corner_radius(radii: [f32; 4], left: bool, top: bool) -> f32 {
    match (left, top) {
        (true, true) => radii[0],
        (false, true) => radii[1],
        (false, false) => radii[2],
        (true, false) => radii[3],
    }
}

/// How strong a soft shadow is along one row, at each column.
#[derive(Clone, Copy)]
pub(super) struct Falloff {
    pub(super) area: IRect,
    /// The radii of the left and right corners on the row's side.
    pub(super) radii: (f32, f32),
    pub(super) blur: f32,
    /// The shadow color's alpha.
    pub(super) strength: f32,
    /// The middle of the row's pixels.
    pub(super) y: f32,
}

impl Falloff {
    /// The opacity (0–255) at column `x`.
    #[inline(always)]
    pub(super) fn at(self, x: i32) -> u32 {
        let px = x as f32 + 0.5;
        let left = 2.0 * px < (self.area.x0 + self.area.x1) as f32;
        let r = if left { self.radii.0 } else { self.radii.1 };
        let d = rounded_distance(self.area, r, px, self.y);
        // Smoothstep: half strength at the edge.
        let u = ((d / self.blur + 1.0) / 2.0).clamp(0.0, 1.0);
        (self.strength * (1.0 - u * u * (3.0 - 2.0 * u))) as u32
    }
}

/// Pixel coverage (`0..=255`) inside `area` rounded by corner radius `r`, at physical pixel
/// `(x, y)`.
///
/// Pixels strictly inside or outside the corner arc exit after a single center check; pixels
/// straddling the boundary use 2×2 sub-pixel SDF averaging so small radii (`2–4 px`) stay smooth
/// and symmetric across fills, clips, gradients, and restored corners.
#[inline(always)]
pub(super) fn rounded_coverage(area: IRect, r: f32, x: i32, y: i32) -> u32 {
    let (fx, fy) = (x as f32, y as f32);
    let d = rounded_distance(area, r, fx + 0.5, fy + 0.5);
    if d <= -0.75 {
        return 255;
    }
    if d >= 0.75 {
        return 0;
    }
    let mut sum = 0.0f32;
    for oy in [0.25, 0.75] {
        for ox in [0.25, 0.75] {
            let sd = rounded_distance(area, r, fx + ox, fy + oy);
            sum += (0.5 - 2.0 * sd).clamp(0.0, 1.0);
        }
    }
    (sum * (255.0 / 4.0) + 0.5) as u32
}

/// Signed distance to the rounded rectangle's edge, negative inside.
#[inline(always)]
fn rounded_distance(area: IRect, r: f32, px: f32, py: f32) -> f32 {
    let half_w = (area.x1 - area.x0) as f32 / 2.0;
    let half_h = (area.y1 - area.y0) as f32 / 2.0;
    let qx = (px - (area.x0 as f32 + half_w)).abs() - (half_w - r);
    let qy = (py - (area.y0 as f32 + half_h)).abs() - (half_h - r);
    let outside = (qx.max(0.0) * qx.max(0.0) + qy.max(0.0) * qy.max(0.0)).sqrt();
    outside + qx.max(qy).min(0.0) - r
}
