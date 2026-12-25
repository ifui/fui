//! 圆角矩形阴影及其逐行衰减。

use super::*;

/// Shorter spans of a shadow row blend pixel by pixel: finding their constant part costs more
/// than it saves. As measured, that is below about 256 pixels on 64-bit ARM, and below 32 on
/// x86-64, where each pixel costs more.
const SHADOW_SPAN: i32 = if cfg!(target_arch = "aarch64") {
    256
} else {
    32
};

impl Canvas<'_> {
    /// Draws a rounded rectangle's shadow, fading from `blur` pixels inside the edge to `blur`
    /// outside. Skips `covered`.
    pub(crate) fn shadow(
        &mut self,
        area: IRect,
        radii: [f32; 4],
        blur: f32,
        color: u32,
        clip: IRect,
        covered: Option<Covered>,
    ) {
        match self.alpha {
            true => self.shadow_as::<true>(area, radii, blur, color, clip, covered),
            false => self.shadow_as::<false>(area, radii, blur, color, clip, covered),
        }
    }

    /// [`Self::shadow`] with the canvas mode fixed, so that its loops do not branch on it.
    pub(super) fn shadow_as<const ALPHA: bool>(
        &mut self,
        area: IRect,
        radii: [f32; 4],
        blur: f32,
        color: u32,
        clip: IRect,
        covered: Option<Covered>,
    ) {
        let spread = pixel(blur.ceil());
        let outer = IRect {
            x0: area.x0 - spread,
            y0: area.y0 - spread,
            x1: area.x1 + spread,
            y1: area.y1 + spread,
        };
        let Some(v) = self.visible(outer, clip) else {
            return;
        };
        let radii = radii.map(|r| r.min(area.max_radius()).max(0.0));
        let strength = ((color >> 24) & 0xff) as f32;
        let alpha = ALPHA;

        let middle = (area.x0 as f32 + (area.x1 - area.x0) as f32 / 2.0).floor() as i32;
        let center = (area.y0 + area.y1) as f32 / 2.0;
        for y in v.y0..v.y1 {
            let py = y as f32 + 0.5;
            let top = py < center;
            let falloff = Falloff {
                area,
                radii: (
                    corner_radius(radii, true, top),
                    corner_radius(radii, false, top),
                ),
                blur,
                strength,
                y: py,
            };
            let opacity = |x| falloff.at(x);
            for (start, end) in uncovered(v, covered, y) {
                // Along a row, the opacity rises toward the middle of the shadow and falls after
                // it: two binary searches find the part at its peak, which blends as one span.
                let (first, last) = match end - start >= SHADOW_SPAN && blur > 0.0 {
                    true => {
                        let center = middle.clamp(start, end - 1);
                        let peak = opacity(center);
                        let first = shadow_partition(start, center, |x| opacity(x) < peak);
                        let last = shadow_partition(center + 1, end, |x| opacity(x) == peak);
                        let row = self.span(y, first, last);
                        match alpha {
                            true => wide::mix_span_alpha(row, color, peak),
                            false => wide::mix_span(row, color, peak),
                        }
                        (first, last)
                    }
                    false => (end, end),
                };
                for (from, to) in [(start, first), (last, end)] {
                    let row = self.span(y, from, to);
                    match alpha {
                        true => wide::mix_falloff_alpha(row, from, falloff, color),
                        false => wide::mix_falloff(row, from, falloff, color),
                    }
                }
            }
        }
    }
}

/// Returns the first column of `start..end` where `test`, true and then false along it, is false.
fn shadow_partition(mut start: i32, mut end: i32, test: impl Fn(i32) -> bool) -> i32 {
    while start < end {
        let middle = start + (end - start) / 2;
        if test(middle) {
            start = middle + 1;
        } else {
            end = middle;
        }
    }
    start
}
