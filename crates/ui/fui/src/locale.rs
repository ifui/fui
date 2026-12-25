//! Built-in text of the framework.

/// The framework's own text, such as alert buttons and the touch edit menu.
///
/// Start from a built-in locale ([`Locale::en`], the default, [`Locale::zh_cn`],
/// [`Locale::zh_tw`], [`Locale::ja`], [`Locale::ko`]), one chosen by language
/// ([`Locale::for_language`], [`Locale::system`]), and set it with
/// [`Options::locale`](crate::Options::locale) or [`Ui::set_locale`](crate::Ui::set_locale).
/// Application text is not translated.
///
/// # Examples
///
/// ```
/// use fui::{Locale, Options};
///
/// let mut locale = Locale::zh_cn();
/// locale.ok = "好";
/// let options = Options::new("笔记").locale(locale);
/// assert_eq!(options.locale.cancel, "取消");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Locale {
    /// Alert dialog confirm button.
    pub ok: &'static str,
    /// Alert dialog cancel button.
    pub cancel: &'static str,
    /// Edit menu: cut.
    pub cut: &'static str,
    /// Edit menu: copy.
    pub copy: &'static str,
    /// Edit menu: paste.
    pub paste: &'static str,
    /// Edit menu: select all.
    pub select_all: &'static str,
    /// Number input step-down button.
    pub decrease: &'static str,
    /// Number input step-up button.
    pub increase: &'static str,
    /// Text input clear button.
    pub clear: &'static str,
    /// Toast close button.
    pub close: &'static str,
    /// Password input: the button that shows the password.
    pub show_password: &'static str,
    /// Password input: the button that hides it again.
    pub hide_password: &'static str,
    /// Combobox search placeholder.
    pub search: &'static str,
    /// Combobox without matches.
    pub no_results: &'static str,
    /// Combobox: the row that creates the typed text as a new option, with `{text}`.
    pub create: &'static str,
    /// Month names, January first.
    pub months: [&'static str; 12],
    /// Short weekday names, Monday first.
    pub weekdays: [&'static str; 7],
    /// Calendar heading with `{month}` and `{year}`.
    pub month_heading: &'static str,
    /// Whether calendar weeks start on Sunday, not Monday.
    pub week_starts_on_sunday: bool,
    /// Calendar previous-month button.
    pub previous_month: &'static str,
    /// Calendar next-month button.
    pub next_month: &'static str,
    /// Whether a time input counts to 12 with a morning and afternoon, not to 24.
    pub twelve_hour_clock: bool,
    /// Whether the morning or afternoon comes before the time, not after it.
    pub day_period_first: bool,
    /// Morning on the 12-hour clock.
    pub am: &'static str,
    /// Afternoon on the 12-hour clock.
    pub pm: &'static str,
    /// Name of a time input's hours.
    pub hour: &'static str,
    /// Name of a time input's minutes.
    pub minute: &'static str,
    /// Name of a time input's choice between morning and afternoon.
    pub day_period: &'static str,
    /// Pagination: the group's name.
    pub pagination: &'static str,
    /// Pagination: the previous page button.
    pub previous_page: &'static str,
    /// Pagination: the next page button.
    pub next_page: &'static str,
    /// Pagination: a page button's name, with `{page}`.
    pub page: &'static str,
    /// Pagination: the current page's button name, with `{page}`.
    pub current_page: &'static str,
    /// Breadcrumb: the path's name.
    pub breadcrumb: &'static str,
    /// Steps: the list's name.
    pub steps: &'static str,
    /// Steps: a step that is done, with `{step}` for its name.
    pub step_done: &'static str,
    /// Steps: a step that failed, with `{step}` for its name.
    pub step_failed: &'static str,
    /// Empty date picker placeholder.
    pub pick_date: &'static str,
    /// Empty date range picker placeholder.
    pub pick_date_range: &'static str,
    /// The low thumb of a range slider.
    pub minimum: &'static str,
    /// The high thumb of a range slider.
    pub maximum: &'static str,
    /// Color picker: the saturation and brightness area.
    pub saturation_brightness: &'static str,
    /// Color picker: the hue bar.
    pub hue: &'static str,
    /// Color picker: the opacity bar.
    pub opacity: &'static str,
    /// File dialog title for opening files, where the system gives none (Linux).
    pub open_file: &'static str,
    /// File dialog title for choosing a folder, where the system gives none (Linux).
    pub open_folder: &'static str,
    /// File dialog title for saving, where the system gives none (Linux).
    pub save_file: &'static str,
}

mod languages;

impl Locale {
    /// Returns the built-in locale for a language tag such as `"en-US"`, `"zh-Hans-CN"` or
    /// `"ja"`, or `None` when there is none for that language. Chinese tags with `Hant`, `TW`,
    /// `HK` or `MO` get Traditional Chinese; other Chinese tags get Simplified Chinese.
    ///
    /// Case is ignored, and `_` separates as `-` does, so `"zh_TW.UTF-8"` also works.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Locale;
    ///
    /// assert_eq!(Locale::for_language("zh-Hant-HK"), Some(Locale::zh_tw()));
    /// assert_eq!(Locale::for_language("ko-KR"), Some(Locale::ko()));
    /// assert_eq!(Locale::for_language("fr-FR"), None);
    /// ```
    pub fn for_language(tag: &str) -> Option<Locale> {
        // The tag itself, without a POSIX encoding (`.UTF-8`) or modifier (`@euro`).
        let tag = tag.split(['.', '@']).next().unwrap_or_default();
        let mut parts = tag.split(['-', '_']).map(str::to_ascii_lowercase);
        let language = parts.next()?;
        match language.as_str() {
            "en" => Some(Locale::en()),
            "ja" => Some(Locale::ja()),
            "ko" => Some(Locale::ko()),
            "zh" => {
                let mut traditional = false;
                for part in parts {
                    match part.as_str() {
                        "hans" => return Some(Locale::zh_cn()),
                        "hant" | "tw" | "hk" | "mo" => traditional = true,
                        _ => {}
                    }
                }
                Some(if traditional {
                    Locale::zh_tw()
                } else {
                    Locale::zh_cn()
                })
            }
            _ => None,
        }
    }

    /// Returns the built-in locale for the first of the system's
    /// [preferred languages](crate::preferred_languages) that has one, or English.
    ///
    /// Use it when the application's own text also follows the system language. An application
    /// written in one language should pass that language's locale instead, so that its dialogs
    /// do not mix two languages.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Locale, Options};
    ///
    /// let options = Options::new("Notes").locale(Locale::system());
    /// ```
    pub fn system() -> Locale {
        preferred_languages()
            .iter()
            .find_map(|tag| Locale::for_language(tag))
            .unwrap_or_default()
    }
}
/// Returns the languages the user prefers, most preferred first, as tags such as `"en-US"` or
/// `"zh-Hans-CN"`. Empty when the system does not say.
///
/// Read from the system's language settings on the desktop and phones, and from the browser on
/// the web. Use it to choose the application's own translations;
/// [`Locale::for_language`] chooses the framework's.
///
/// # Examples
///
/// ```
/// let chinese = fui::preferred_languages().first().is_some_and(|tag| tag.starts_with("zh"));
/// let title = if chinese { "笔记" } else { "Notes" };
/// ```
pub fn preferred_languages() -> Vec<String> {
    sys_locale::get_locales().collect()
}

impl Default for Locale {
    fn default() -> Locale {
        Locale::en()
    }
}
