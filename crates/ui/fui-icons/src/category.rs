//! 图标分类与展示名。

/// A group of related icons.
///
/// # Examples
///
/// ```
/// use fui_icons::{Category, IconName};
///
/// let arrows = IconName::ALL.iter().filter(|icon| icon.category() == Category::Arrows);
/// assert!(arrows.count() > 10);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Category {
    /// Arrows, chevrons and directions.
    Arrows,
    /// Common commands: add, close, copy, edit, search, settings.
    Actions,
    /// Status and feedback: success, information, warning, error.
    Status,
    /// Files and folders.
    Files,
    /// Text and formatting.
    Text,
    /// Layout, panels and windows.
    Layout,
    /// Images, audio and video.
    Media,
    /// Messages, mail and notifications.
    Communication,
    /// Devices, hardware and connectivity.
    Devices,
    /// Code, version control and development tools.
    Development,
    /// People, accounts and security.
    Account,
    /// Maps, places and navigation.
    Places,
    /// Shopping and payment.
    Commerce,
    /// Time and dates.
    Time,
    /// Weather and nature.
    Nature,
    /// Drawing and design tools.
    Design,
    /// Shapes and symbols.
    Symbols,
}

impl Category {
    /// All categories, in display order.
    pub const ALL: &'static [Category] = &[
        Category::Arrows,
        Category::Actions,
        Category::Status,
        Category::Files,
        Category::Text,
        Category::Layout,
        Category::Media,
        Category::Communication,
        Category::Devices,
        Category::Development,
        Category::Account,
        Category::Places,
        Category::Commerce,
        Category::Time,
        Category::Nature,
        Category::Design,
        Category::Symbols,
    ];

    /// The category's name in English, for display.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_icons::Category;
    ///
    /// assert_eq!(Category::Files.name(), "Files and folders");
    /// ```
    pub const fn name(self) -> &'static str {
        match self {
            Category::Arrows => "Arrows",
            Category::Actions => "Actions",
            Category::Status => "Status",
            Category::Files => "Files and folders",
            Category::Text => "Text and formatting",
            Category::Layout => "Layout",
            Category::Media => "Media",
            Category::Communication => "Communication",
            Category::Devices => "Devices",
            Category::Development => "Development",
            Category::Account => "Account and security",
            Category::Places => "Places",
            Category::Commerce => "Commerce",
            Category::Time => "Time",
            Category::Nature => "Weather and nature",
            Category::Design => "Design",
            Category::Symbols => "Shapes and symbols",
        }
    }
}
