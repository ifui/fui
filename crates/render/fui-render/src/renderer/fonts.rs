//! 字体加载、共享与字形缓存。

use super::*;

impl FontPreload {
    /// Loads the fonts and weights in `fonts`; [`FontSet::default`] uses the platform's.
    ///
    /// This is what [`FontSystem::new`] does before creating its glyph cache. It may be called on
    /// any thread.
    ///
    /// # Errors
    ///
    /// When no usable font is found. Configured fonts that are missing are skipped, not an
    /// error.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontPreload, FontSet, FontSpec};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let mut set = FontSet::default();
    /// set.mono = vec![FontSpec::Name("Menlo".into())];
    /// let preload = FontPreload::new(&set)?;
    /// # let _ = preload;
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(fonts: &FontSet) -> Result<FontPreload, Error> {
        Ok(FontPreload {
            fonts: Fonts::load(fonts)?,
        })
    }
}

impl FontSystem {
    /// Loads the fonts and weights in `fonts`; [`FontSet::default`] uses the platform's.
    ///
    /// # Errors
    ///
    /// When no usable font is found. Configured fonts that are missing are skipped, not an
    /// error.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontSet, FontSpec, FontSystem};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let mut set = FontSet::default();
    /// set.mono = vec![FontSpec::Name("Menlo".into())];
    /// let fonts = FontSystem::new(&set)?;
    /// # let _ = fonts;
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(fonts: &FontSet) -> Result<FontSystem, Error> {
        Ok(FontSystem::from_preload(FontPreload::new(fonts)?))
    }

    /// Creates a font system from fonts loaded ahead by [`FontPreload`].
    ///
    /// Unlike [`Self::new`], this does no font discovery or file loading, so it is cheap to call
    /// on the drawing thread after loading the fonts in the background.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontPreload, FontSet, FontSystem};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let preload = FontPreload::new(&FontSet::default())?;
    /// let fonts = FontSystem::from_preload(preload);
    /// # let _ = fonts;
    /// # Ok(())
    /// # }
    /// ```
    pub fn from_preload(preload: FontPreload) -> FontSystem {
        let glyphs = GlyphCache::new(preload.fonts);
        FontSystem(Rc::new(RefCell::new(glyphs)))
    }

    /// Returns the metrics of `font`, in logical pixels.
    ///
    /// A monospaced cell width is the advance of `0`. Italic text has the same metrics.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Font, FontSet, FontSystem};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let fonts = FontSystem::new(&FontSet::default())?;
    /// let metrics = fonts.metrics(Font::ui(14.0));
    /// assert!(metrics.ascent + metrics.descent > 14.0 * 0.8);
    /// # Ok(())
    /// # }
    /// ```
    pub fn metrics(&self, font: Font) -> Metrics {
        self.0.borrow().metrics(font.kind, font.size)
    }

    /// Returns a number that changes whenever the fonts change, through
    /// [`Renderer::set_fonts`]. Font systems not shared never have the same one. A cache of
    /// measurements is valid while it stays the same.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Color, FontSet, Renderer};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let mut renderer = Renderer::offscreen(200.0, 100.0, 1.0, Color::hex(0xffffff))?;
    /// let before = renderer.font_system().revision();
    /// renderer.set_fonts(&FontSet::default())?;
    /// assert_ne!(renderer.font_system().revision(), before);
    /// # Ok(())
    /// # }
    /// ```
    pub fn revision(&self) -> u64 {
        self.0.borrow().revision
    }

    /// Sets the desktop's text settings, which text following the system takes as defaults.
    /// Returns whether they changed; renderers drawing with these fonts then need
    /// [`Renderer::invalidate`]. See [`DesktopTextSettings`] for an example.
    pub fn set_desktop_settings(&self, settings: DesktopTextSettings) -> bool {
        self.0.borrow_mut().set_desktop(settings)
    }

    /// Sets the text contrast override (`1000..=2200`, matching Windows `ClearType`, default
    /// `1400`; `None` restores the renderer default). Returns whether it changed.
    ///
    /// Renderers sharing these fonts pick up the updated coverage table on their next frame.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Color, Renderer};
    ///
    /// # fn main() -> Result<(), fui_render::Error> {
    /// let renderer = Renderer::offscreen(200.0, 100.0, 1.0, Color::hex(0xffffff))?;
    /// assert!(renderer.font_system().set_text_contrast(Some(1600)));
    /// assert!(!renderer.font_system().set_text_contrast(Some(1600)));
    /// # Ok(())
    /// # }
    /// ```
    pub fn set_text_contrast(&self, contrast: Option<u16>) -> bool {
        self.0.borrow_mut().set_contrast(contrast)
    }
}
