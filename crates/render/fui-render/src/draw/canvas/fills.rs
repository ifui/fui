//! 纯色填充、矩形与圆角裁剪。

use super::*;

impl Canvas<'_> {
    /// Fills the canvas, forcing opacity unless it keeps alpha.
    pub(crate) fn fill(&mut self, color: u32) {
        let n = (self.stride * self.height).min(self.px.len());
        let color = if self.alpha {
            color
        } else {
            color | 0xff00_0000
        };
        let (color, stride, threads) = (color, self.stride, self.threads);
        parallel::bands(&mut self.px[..n], stride, threads, n, |_, band| {
            band.fill(color);
        });
    }

    /// Like [`Self::fill`], skipping `covered`.
    pub(crate) fn fill_except(&mut self, color: u32, covered: Option<Covered>) {
        let Some(covered) = covered else {
            return self.fill(color);
        };
        let all = IRect {
            x0: 0,
            y0: 0,
            x1: self.width as i32,
            y1: self.height as i32,
        };
        let color = if self.alpha {
            color
        } else {
            color | 0xff00_0000
        };
        for y in 0..self.height as i32 {
            for (a, b) in uncovered(all, Some(covered), y) {
                self.span(y, a, b).fill(color);
            }
        }
    }

    /// Fills `background`, then `rects` in order, forcing opacity.
    ///
    /// Writes in address order: rows between rectangle edges are identical, so one is built and
    /// copied.
    pub(crate) fn fill_layered(&mut self, background: u32, rects: &[(IRect, u32)]) {
        let (stride, threads, w) = (self.stride, self.threads, self.width as i32);
        if stride == 0 {
            return;
        }
        let n = (stride * self.height).min(self.px.len());
        let force = if self.alpha { 0 } else { 0xff00_0000 };
        parallel::bands(&mut self.px[..n], stride, threads, n, |first, band| {
            let (mut y, bottom) = (first as i32, (first + band.len().div_ceil(stride)) as i32);
            while y < bottom {
                let end = rects
                    .iter()
                    .flat_map(|(r, _)| [r.y0, r.y1])
                    .filter(|&edge| edge > y)
                    .fold(bottom, i32::min);
                let from = (y as usize - first) * stride;
                let to = ((end as usize - first) * stride).min(band.len());
                let (head, rest) = band[from..to].split_at_mut(stride.min(to - from));
                head.fill(background | force);
                for &(r, color) in rects {
                    let last = (w as usize).min(head.len());
                    let (a, b) = (r.x0.clamp(0, w) as usize, r.x1.clamp(0, w) as usize);
                    if r.y0 <= y && y < r.y1 && a < b.min(last) {
                        head[a..b.min(last)].fill(color | force);
                    }
                }
                for line in rest.chunks_mut(stride) {
                    line.copy_from_slice(&head[..line.len()]);
                }
                y = end;
            }
        });
    }

    /// Clears `area`, within the canvas, to transparent: where a frame that keeps alpha redraws.
    pub(crate) fn clear(&mut self, area: IRect) {
        let all = IRect::new(0, 0, self.width as i32, self.height as i32);
        let Some(v) = self.visible(area, all) else {
            return;
        };
        for y in v.y0..v.y1 {
            self.span(y, v.x0, v.x1).fill(0);
        }
    }

    /// Draws a rectangle, blending unless opaque, and skips `covered`. With `tint` it writes the
    /// background image showing through instead.
    pub(crate) fn rect(
        &mut self,
        area: IRect,
        color: u32,
        clip: IRect,
        covered: Option<Covered>,
        tint: Option<Tinted<'_>>,
    ) {
        let Some(v) = self.visible(area, clip) else {
            return;
        };
        let opaque = color >> 24 == 0xff;
        let alpha = self.alpha;
        let (stride, threads) = (self.stride, self.threads);
        let work = v.pixels() * if opaque { 1 } else { BLEND_COST };

        parallel::bands(
            self.lines(v.y0, v.y1),
            stride,
            threads,
            work,
            |first, band| {
                for (i, line) in band.chunks_mut(stride).enumerate() {
                    let y = v.y0 + (first + i) as i32;

                    for (a, b) in uncovered(v, covered, y) {
                        let row = &mut line[a as usize..b as usize];

                        if let Some(tint) = tint {
                            tint.write(y, a, row);
                        } else if opaque {
                            row.fill(color);
                        } else if alpha {
                            wide::mix_span_alpha(row, color, color >> 24);
                        } else {
                            wide::mix_span(row, color, color >> 24);
                        }
                    }
                }
            },
        );
    }

    /// Draws an antialiased rounded rectangle, skipping `covered`; `tint` as in [`Self::rect`].
    ///
    /// `radii` start top left, clockwise, each capped at half the short side.
    pub(crate) fn rounded_rect(
        &mut self,
        area: IRect,
        radii: [f32; 4],
        color: u32,
        clip: IRect,
        covered: Option<Covered>,
        tint: Option<Tinted<'_>>,
    ) {
        match self.alpha {
            true => self.rounded_rect_as::<true>(area, radii, color, clip, covered, tint),
            false => self.rounded_rect_as::<false>(area, radii, color, clip, covered, tint),
        }
    }

    /// [`Self::rounded_rect`] with the canvas mode fixed, so that its loops do not branch on it.
    pub(super) fn rounded_rect_as<const ALPHA: bool>(
        &mut self,
        area: IRect,
        radii: [f32; 4],
        color: u32,
        clip: IRect,
        covered: Option<Covered>,
        tint: Option<Tinted<'_>>,
    ) {
        let limit = area.max_radius();
        let radii = radii.map(|r| r.clamp(0.0, limit));

        if radii.iter().all(|&r| r <= 0.5) {
            self.rect(area, color, clip, covered, tint);
            return;
        }

        let Some(v) = self.visible(area, clip) else {
            return;
        };
        let center = (
            (area.x0 + area.x1) as f32 / 2.0,
            (area.y0 + area.y1) as f32 / 2.0,
        );
        let opaque = color >> 24 == 0xff;
        let alpha = ALPHA;
        // Only the corners need distances to an arc.
        let r_max = radii.iter().copied().fold(0.0, f32::max).ceil() as i32;

        for y in v.y0..v.y1 {
            let py = y as f32 + 0.5;
            let (solid0, solid1) = if y >= area.y0 + r_max && y < area.y1 - r_max {
                (i32::MIN, i32::MAX)
            } else {
                (area.x0 + r_max, area.x1 - r_max)
            };

            for (a, b) in uncovered(v, covered, y) {
                // Left corner, solid middle (possibly empty), right corner.
                let mid0 = solid0.clamp(a, b);
                let mid1 = solid1.clamp(mid0, b);
                let row = self.span(y, a, b);
                let (left, rest) = row.split_at_mut((mid0 - a) as usize);
                let (mid, right) = rest.split_at_mut((mid1 - mid0) as usize);

                if let Some(tint) = tint {
                    tint.write(y, mid0, mid);
                } else if opaque {
                    mid.fill(color);
                } else if alpha {
                    wide::mix_span_alpha(mid, color, color >> 24);
                } else {
                    wide::mix_span(mid, color, color >> 24);
                }

                for (start, part) in [(a, left), (mid1, right)] {
                    for (i, p) in part.iter_mut().enumerate() {
                        let x = start + i as i32;
                        let px = x as f32 + 0.5;
                        let r = corner_radius(radii, px < center.0, py < center.1);
                        let cov = rounded_coverage(area, r, x, y);

                        if cov > 0 {
                            let color = tint.map_or(color, |t| t.at(x, y));
                            *p = if alpha {
                                blend_alpha(*p, color, cov)
                            } else {
                                blend(*p, color, cov)
                            };
                        }
                    }
                }
            }
        }
    }

    /// Fills outside the corner arcs with `color`, rounding content drawn square; `tint` as in
    /// [`Self::rect`].
    ///
    /// `radii` start top left, clockwise, each capped at half the short side.
    pub(crate) fn round_corners(
        &mut self,
        area: IRect,
        radii: [f32; 4],
        color: u32,
        clip: IRect,
        tint: Option<Tinted<'_>>,
    ) {
        match self.alpha {
            true => self.round_corners_as::<true>(area, radii, color, clip, tint),
            false => self.round_corners_as::<false>(area, radii, color, clip, tint),
        }
    }

    /// [`Self::round_corners`] with the canvas mode fixed, so that its loops do not branch on it.
    pub(super) fn round_corners_as<const ALPHA: bool>(
        &mut self,
        area: IRect,
        radii: [f32; 4],
        color: u32,
        clip: IRect,
        tint: Option<Tinted<'_>>,
    ) {
        let Some((radii, corners)) = corner_tiles(area, radii) else {
            return;
        };

        for (corner, r) in corners.into_iter().zip(radii) {
            let Some(v) = self.visible(corner, clip) else {
                continue;
            };

            for y in v.y0..v.y1 {
                for (i, p) in self.span(y, v.x0, v.x1).iter_mut().enumerate() {
                    let x = v.x0 + i as i32;
                    let cov = 255 - rounded_coverage(area, r, x, y);

                    if cov > 0 {
                        let color = tint.map_or(color, |t| t.at(x, y));
                        *p = if ALPHA {
                            blend_alpha(*p, color, cov)
                        } else {
                            blend(*p, color, cov)
                        };
                    }
                }
            }
        }
    }

    /// Puts the pixels `saved` from `tiles` back outside the corners of `area` rounded by `radii`,
    /// blended with what is drawn there along the arcs.
    pub(crate) fn restore_rounded_corners(
        &mut self,
        area: IRect,
        radii: [f32; 4],
        tiles: [IRect; 4],
        saved: &[u32],
    ) {
        let alpha = self.alpha;
        let mut saved = saved.iter();
        for (tile, r) in tiles.into_iter().zip(radii) {
            for y in tile.y0..tile.y1 {
                let row = self.span(y, tile.x0, tile.x1).iter_mut().zip(saved.by_ref());
                for (x, (p, &backdrop)) in (tile.x0..).zip(row) {
                    match rounded_coverage(area, r, x, y) {
                        0 => *p = backdrop,
                        255 => {}
                        cov if alpha => *p = mix_premul(backdrop, *p, cov),
                        cov => *p = mix(backdrop, *p, cov),
                    }
                }
            }
        }
    }
}
