//! 字体配置的公开类型：字体种类、字重、字体栈与字体集合。

use super::*;

/// A kind of font.
///
/// Each kind has its own primary font and falls back to the fonts of related kinds.
///
/// # Examples
///
/// ```
/// # use fui_render::{Color, Font};
/// # fui_render::doctest::frame(|frame| {
/// let clip = frame.bounds();
/// let ink = Color::hex(0x18181b);
/// frame.text(Font::ui(14.0), (10.0, 30.0), "Note", ink, clip);
/// frame.text(Font::mono(14.0), (10.0, 60.0), "let x = 1;", ink, clip);
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FontKind {
    /// The interface font.
    Ui,
    /// The monospaced font, for code and aligned numbers; the interface font when the system has
    /// none.
    Mono,
    /// The math font, for formulas; [`FontKind::Ui`] when the system has none.
    Math,
    /// The stack at this index of [`FontSet::stacks`]; [`FontKind::Ui`] when there is none.
    Custom(u8),
}

/// The weights of text, from 100 to 900 with 400 regular; other values are clamped.
///
/// [`ui`](Self::ui) also applies to [`FontKind::Math`]. Bold text is three hundred units heavier.
///
/// # Examples
///
/// ```
/// use fui_render::{FontWeight, FontWeights};
///
/// let mut weights = FontWeights::uniform(FontWeight(500));
/// weights.mono = FontWeight::NORMAL;
/// assert_eq!(FontWeights::default(), FontWeights::uniform(FontWeight(400)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct FontWeights {
    /// The weight of interface and math text.
    pub ui: FontWeight,
    /// The weight of monospaced text.
    pub mono: FontWeight,
}

impl FontWeights {
    /// Returns the same `weight` for all text.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontWeight, FontWeights};
    ///
    /// let light = FontWeights::uniform(FontWeight::LIGHT);
    /// assert_eq!((light.ui, light.mono), (FontWeight(300), FontWeight(300)));
    /// ```
    pub const fn uniform(weight: FontWeight) -> FontWeights {
        FontWeights {
            ui: weight,
            mono: weight,
        }
    }
}

impl Default for FontWeights {
    fn default() -> Self {
        FontWeights::uniform(FontWeight::NORMAL)
    }
}

/// Fonts of the app's own for one kind of text, such as a terminal or the body of a document:
/// tried in order, then the interface or monospaced fonts it is based on.
///
/// Add it to [`FontSet::stacks`] and draw with the [`FontKind`] that [`FontSet::add`] returns.
///
/// # Examples
///
/// ```
/// use fui_render::{FontSet, FontSpec, FontStack, FontWeight};
///
/// let mut fonts = FontSet::default();
/// let terminal = fonts.add(FontStack::monospaced(vec![FontSpec::Name("Menlo".into())]));
/// let georgia = vec![FontSpec::Name("Georgia".into())];
/// let body = fonts.add(FontStack::proportional(georgia).weight(FontWeight(450)));
/// assert_ne!(terminal, body);
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FontStack {
    /// The fonts, each tried when the ones before lack a character. Fonts that cannot be found
    /// or opened are skipped.
    pub fonts: Vec<FontSpec>,
    /// The weight, from 100 to 900; `None` uses that of the kind it is based on.
    pub weight: Option<FontWeight>,
    /// Whether text is laid out in cells: the stack then continues with the monospaced fonts,
    /// has no ligatures in running text, and uses the font's own italic when its cells match.
    /// Otherwise it continues with the interface fonts.
    pub monospaced: bool,
    /// OpenType features applied to text of this stack, in place of the set's for its kind.
    pub features: Vec<FontFeature>,
}

impl FontStack {
    /// Returns a stack of `fonts` that continues with the interface fonts.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontSpec, FontStack};
    ///
    /// let body = FontStack::proportional(vec![FontSpec::Name("Georgia".into())]);
    /// assert!(!body.monospaced);
    /// ```
    pub fn proportional(fonts: Vec<FontSpec>) -> FontStack {
        FontStack {
            fonts,
            weight: None,
            monospaced: false,
            features: Vec::new(),
        }
    }

