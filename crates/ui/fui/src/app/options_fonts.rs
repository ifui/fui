//! 字体：正文字体、等宽字体与自定义字体集合。

use super::*;

impl Options {
    /// Appends a fallback font.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{FontSpec, Options};
    ///
    /// let options = Options::new("Editor")
    ///     .font(FontSpec::Name("Menlo".into()))
    ///     .font(FontSpec::Path("fonts/Custom.ttf".into()));
    /// assert_eq!(options.fonts.ui.len(), 2);
    /// ```
    #[must_use]
    pub fn font(mut self, font: FontSpec) -> Options {
        self.fonts.ui.push(font);
        self
    }

    /// Appends a font for monospaced text; the first that opens is used and the rest cover the
    /// characters it lacks.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{FontSpec, Options};
    ///
    /// let options = Options::new("Editor").mono_font(FontSpec::Name("Menlo".into()));
    /// assert_eq!(options.fonts.mono.len(), 1);
    /// ```
    #[must_use]
    pub fn mono_font(mut self, font: FontSpec) -> Options {
        self.fonts.mono.push(font);
        self
    }

    /// Sets all the fonts: the interface and monospaced lists, their weights, and the stacks
    /// of the app's own kinds of text.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{FontSet, FontSpec, FontStack, FontWeight, FontWeights, Options};
    ///
    /// let mut fonts = FontSet::default();
    /// fonts.weights = FontWeights::uniform(FontWeight(450));
    /// let body = fonts.add(FontStack::proportional(vec![FontSpec::Name("Georgia".into())]));
    /// let options = Options::new("Reader").fonts(fonts);
    /// assert_eq!(options.fonts.stacks.len(), 1);
    /// # let _ = body;
    /// ```
    #[must_use]
    pub fn fonts(mut self, fonts: FontSet) -> Options {
        self.fonts = fonts;
        self
    }
}
