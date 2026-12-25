//! 渲染器构建、离屏目标与字体共享。

use super::*;

impl Renderer {
    /// Creates a renderer presenting to `window`, with the fonts and weights in `fonts`;
    /// [`FontSet::default`] uses the platform's.
    ///
    /// # Errors
    ///
    /// When no usable font is found or the platform's presentation buffer cannot be created.
    /// Configured fonts that are missing are skipped, not an error.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # fn create(window: std::sync::Arc<winit::window::Window>) -> Result<(), fui_render::Error> {
    /// use fui_render::{Color, FontSet, FontSpec, FontWeight, FontWeights, Renderer};
    ///
    /// let mut fonts = FontSet::default();
    /// fonts.mono = vec![FontSpec::Name("Menlo".into())];
    /// fonts.weights = FontWeights::uniform(FontWeight(450));
    /// let renderer = Renderer::new(window, Color::hex(0xffffff), &fonts)?;
    /// # let _ = renderer;
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(window: Arc<Window>, background: Color, fonts: &FontSet) -> Result<Renderer, Error> {
        Self::with_font_system(window, background, FontSystem::new(fonts)?)
    }

    /// Like [`Self::new`], with fonts loaded ahead by [`FontPreload`].
    ///
    /// # Errors
    ///
    /// When the platform's presentation buffer cannot be created.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # fn create(
    /// #     window: std::sync::Arc<winit::window::Window>,
    /// #     preload: fui_render::FontPreload,
    /// # ) -> Result<(), fui_render::Error> {
    /// use fui_render::{Color, Renderer};
    ///
    /// let renderer = Renderer::with_preload(window, Color::hex(0xffffff), preload)?;
    /// # let _ = renderer;
    /// # Ok(())
    /// # }
    /// ```
    pub fn with_preload(
        window: Arc<Window>,
        background: Color,
        fonts: FontPreload,
    ) -> Result<Renderer, Error> {
        Self::with_font_system(window, background, FontSystem::from_preload(fonts))
    }

