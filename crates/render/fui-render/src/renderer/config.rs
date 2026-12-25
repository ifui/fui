//! 渲染器配置：透明度、抗锯齿、缩放、壁纸与线程。

use super::*;

impl Renderer {
    /// Keeps per-pixel alpha in the frames [`Self::draw`] draws, or stops doing so.
    ///
    /// Such a frame has no background: what is not painted stays clear, and the pixels are
    /// premultiplied by their alpha in sRGB-encoded space. The background color still chooses
    /// how text is drawn, and a [wallpaper](Self::set_wallpaper) does not show. Canvases keep
    /// alpha, so a frame is drawn once, whatever it changes.
    ///
    /// A window shows the alpha only if it was created for it: transparent on macOS and Wayland,
    /// with a visual that has alpha, under a compositing manager, on X11, and without decorations
    /// on Windows, where the frames cover the whole window. Where the window system cannot show
    /// it, as on the web, the renderer stays opaque; see [`Self::is_transparent`].
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Color, Rect, Renderer};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let mut renderer = Renderer::offscreen(8.0, 8.0, 1.0, Color::hex(0xffffff))?;
    /// renderer.set_transparent(true);
    /// renderer.draw(|frame| frame.rect(Rect::new(4.0, 0.0, 4.0, 8.0), Color::hex(0x2563eb)));
    /// let pixels = &renderer.snapshot().unwrap().pixels;
    /// assert_eq!(pixels[0] >> 24, 0);
    /// assert_eq!(pixels[7], 0xff25_63eb);
    /// # Ok(())
    /// # }
    /// ```
    pub fn set_transparent(&mut self, transparent: bool) {
        let transparent = match &mut self.target {
            Target::Window(_, presenter) => presenter.set_transparent(transparent),
            Target::Image(_) => transparent,
        };
        self.stale |= transparent != self.transparent;
        self.transparent = transparent;
    }

    /// Returns whether frames keep per-pixel alpha; see [`Self::set_transparent`].
    pub fn is_transparent(&self) -> bool {
        self.transparent
    }

    /// Returns whether the next frame is drawn whole whatever damage is declared: the first one,
    /// and the one after [`Self::invalidate`] or a change of size, scale, background, fonts or
    /// text antialiasing.
    pub fn is_invalidated(&self) -> bool {
        self.stale
    }

    /// Tells the renderer that the window's state changed other than in size: it was shown, or
    /// its level, decorations or the like were set. On Windows such a change can undo what shows
    /// a transparent window, and the last frame is presented again. Does nothing elsewhere.
    pub fn window_changed(&mut self) {
        if let Target::Window(_, presenter) = &mut self.target {
            presenter.restore();
        }
    }

    /// Sets the background color.
    pub fn set_background(&mut self, background: Color) {
        // Cheap when unchanged, so it may be set every frame.
        if self.background != background.argb() {
            self.stale = true;
            self.background = background.argb();
        }
    }

    /// Sets how text is antialiased. A window follows the system by default, and an offscreen
    /// renderer draws grayscale.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Color, Renderer, TextAntialias};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let mut renderer = Renderer::offscreen(200.0, 100.0, 1.0, Color::hex(0xffffff))?;
    /// assert_eq!(renderer.text_antialias(), TextAntialias::Grayscale);
    /// // As a window would draw on this system.
    /// renderer.set_text_antialias(TextAntialias::System);
    /// # Ok(())
    /// # }
    /// ```
    pub fn set_text_antialias(&mut self, antialias: TextAntialias) {
        self.stale |= antialias != self.text_antialias;
        self.text_antialias = antialias;
    }

    /// Returns how text is antialiased; see [`Self::set_text_antialias`].
    pub fn text_antialias(&self) -> TextAntialias {
        self.text_antialias
    }

    /// Returns the scale factor: physical pixels per logical pixel, including the zoom.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Returns the zoom factor (1 for none).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Color, Renderer};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let mut renderer = Renderer::offscreen(200.0, 100.0, 1.0, Color::hex(0xffffff))?;
    /// assert_eq!(renderer.zoom(), 1.0);
    /// renderer.set_zoom(1.5);
    /// assert_eq!(renderer.zoom(), 1.5);
    /// # Ok(())
    /// # }
    /// ```
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Sets the zoom (1 for none), scaling everything drawn.
    ///
    /// The window keeps its physical size, so its logical size shrinks or grows. Glyphs are
    /// rasterized at the new size and stay sharp.
    pub fn set_zoom(&mut self, zoom: f32) {
        let zoom = if zoom.is_finite() && zoom > 0.0 {
            zoom
        } else {
            1.0
        };
        if zoom == self.zoom {
            return;
        }
        self.stale = true;
        self.scale = self.display * zoom;
        self.zoom = zoom;
    }

    /// Sets or removes the window background image.
    ///
    /// It shows through the background, the base layer ([`Self::base_next_frame`]) and what a
    /// frame fills as a surface ([`Frame::surface`]); everything else draws over it as usual.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use fui_render::{Color, Rect, Renderer, Wallpaper, WallpaperFit};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let mut renderer = Renderer::offscreen(200.0, 100.0, 1.0, Color::hex(0xffffff))?;
    /// let rgba = [255, 0, 0, 255, 0, 0, 255, 255];
    /// let image = Wallpaper::new(2, 1, &rgba, 0.2, WallpaperFit::Fill).map(Arc::new);
    /// renderer.set_wallpaper(image);
    /// renderer.draw(|frame| {
    ///     // A pane of the window shows the image; the card on it does not.
    ///     frame.surface(Rect::new(0.0, 0.0, 60.0, 100.0), Color::hex(0xf4f4f5));
    ///     frame.rounded(Rect::new(80.0, 20.0, 100.0, 60.0), 8.0, Color::hex(0xffffff));
    /// });
    /// # Ok(())
    /// # }
    /// ```
    pub fn set_wallpaper(&mut self, wallpaper: Option<Arc<Wallpaper>>) {
        self.wallpaper = wallpaper;
        self.wall_map.0.clear();
        self.stale = true;
    }

    /// Returns the background image, if any.
    pub fn wallpaper(&self) -> Option<&Arc<Wallpaper>> {
        self.wallpaper.as_ref()
    }

    /// Draws with `threads` threads: 1 disables parallelism, 0 (default) decides by area.
    #[doc(hidden)]
    #[must_use]
    pub fn with_threads(mut self, threads: usize) -> Renderer {
        self.threads = threads;
        self
    }

    /// Hints glyph outlines or not, whatever the platform's default; call before drawing text.
    #[doc(hidden)]
    #[must_use]
    pub fn with_hinting(self, hinting: bool) -> Renderer {
        self.fonts.0.borrow_mut().hinting = hinting;
        self
    }
}
