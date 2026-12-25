//! 失效、调整大小与下一帧的损伤区域规划。

use super::*;

impl Renderer {
    /// Redraws the whole next frame, ignoring the declared damage.
    pub fn invalidate(&mut self) {
        self.stale = true;
    }

    /// Updates the size and scale factor; call when either changes. Does nothing offscreen.
    pub fn resize(&mut self) {
        let Target::Window(window, presenter) = &mut self.target else {
            return;
        };
        let size = present::surface_size(window);
        let scale = window.scale_factor();

        let before = (presenter.size(), self.scale);
        self.display = scale as f32;
        self.scale = self.display * self.zoom;
        // The buffer's pixel density follows the display, not the zoom.
        presenter.resize(size.width, size.height, scale);
        self.stale |= (presenter.size(), self.scale) != before;
    }

    /// Returns when to call [`Self::make_idle_purgeable`], or `None` once done or offscreen.
    ///
    /// Drawing may stop before then, so schedule a wake-up.
    pub fn purgeable_at(&self) -> Option<crate::Instant> {
        match &self.target {
            Target::Window(_, presenter) => presenter.purgeable_at(),
            _ => None,
        }
    }

    /// Releases the drawing buffers a peak frame grew, marks all but the displayed buffer purgeable
    /// on Apple platforms, and elsewhere releases the window buffers (except Wayland) until the
    /// next frame.
    ///
    /// Does nothing until enough time has passed since the last frame.
    pub fn make_idle_purgeable(&mut self) {
        self.release_scratch();
        if let Target::Window(_, presenter) = &mut self.target {
            presenter.make_idle_purgeable();
        }
    }

    /// Releases the buffers a peak frame grew, which an idle or hidden renderer needs no longer.
    pub(super) fn release_scratch(&mut self) {
        self.seam = Vec::new();
        self.row = Vec::new();
        self.wall_rects = Vec::new();
        self.pending = Pending::default();
        self.scratch = Scratch::default();
    }

    /// Returns and resets the count of presentation buffers whose content the system reclaimed
    /// while purgeable; always 0 except on Apple platforms.
    pub fn take_reclaimed(&mut self) -> u32 {
        match &mut self.target {
            Target::Window(_, presenter) => presenter.take_reclaimed(),
            Target::Image(_) => 0,
        }
    }

    /// Sets whether the window is in the foreground (focused and not fully covered).
    ///
    /// On Apple platforms, going to the background marks idle buffers purgeable at once.
    pub fn set_foreground(&mut self, foreground: bool) {
        if let Target::Window(_, presenter) = &mut self.target {
            presenter.set_foreground(foreground);
        }
    }

    /// Sets whether the window is fully invisible (covered, minimized, or on another desktop).
    ///
    /// The drawing buffers are released, and Apple platforms make the displayed buffer purgeable
    /// too. Do not draw while invisible, and redraw as soon as it is visible, as the content may
    /// be gone. Does nothing offscreen.
    pub fn set_occluded(&mut self, occluded: bool) {
        if occluded {
            self.release_scratch();
        }
        if let Target::Window(_, presenter) = &mut self.target {
            self.stale |= presenter.set_occluded(occluded);
        }
    }

    /// Returns the size of the window or offscreen image in logical pixels.
    pub fn logical_size(&self) -> (f32, f32) {
        let (w, h) = match &self.target {
            Target::Window(_, presenter) => presenter.size(),
            Target::Image(images) => (images.images[0].width, images.images[0].height),
        };
        (w as f32 / self.scale, h as f32 / self.scale)
    }

    /// Declares that the next [`Self::draw`] covers `rect` with opaque content, so the background
    /// fill skips it (less one pixel per side).
    pub fn cover_next_frame(&mut self, rect: Rect) {
        self.cover = Some(rect);
    }

