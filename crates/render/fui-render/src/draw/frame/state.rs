//! 帧状态：裁剪、变换与字形队列刷新。

use super::*;

impl Frame<'_> {
    pub(crate) fn flush(&mut self) {
        let Some(pending) = self.pending.as_deref_mut() else {
            return;
        };
        let Some(bounds) = pending.bounds.take() else {
            return;
        };
        let (shape, stride, threads) =
            (self.canvas.shape(), self.canvas.stride, self.canvas.threads);
        let (ops, work) = (&pending.ops, pending.pixels * BLEND_COST);
        let lines = self.canvas.lines(bounds.y0, bounds.y1);
        parallel::bands(lines, stride, threads, work, |first, band| {
            let mut band = Canvas::band(band, bounds.y0 as usize + first, shape);
            for op in ops {
                band.glyph(op.format, op.area, &op.data, op.color, op.clip);
            }
        });
        pending.ops.clear();
        pending.pixels = 0;
    }

    /// Blends queued glyphs that overlap `area`, preserving draw order.
    pub(super) fn settle(&mut self, area: IRect) {
        let overlaps = (self.pending.as_deref())
            .and_then(|p| p.bounds)
            .is_some_and(|bounds| !bounds.intersect(area).is_empty());
        if overlaps {
            self.flush();
        }
    }

    /// Returns the canvas bounds in logical pixels, origin top left (the whole window on screen).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Color;
    /// # fui_render::doctest::frame(|frame| {
    /// let all = frame.bounds();
    /// frame.rect(all, Color::hex(0xfafafa));
    /// # });
    /// ```
    pub fn bounds(&self) -> Rect {
        self.bounds
    }

    /// The physical pixels `rect` fills.
    pub(crate) fn area(&self, rect: Rect) -> IRect {
        rect.to_pixels(self.scale).translate(self.shift)
    }

    /// The physical pixels drawing is limited to with `clip`.
    pub(crate) fn clip(&self, clip: Rect) -> IRect {
        if clip.w <= 0.0 || clip.h <= 0.0 {
            return IRect::new(0, 0, 0, 0);
        }
        clip.to_pixels_outer(self.scale).translate(self.shift).intersect(self.limit)
    }

    /// Whether drawing `rect` could reach any pixel being redrawn: a partial redraw draws each
    /// changed part in turn, and what cannot reach it is skipped rather than drawn and clipped.
    /// Logical pixels, where they are drawn. For `fui`.
    #[doc(hidden)]
    pub fn damaged(&self, rect: Rect) -> bool {
        let area = rect.to_pixels_outer(self.scale).translate(self.shift);
        !area.intersect(self.canvas.region).intersect(self.limit).is_empty()
    }

    /// [`Self::limit`] in logical pixels, where it is before the shift.
    pub(crate) fn limit_rect(&self) -> Rect {
        let (s, l) = (
            self.scale,
            self.limit.translate((-self.shift.0, -self.shift.1)),
        );
        Rect::new(
            l.x0 as f32 / s,
            l.y0 as f32 / s,
            (l.x1 - l.x0) as f32 / s,
            (l.y1 - l.y0) as f32 / s,
        )
    }

    /// Runs `paint` with drawing limited to `clip`, whatever clip each call passes, and returns its
    /// result.
    ///
    /// Calls nest, and an inner clip never exceeds the outer one.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// // Draw only in the top half.
    /// frame.within(Rect::new(0.0, 0.0, 300.0, 100.0), |frame| {
    ///     frame.rounded(Rect::new(50.0, 50.0, 200.0, 100.0), 50.0, Color::hex(0x2563eb));
    /// });
    /// # });
    /// ```
    pub fn within<R>(&mut self, clip: Rect, paint: impl FnOnce(&mut Self) -> R) -> R {
        let outer = self.limit;
        self.limit = self.clip(clip);
        let result = paint(self);
        self.limit = outer;
        result
    }

    /// Runs `paint` with drawing limited to `clip`, only if that reaches what is being redrawn: a
    /// partial redraw draws each changed part in turn. For the custom areas of `fui`.
    #[doc(hidden)]
    pub fn within_damage(&mut self, clip: Rect, paint: impl FnOnce(&mut Self)) {
        self.within(clip, |frame| {
            if !frame.limit.intersect(frame.canvas.region).is_empty() {
                paint(frame);
            }
        });
    }

    /// Runs `paint` with what it draws moved by `shift` whole physical pixels and limited to
    /// `clip`, physical pixels `(x0, y0, x1, y1)` of the frame, and returns its result.
    ///
    /// What is drawn at the same place then covers the same pixels, moved, at any scale: content
    /// scrolled so can be copied instead of drawn again. For the scroll areas of `fui`.
    #[doc(hidden)]
    pub fn shifted<R>(
        &mut self,
        shift: (i32, i32),
        (x0, y0, x1, y1): (i32, i32, i32, i32),
        paint: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let outer = (self.limit, self.shift);
        self.limit = self.limit.intersect(IRect { x0, y0, x1, y1 });
        self.shift = (outer.1.0 + shift.0, outer.1.1 + shift.1);
        let result = paint(self);
        (self.limit, self.shift) = outer;
        result
    }

    /// Runs `paint` at `scale` physical pixels per local logical pixel, moved by `shift` whole
    /// physical pixels and limited to `clip`, physical pixels `(x0, y0, x1, y1)` of the frame,
    /// and returns its result. For transformed subtrees of `fui`.
    #[doc(hidden)]
    pub fn transformed<R>(
        &mut self,
        scale: f32,
        shift: (i32, i32),
        (x0, y0, x1, y1): (i32, i32, i32, i32),
        paint: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let outer = (self.scale, self.bounds, self.limit, self.shift);
        self.limit = self.limit.intersect(IRect { x0, y0, x1, y1 });
        self.scale = scale;
        self.shift = (outer.3.0 + shift.0, outer.3.1 + shift.1);
        self.bounds = Rect::new(
            -self.shift.0 as f32 / scale,
            -self.shift.1 as f32 / scale,
            self.canvas.width as f32 / scale,
            self.canvas.height as f32 / scale,
        );
        let result = paint(self);
        (self.scale, self.bounds, self.limit, self.shift) = outer;
        result
    }

    /// Runs `paint` clipped to the rounded rectangle `rect` (moved by `shift` whole physical
    /// pixels) with corner `radius` (logical pixels), within `clip` (physical pixels), and returns
    /// its result.
    ///
    /// Saves only the four corner squares before `paint` and blends them back outside the corner
    /// arcs afterward, so nesting allocates nothing once its buffer has grown. For clipping
    /// containers of `fui`.
    #[doc(hidden)]
    pub fn within_rounded<R>(
        &mut self,
        rect: Rect,
        radius: impl Into<Corners>,
        shift: (i32, i32),
        (x0, y0, x1, y1): (i32, i32, i32, i32),
        paint: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let radii = self.physical(radius.into());
        let outer = self.limit;
        let area = rect
            .to_pixels(self.scale)
            .translate((self.shift.0 + shift.0, self.shift.1 + shift.1));
        let clip = outer.intersect(IRect { x0, y0, x1, y1 }).intersect(area);
        // The corners as they are before `paint`, to be put back outside the arcs after it.
        let corners = corner_tiles(area, radii).map(|(r, tiles)| {
            let none = IRect::new(0, 0, 0, 0);
            let tiles = tiles.map(|tile| self.canvas.visible(tile, clip).unwrap_or(none));
            let bounds = tiles.into_iter().fold(none, IRect::union);
            // Glyphs not yet drawn there go under the corners.
            self.settle(bounds);
            let base = self.scratch.corners.len();
            for tile in tiles.into_iter().filter(|tile| !tile.is_empty()) {
                self.canvas.copy_append(tile, &mut self.scratch.corners);
            }
            (r, tiles, bounds, base)
        });
        self.limit = clip;
        let result = paint(self);
        self.limit = outer;
        if let Some((r, tiles, bounds, base)) = corners {
            // As do the glyphs drawn inside.
            self.settle(bounds);
            let saved = &self.scratch.corners[base..];
            self.canvas.restore_rounded_corners(area, r, tiles, saved);
            self.scratch.corners.truncate(base);
        }
        result
    }

    /// Runs `paint` at `opacity` (0–1, multiplied with the outer one).
    ///
    /// Each part fades separately, so overlaps look darker than a single faded layer.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// frame.with_opacity(0.5, |frame| {
    ///     frame.rect(Rect::new(0.0, 0.0, 100.0, 40.0), Color::hex(0x2563eb));
    /// });
    /// # });
    /// ```
    pub fn with_opacity<R>(&mut self, opacity: f32, paint: impl FnOnce(&mut Self) -> R) -> R {
        let outer = self.opacity;
        self.opacity = outer * opacity.clamp(0.0, 1.0);
        let result = paint(self);
        self.opacity = outer;
        result
    }

    /// Returns `color` with the opacity of [`Self::with_opacity`] and the fade of
    /// [`Self::with_fade`] applied.
    pub(crate) fn faded(&self, color: Color) -> Color {
        let color = match self.toward {
            Some((b, k)) => Color {
                r: b.r + (color.r - b.r) * k,
                g: b.g + (color.g - b.g) * k,
                b: b.b + (color.b - b.b) * k,
                a: color.a,
            },
            None => color,
        };
        color.alpha(color.a * self.opacity)
    }

    /// Returns the opacity (0–255) images are drawn with.
    pub(crate) fn pixel_opacity(&self) -> u32 {
        let fade = self.toward.map_or(1.0, |(_, k)| k);
        (self.opacity * fade * 255.0).round() as u32
    }

    /// Returns the scale factor: physical pixels per logical pixel.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui_render::doctest::frame(|frame| {
    /// // A line one physical pixel wide is 1 / scale factor logical pixels wide.
    /// let hairline = 1.0 / frame.scale();
    /// assert!(hairline > 0.0);
    /// # });
    /// ```
    pub fn scale(&self) -> f32 {
        self.scale
    }
}