    /// Replaces the fonts with `fonts`, dropping cached glyphs, advances, metrics and lines, and
    /// redraws the whole next frame.
    ///
    /// Renderers sharing the fonts ([`Self::font_system`]) change with it; call
    /// [`Self::invalidate`] on them.
    ///
    /// # Errors
    ///
    /// When no usable font is found; the fonts are then kept.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Color, FontSet, FontWeight, FontWeights, Renderer};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let mut renderer = Renderer::offscreen(200.0, 100.0, 1.0, Color::hex(0xffffff))?;
    /// let mut fonts = FontSet::default();
    /// fonts.weights = FontWeights::uniform(FontWeight(600));
    /// renderer.set_fonts(&fonts)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn set_fonts(&mut self, fonts: &FontSet) -> Result<(), Error> {
        let fonts = Fonts::load(fonts)?;
        self.fonts.0.borrow_mut().set_fonts(fonts);
        self.stale = true;
        Ok(())
    }

    /// Like [`Self::new`], with fonts already loaded: those measured with before the window
    /// existed, or another renderer's ([`Self::font_system`]).
    ///
    /// # Errors
    ///
    /// When the platform's presentation buffer cannot be created.
    pub fn with_font_system(
        window: Arc<Window>,
        background: Color,
        fonts: FontSystem,
    ) -> Result<Renderer, Error> {
        let presenter = Presenter::new(&window).map_err(Error::Surface)?;
        let scale = window.scale_factor() as f32;
        Ok(Self::with_target(
            Target::Window(window, Box::new(presenter)),
            fonts,
            scale,
            background,
        ))
    }

    /// Returns the fonts and glyph cache: what measures text outside a frame, and what a
    /// renderer created later may share ([`Self::with_font_system`], given a clone).
    pub fn font_system(&self) -> &FontSystem {
        &self.fonts
    }

    /// Switches to the fonts and glyph cache in `fonts`.
    pub fn set_font_system(&mut self, fonts: FontSystem) {
        self.fonts = fonts;
        self.stale = true;
    }

    /// Creates a renderer drawing into memory: `width` × `height` logical pixels at `scale`,
    /// with the default fonts. Its text is grayscale unless [`Self::set_text_antialias`] says
    /// otherwise, since the image may be shown on any display.
    ///
    /// # Errors
    ///
    /// When no usable font is found.
    pub fn offscreen(
        width: f32,
        height: f32,
        scale: f32,
        background: Color,
    ) -> Result<Renderer, Error> {
        Self::offscreen_with(width, height, scale, background, &FontSet::default())
    }

    /// Like [`Self::offscreen`], with the fonts and weights in `fonts`.
    ///
    /// # Errors
    ///
    /// When no usable font is found.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Color, Font, FontSet, FontSpec, FontStack, Renderer};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let mut fonts = FontSet::default();
    /// let terminal = fonts.add(FontStack::monospaced(vec![FontSpec::Name("Menlo".into())]));
    /// let mut renderer = Renderer::offscreen_with(200.0, 100.0, 2.0, Color::hex(0), &fonts)?;
    /// renderer.draw(|frame| {
    ///     let clip = frame.bounds();
    ///     frame.text(Font::new(terminal, 13.0), (4.0, 20.0), "$ ls", Color::hex(0xffffff), clip);
    /// });
    /// # Ok(())
    /// # }
    /// ```
    pub fn offscreen_with(
        width: f32,
        height: f32,
        scale: f32,
        background: Color,
        fonts: &FontSet,
    ) -> Result<Renderer, Error> {
        let target = Self::image_target(width, height, scale);
        let fonts = FontSystem::new(fonts)?;
        Ok(Self::with_target(target, fonts, scale, background))
    }

    /// Like [`Self::offscreen_with`], with fonts loaded ahead by [`FontPreload`].
    ///
    /// The fonts are already loaded, so this cannot fail.
    pub fn offscreen_with_preload(
        width: f32,
        height: f32,
        scale: f32,
        background: Color,
        fonts: FontPreload,
    ) -> Renderer {
        let target = Self::image_target(width, height, scale);
        Self::with_target(target, FontSystem::from_preload(fonts), scale, background)
    }

    pub(super) fn image_target(width: f32, height: f32, scale: f32) -> Target {
        let (w, h) = ((width * scale) as u32, (height * scale) as u32);
        Target::Image(Images {
            images: vec![Snapshot {
                pixels: vec![0; (w * h) as usize],
                width: w,
                height: h,
            }],
            last: 0,
            drawn: vec![0],
            serial: 0,
        })
    }

    pub(super) fn with_target(
        target: Target,
        fonts: FontSystem,
        scale: f32,
        background: Color,
    ) -> Renderer {
        let text_antialias = match target {
            Target::Window(..) => TextAntialias::System,
            Target::Image(_) => TextAntialias::Grayscale,
        };
        let contrast = fonts.0.borrow().contrast();
        Renderer {
            target,
            fonts,
            strokes: StrokeCache::new(),
            scratch: Scratch::default(),
            transparent: false,
            gamma: gammas_for(contrast),
            contrast,
            text_antialias,
            scale,
            display: scale,
            zoom: 1.0,
            background: background.argb(),
            cover: None,
            base: Vec::new(),
            pending: Pending::default(),
            threads: 0,
            damage: None,
            moved: None,
            history: [None; HISTORY],
            stale: true,
            wallpaper: None,
            wall_map: (Vec::new(), Vec::new()),
            wall_span: (IRect::new(0, 0, 0, 0), 0.0),
            wall_rects: Vec::new(),
            row: Vec::new(),
            seam: Vec::new(),
        }
    }

    /// Rotates `buffers` offscreen images, imitating a window's buffers.
    #[doc(hidden)]
    #[must_use]
    pub fn with_buffers(mut self, buffers: usize) -> Renderer {
        if let Target::Image(images) = &mut self.target {
            let first = &images.images[0];
            let blank = Snapshot {
                pixels: vec![0; first.pixels.len()],
                width: first.width,
                height: first.height,
            };
            images.images.resize_with(buffers.max(1), || Snapshot {
                pixels: blank.pixels.clone(),
                ..blank
            });
            images.drawn = vec![0; images.images.len()];
        }
        self
    }

    /// Returns the last completed offscreen frame, or `None` for a window.
    pub fn snapshot(&self) -> Option<&Snapshot> {
        match &self.target {
            Target::Window(..) => None,
            Target::Image(images) => Some(&images.images[images.last]),
        }
    }
}