    /// Returns a stack of `fonts` that continues with the monospaced fonts.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontSpec, FontStack};
    ///
    /// let terminal = FontStack::monospaced(vec![FontSpec::Name("Menlo".into())]);
    /// assert!(terminal.monospaced);
    /// ```
    pub fn monospaced(fonts: Vec<FontSpec>) -> FontStack {
        FontStack {
            fonts,
            weight: None,
            monospaced: true,
            features: Vec::new(),
        }
    }

    /// Sets the weight, from 100 to 900.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontStack, FontWeight};
    ///
    /// let stack = FontStack::monospaced(Vec::new()).weight(FontWeight::MEDIUM);
    /// assert_eq!(stack.weight, Some(FontWeight::MEDIUM));
    /// ```
    #[must_use]
    pub fn weight(mut self, weight: FontWeight) -> FontStack {
        self.weight = Some(weight);
        self
    }

    /// Sets the OpenType features applied to text of this stack, such as stylistic sets
    /// (`ss01`) and character variants (`cv01`).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontFeature, FontStack};
    ///
    /// let code = FontStack::monospaced(Vec::new()).features([FontFeature::on(*b"zero")]);
    /// assert_eq!(code.features.len(), 1);
    /// ```
    #[must_use]
    pub fn features(mut self, features: impl IntoIterator<Item = FontFeature>) -> FontStack {
        self.features = features.into_iter().collect();
        self
    }
}

/// The fonts of every kind, each list tried in order when a font lacks a character.
///
/// An empty list uses the platform defaults. Fonts that cannot be found or opened are skipped
/// without an error. A configured interface or monospaced font stays where it was set: the other
/// kind turns to it only for a character no other font has.
///
/// A color emoji font is the exception. The first one configured, among the interface fonts, the
/// monospaced fonts and then the stacks, draws the emoji it has in every kind of text, ahead of
/// the system's emoji font, which still draws the rest.
///
/// # Examples
///
/// ```
/// use fui_render::{FontFeature, FontSet, FontSpec, FontWeight, FontWeights};
///
/// let mut fonts = FontSet::default();
/// fonts.mono = vec![FontSpec::Name("JetBrains Mono".into()), FontSpec::Name("Menlo".into())];
/// fonts.weights = FontWeights::uniform(FontWeight(450));
/// fonts.features.mono = vec![FontFeature::on(*b"zero")];
/// fonts.cjk_language = Some("ja".into());
/// ```

#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct FontSet {
    /// The interface fonts, also for math text when the system has no math font.
    pub ui: Vec<FontSpec>,
    /// The monospaced fonts.
    pub mono: Vec<FontSpec>,
    /// The weights of interface and monospaced text.
    pub weights: FontWeights,
    /// OpenType features for interface and monospaced text.
    pub features: FontFeatures,
    /// The stacks of [`FontKind::Custom`], by index; at most [`FontSet::MAX_STACKS`] are used.
    pub stacks: Vec<FontStack>,
    /// The language that picks the glyph forms of Han characters, such as `zh-CN`, `zh-TW`,
    /// `zh-HK`, `ja` or `ko`; `None` follows the user's languages.
    ///
    /// Set the interface language so that its text and glyph forms agree.
    pub cjk_language: Option<String>,
}

impl FontSet {
    /// The number of [`stacks`](Self::stacks) used; kinds past it draw as [`FontKind::Ui`].
    pub const MAX_STACKS: usize = 8;

    /// Adds `stack` and returns the kind that draws with it.
    ///
    /// The kind is the stack's index, so a set built in the same order gives the same kinds.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{FontKind, FontSet, FontStack};
    ///
    /// let mut fonts = FontSet::default();
    /// assert_eq!(fonts.add(FontStack::monospaced(Vec::new())), FontKind::Custom(0));
    /// assert_eq!(fonts.add(FontStack::proportional(Vec::new())), FontKind::Custom(1));
    /// ```
    pub fn add(&mut self, stack: FontStack) -> FontKind {
        self.stacks.push(stack);
        FontKind::Custom((self.stacks.len() - 1).min(usize::from(u8::MAX)) as u8)
    }
}
