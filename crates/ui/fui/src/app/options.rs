//! 窗口选项、外观模式与文字缩放比例。

use fui_render::FontSet;

use crate::action::Keymap;
use crate::locale::Locale;
use crate::theme::Theme;
use crate::ui::Bitmap;
use crate::window::Window;

/// Light, dark or system appearance.
///
/// # Examples
///
/// ```
/// use fui::{Appearance, Options};
///
/// let options = Options::new("Reader").appearance(Appearance::Light);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Appearance {
    /// System.
    #[default]
    System,
    /// Light.
    Light,
    /// Dark.
    Dark,
}

/// The text size: the system's, or a fixed scale.
///
/// The system's is Windows' text size, GNOME's text scaling factor on Wayland, Android's font size
/// and the text size of iOS. Elsewhere it is 1: macOS has no such setting, and on X11 and the web
/// it is part of the display scale. A window scales its themes' text by it with
/// [`Theme::with_text_scale`], so built-in widgets follow it.
///
/// # Examples
///
/// ```
/// use fui::{Options, TextScale};
///
/// // Text at the platform's sizes, whatever the system's setting.
/// let options = Options::new("Kiosk").text_scale(TextScale::Fixed(1.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum TextScale {
    /// The system's.
    #[default]
    System,
    /// A scale from 0.5 to 3; 1 gives the platform's sizes.
    Fixed(f32),
}

/// Window options. Fields may be added: use the methods or `..Options::default()`.
///
/// # Examples
///
/// ```
/// use fui::{Appearance, Color, FontSpec, Options, Theme};
///
/// let accent = Color::hex(0x16a34a);
/// let options = Options::new("Notes")
///     .size(960, 640)
///     .min_size(480, 320)
///     .appearance(Appearance::Dark)
///     .themes(
///         Theme::light().with_accent(accent),
///         Theme::dark().with_accent(accent),
///     )
///     .font(FontSpec::Name("Menlo".into()));
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// Window title.
    pub title: String,
    /// Content size in logical pixels.
    pub size: (f32, f32),
    /// Position in logical pixels, `None` for the system default.
    pub position: Option<(f32, f32)>,
    /// Open in the middle of the screen, or of the parent. See [`Options::centered`].
    pub centered: bool,
    /// Minimum content size in logical pixels.
    pub min_size: Option<(f32, f32)>,
    /// Maximum content size in logical pixels.
    pub max_size: Option<(f32, f32)>,
    /// User resizable.
    pub resizable: bool,
    /// Start in full screen.
    pub fullscreen: bool,
    /// Open maximized. See [`Options::maximized`].
    pub maximized: bool,
    /// Keep above other windows. See [`Options::always_on_top`].
    pub always_on_top: bool,
    /// The system's title bar and border. See [`Options::decorations`].
    pub decorations: bool,
    /// Show what is behind the window where nothing is drawn. See [`Options::transparent`].
    pub transparent: bool,
    /// Let the pointer through to what is behind. See [`Options::click_through`].
    pub click_through: bool,
    /// Take the keyboard focus when opening. See [`Options::focused`].
    pub focused: bool,
    /// Show the window when it opens. See [`Options::visible`].
    pub visible: bool,
    /// Leave the window out of the taskbar. See [`Options::skip_taskbar`].
    pub skip_taskbar: bool,
    /// The window it stays over and closes with. See [`Options::parent`].
    pub parent: Option<Window>,
    /// Extend the content into the title bar. See [`Options::integrated_title_bar`].
    pub integrated_title_bar: bool,
    /// Title bar and taskbar icon (Windows, Linux). macOS uses the app bundle's.
    pub icon: Option<Bitmap>,
    /// The application's identity to the desktop, shared by all windows. See [`Options::app_id`].
    pub app_id: Option<String>,
    /// Appearance.
    pub appearance: Appearance,
    /// Text size. See [`TextScale`].
    pub text_scale: TextScale,
    /// Light and dark themes.
    pub themes: (Theme, Theme),
    /// The fonts and their weights; what is left empty uses the platform's.
    pub fonts: FontSet,
    /// Key bindings, shared by all windows. Only the main window's are used.
    pub keymap: Keymap,
    /// Built-in text, such as alert dialog buttons.
    pub locale: Locale,
    /// Interface zoom factor (1.0 for none), shared by all windows. See [`Options::zoom`].
    pub zoom: f32,
    /// `id` of the page's `<canvas>` to draw into (web only). See [`Options::canvas`].
    #[cfg(target_arch = "wasm32")]
    pub canvas: Option<String>,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            title: "FUI".into(),
            size: (800.0, 600.0),
            position: None,
            centered: false,
            min_size: None,
            max_size: None,
            resizable: true,
            fullscreen: false,
            maximized: false,
            always_on_top: false,
            decorations: true,
            transparent: false,
            click_through: false,
            focused: true,
            visible: true,
            skip_taskbar: false,
            parent: None,
            integrated_title_bar: false,
            icon: None,
            app_id: None,
            appearance: Appearance::System,
            text_scale: TextScale::System,
            themes: (Theme::light(), Theme::dark()),
            fonts: FontSet::default(),
            keymap: Keymap::new(),
            locale: Locale::en(),
            zoom: 1.0,
            #[cfg(target_arch = "wasm32")]
            canvas: None,
        }
    }
}

impl Options {
    /// Creates default options with `title`.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Options;
    ///
    /// let options = Options::new("Notes");
    /// assert_eq!(options.title, "Notes");
    /// ```
    pub fn new(title: impl Into<String>) -> Options {
        Options {
            title: title.into(),
            ..Options::default()
        }
    }
}
