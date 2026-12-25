//! 矩形、图像与圆角绘制。

use super::*;

impl Frame<'_> {
    /// Draws a non-premultiplied RGBA image unscaled, top left at `(x, y)` (logical, rounded to
    /// physical pixels).
    ///
    /// `width` and `height` are physical pixels. Nothing is drawn outside `clip`, or at all when
    /// `rgba` is shorter than `width * height * 4` bytes.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui_render::doctest::frame(|frame| {
    /// // A 2 × 2 checkerboard drawn as is at (10, 10).
    /// let rgba = [0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 255];
    /// let clip = frame.bounds();
    /// frame.pixels((10.0, 10.0), 2, 2, &rgba, clip);
    /// # });
    /// ```
    pub fn pixels(&mut self, (x, y): (f32, f32), width: u32, height: u32, rgba: &[u8], clip: Rect) {
        let opacity = self.pixel_opacity();
        if opacity == 0 || rgba.len() < (width as usize) * (height as usize) * 4 {
            return;
        }
        let area = IRect::new(
            pixel_round(x * self.scale) + self.shift.0,
            pixel_round(y * self.scale) + self.shift.1,
            width as i32,
            height as i32,
        );
        let clip = self.clip(clip);
        self.settle(area.intersect(clip));
        self.canvas.rgba(area, rgba, opacity, clip);
    }

    /// Draws a non-premultiplied RGBA image scaled to `rect` (logical pixels), unfiltered.
    ///
    /// Nothing is drawn outside `clip`, or at all when `rgba` is shorter than `width * height * 4`
    /// bytes.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::Rect;
    /// # fui_render::doctest::frame(|frame| {
    /// // Scale a 2 × 2 image up to 40 × 40.
    /// let rgba = [255_u8; 16];
    /// let clip = frame.bounds();
    /// frame.pixels_scaled(Rect::new(10.0, 10.0, 40.0, 40.0), 2, 2, &rgba, clip);
    /// # });
    /// ```
    pub fn pixels_scaled(&mut self, rect: Rect, width: u32, height: u32, rgba: &[u8], clip: Rect) {
        let opacity = self.pixel_opacity();
        let size = (width as usize, height as usize);
        if opacity == 0 || rgba.len() < size.0 * size.1 * 4 {
            return;
        }
        let area = self.area(rect);
        let clip = self.clip(clip);
        self.settle(area.intersect(clip));
        self.canvas.rgba_scaled(area, size, rgba, opacity, clip);
    }

    /// Draws the base layer: the opaque rectangles `rects` that lie directly on the background,
    /// later ones on top, such as the panes of a window. Must be the frame's first drawing.
    ///
    /// Declared beforehand with [`Renderer::base_next_frame`](crate::Renderer::base_next_frame),
    /// they are filled together with the background in one pass, and this returns at once. A
    /// differing declaration refills the background first; the image is the same either way.
    /// They are surfaces ([`Self::surface`]).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Color, Rect, Renderer};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let mut renderer = Renderer::offscreen(300.0, 200.0, 1.0, Color::hex(0xffffff))?;
    /// let panes = [(Rect::new(0.0, 0.0, 80.0, 200.0), Color::hex(0xf4f4f5))];
    /// renderer.base_next_frame(&panes);
    /// renderer.draw(|frame| {
    ///     frame.base(&panes);
    ///     // The rest of the frame.
    /// });
    /// # Ok(())
    /// # }
    /// ```
    pub fn base(&mut self, rects: &[(Rect, Color)]) {
        let scale = self.scale;
        let painted = self.based.len() == rects.len()
            && (self.based.iter().zip(rects)).all(|(&(area, argb), &(rect, color))| {
                area == rect.to_pixels(scale) && argb == color.argb()
            });
        if painted {
            return;
        }
        self.flush();
        if !self.based.is_empty() {
            if self.canvas.alpha {
                // No background to fill: the canvas clears, and the opaque rects follow.
                let all = IRect::new(0, 0, self.canvas.width as i32, self.canvas.height as i32);
                self.canvas.clear(all);
            } else {
                let all = IRect::new(0, 0, self.canvas.width as i32, self.canvas.height as i32);
                let background = self.background | 0xff00_0000;
                let tint = self.wall.map(|wall| wall.tinted(Color::hex(background & 0x00ff_ffff)));
                self.canvas.rect(all, background, all, None, tint);
            }
        }
        for &(rect, color) in rects {
            self.surface(rect, color);
        }
    }

    /// Draws a rectangle with square corners, clipped to [`Self::bounds`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// frame.rect(Rect::new(0.0, 39.0, 300.0, 1.0), Color::hex(0xe4e4e7));
    /// # });
    /// ```
    pub fn rect(&mut self, rect: Rect, color: Color) {
        self.fill(rect, Corners::default(), color, None, false);
    }

    /// Draws a rounded rectangle with corner radius `radius` (logical pixels).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// frame.rounded(Rect::new(10.0, 10.0, 80.0, 32.0), 6.0, Color::hex(0x2563eb));
    /// # });
    /// ```
    pub fn rounded(&mut self, rect: Rect, radius: impl Into<Corners>, color: Color) {
        self.fill(rect, radius.into(), color, None, false);
    }

    /// Draws a rectangle inside `clip`, rounded where `radius`, one or per corner ([`Corners`]),
    /// is above 0.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// let visible = Rect::new(0.0, 0.0, 300.0, 50.0);
    /// frame.rect_clipped(Rect::new(10.0, 30.0, 80.0, 40.0), 6.0, Color::hex(0x2563eb), visible);
    /// // A tab with only its top corners rounded.
    /// let tab = Rect::new(100.0, 10.0, 80.0, 30.0);
    /// frame.rect_clipped(tab, [6.0, 6.0, 0.0, 0.0], Color::hex(0xffffff), visible);
    /// # });
    /// ```
    pub fn rect_clipped(
        &mut self,
        rect: Rect,
        radius: impl Into<Corners>,
        color: Color,
        clip: Rect,
    ) {
        self.fill(rect, radius.into(), color, Some(clip), false);
    }

    /// Use [`Self::rect_clipped`], which takes per-corner `radii` too.
    ///
    /// Draws a rectangle inside `clip` with per-corner `radii`: top left, top right, bottom right,
    /// bottom left.
    #[deprecated(
        since = "0.2.0",
        note = "use `rect_clipped` with `Corners` or `[f32; 4]`"
    )]
    pub fn rect_corners(&mut self, rect: Rect, radii: [f32; 4], color: Color, clip: Rect) {
        self.rect_clipped(rect, radii, color, clip);
    }

    /// Fills `rect` with `color` as a surface of the window: the background image
    /// ([`Renderer::set_wallpaper`](crate::Renderer::set_wallpaper)) shows through it, as through
    /// the window's background. Without an image it is [`Self::rect`].
    ///
    /// Draw the areas of the window itself with it, such as a sidebar or the page, and what
    /// floats above them (menus, dialogs, cards) with [`Self::rect`] and [`Self::rounded`]. A
    /// surface erases what is beneath it, so drawing one again restores the image there. Inside
    /// [`Self::with_opacity`] it blends as a plain color.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// // The sidebar shows the image; the menu over it does not.
    /// frame.surface(Rect::new(0.0, 0.0, 80.0, 200.0), Color::hex(0xf4f4f5));
    /// frame.rounded(Rect::new(40.0, 40.0, 120.0, 80.0), 8.0, Color::hex(0xffffff));
    /// # });
    /// ```
    pub fn surface(&mut self, rect: Rect, color: Color) {
        self.fill(rect, Corners::default(), color, None, true);
    }

    /// Like [`Self::surface`], inside `clip` and rounded when `radius` is above 0.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// let visible = Rect::new(0.0, 0.0, 300.0, 50.0);
    /// let pane = Rect::new(10.0, 30.0, 80.0, 40.0);
    /// frame.surface_clipped(pane, 6.0, Color::hex(0xffffff), visible);
    /// # });
    /// ```
    pub fn surface_clipped(
        &mut self,
        rect: Rect,
        radius: impl Into<Corners>,
        color: Color,
        clip: Rect,
    ) {
        self.fill(rect, radius.into(), color, Some(clip), true);
    }

    /// Fills a rectangle; as a surface, with the background image showing through.
    pub(super) fn fill(
        &mut self,
        rect: Rect,
        radius: Corners,
        color: Color,
        clip: Option<Rect>,
        surface: bool,
    ) {
        let color = self.faded(color);
        if rect.w <= 0.0 || rect.h <= 0.0 || color.a <= 0.0 {
            return;
        }

        let area = self.area(rect);
        let clip = clip.map_or(self.limit, |c| self.clip(c));
        self.settle(area.intersect(clip));

        let tint = surface.then(|| self.tinted(color)).flatten();
        if radius.max() > 0.0 {
            let radii = self.physical(radius);
            self.canvas.rounded_rect(area, radii, color.argb(), clip, None, tint);
        } else {
            self.canvas.rect(area, color.argb(), clip, None, tint);
        }
    }

    /// Returns the pixels the opaque rounded rectangle `rect` surely covers, so drawing beneath it
    /// can skip them.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// let card = Rect::new(20.0, 20.0, 160.0, 80.0);
    /// let covered = frame.covered(card, 8.0);
    /// frame.shadow(card, 8.0, 12.0, 2.0, Color::hex(0x000000).alpha(0.1), Some(covered));
    /// frame.rounded(card, 8.0, Color::hex(0xffffff));
    /// # });
    /// ```
    pub fn covered(&self, rect: Rect, radius: impl Into<Corners>) -> Covered {
        Covered::new(self.area(rect), self.physical(radius.into()))
    }

    /// `radius` in physical pixels, from the top left, clockwise.
    pub(super) fn physical(&self, radius: Corners) -> [f32; 4] {
        radius.to_array().map(|r| r * self.scale)
    }

    /// Draws a rounded rectangle, skipping the pixels in `covered`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// let card = Rect::new(20.0, 20.0, 160.0, 80.0);
    /// let covered = frame.covered(card, 8.0);
    /// // Draw a border one pixel larger than the card, skipping what the card covers.
    /// frame.rect_except(card.inset(-1.0, -1.0), 9.0, Color::hex(0xe4e4e7), covered);
    /// frame.rounded(card, 8.0, Color::hex(0xffffff));
    /// # });
    /// ```
    pub fn rect_except(
        &mut self,
        rect: Rect,
        radius: impl Into<Corners>,
        color: Color,
        covered: Covered,
    ) {
        let color = self.faded(color);
        if rect.w <= 0.0 || rect.h <= 0.0 || color.a <= 0.0 {
            return;
        }
        let area = self.area(rect);
        let clip = self.limit;
        let radii = self.physical(radius.into());
        self.settle(area.intersect(clip));
        (self.canvas).rounded_rect(area, radii, color.argb(), clip, Some(covered), None);
    }

    /// Fills outside the corner arcs of `rect` with `color`, rounding content already drawn there.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// let photo = Rect::new(10.0, 10.0, 120.0, 80.0);
    /// frame.rect(photo, Color::hex(0x2563eb));
    /// // Trim the corners with the background color.
    /// frame.round_corners(photo, 8.0, Color::hex(0xffffff));
    /// # });
    /// ```
    pub fn round_corners(&mut self, rect: Rect, radius: impl Into<Corners>, color: Color) {
        self.trim_corners(rect, radius.into(), color, false);
    }

    /// Like [`Self::round_corners`], filling with `color` as a surface ([`Self::surface`]): the
    /// background image shows outside the arcs.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui_render::{Color, Rect};
    /// # fui_render::doctest::frame(|frame| {
    /// let page = Color::hex(0xffffff);
    /// frame.surface(frame.bounds(), page);
    /// let photo = Rect::new(10.0, 10.0, 120.0, 80.0);
    /// frame.rect(photo, Color::hex(0x2563eb));
    /// frame.round_surface_corners(photo, 8.0, page);
    /// # });
    /// ```
    pub fn round_surface_corners(&mut self, rect: Rect, radius: impl Into<Corners>, color: Color) {
        self.trim_corners(rect, radius.into(), color, true);
    }

    pub(super) fn trim_corners(
        &mut self,
        rect: Rect,
        radius: Corners,
        color: Color,
        surface: bool,
    ) {
        let color = self.faded(color);
        if rect.w <= 0.0 || rect.h <= 0.0 || color.a <= 0.0 {
            return;
        }
        let area = self.area(rect);
        let clip = self.limit;
        self.settle(area.intersect(clip));
        let tint = surface.then(|| self.tinted(color)).flatten();
        let radii = self.physical(radius);
        (self.canvas).round_corners(area, radii, color.argb(), clip, tint);
    }
}