    /// Declares the rectangles [`Frame::base`] draws next frame, filled with the background.
    ///
    /// Ignored if any color is not opaque. A full redraw with a declaration ignores
    /// [`Self::cover_next_frame`].
    pub fn base_next_frame(&mut self, rects: &[(Rect, Color)]) {
        self.base.clear();
        if rects.iter().all(|(_, color)| color.a >= 1.0) {
            let scale = self.scale;
            (self.base).extend(rects.iter().map(|&(r, c)| (r.to_pixels(scale), c.argb())));
        }
    }

    /// Declares that only `rect` (logical pixels) changes next frame; calls accumulate.
    ///
    /// Without a declaration the whole frame is redrawn. With one, only these areas and those the
    /// current buffer missed are redrawn.
    pub fn damage_next_frame(&mut self, rect: Rect) {
        let area = rect.to_pixels_outer(self.scale);
        self.damage.get_or_insert(Region::EMPTY).add(area);
    }

    /// Declares that the pixels in `area` move by `(dx, dy)` next frame, as when the content of a
    /// scroll area scrolls, so that they are copied instead of drawn again; logical pixels.
    ///
    /// The renderer redraws what comes into view, and the pixels `area` covers only in part. Declare
    /// whatever else changes in `area` with [`Self::damage_next_frame`]. Pixels are copied for one
    /// area per frame, when the move is whole physical pixels; otherwise, and when a wallpaper
    /// shows, `area` is redrawn whole.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Color, Rect, Renderer};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let mut renderer = Renderer::offscreen(100.0, 100.0, 1.0, Color::hex(0xffffff))?;
    /// let item = |y| Rect::new(10.0, y, 20.0, 20.0);
    /// renderer.draw(|frame| frame.rect(item(30.0), Color::hex(0x2563eb)));
    /// // The content scrolls up by 10: only the bottom 10 rows are drawn again.
    /// renderer.scroll_next_frame(Rect::new(0.0, 0.0, 100.0, 100.0), 0.0, -10.0);
    /// renderer.draw(|frame| frame.rect(item(20.0), Color::hex(0x2563eb)));
    /// # Ok(())
    /// # }
    /// ```
    pub fn scroll_next_frame(&mut self, area: Rect, dx: f32, dy: f32) {
        if (dx, dy) == (0.0, 0.0) || area.w <= 0.0 || area.h <= 0.0 {
            return;
        }
        let scale = self.scale;
        let whole = |v: f32| (v * scale - (v * scale).round()).abs() < 1e-3;
        // Edges between pixels, within rounding error, or the nearest one inside the area.
        let edge = |v: f32, inward: fn(f32) -> f32| match whole(v) {
            true => pixel_round(v * scale),
            false => pixel(inward(v * scale)),
        };
        let inner = IRect {
            x0: edge(area.x, f32::ceil),
            y0: edge(area.y, f32::ceil),
            x1: edge(area.right(), f32::floor),
            y1: edge(area.bottom(), f32::floor),
        };
        let by = ((dx * scale).round() as i32, (dy * scale).round() as i32);
        let copied = self.moved.is_none()
            && whole(dx)
            && whole(dy)
            && by.0.unsigned_abs() < inner.width() as u32
            && by.1.unsigned_abs() < inner.height() as u32;
        if !copied {
            self.damage_next_frame(area);
            return;
        }
        self.moved = Some((inner, by));
        let outer = area.to_pixels_outer(scale);
        let damage = self.damage.get_or_insert(Region::EMPTY);
        let part = [
            IRect {
                y1: inner.y0,
                ..outer
            },
            IRect {
                y0: inner.y1,
                ..outer
            },
            IRect {
                x1: inner.x0,
                ..outer
            },
            IRect {
                x0: inner.x1,
                ..outer
            },
        ];
        let strips = left_behind(inner, by).into_iter().chain(part);
        strips.filter(|strip| !strip.is_empty()).for_each(|strip| damage.add(strip));
    }
}
