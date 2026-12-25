//! 翻译目录的当前语言选择、语言列表与切换：按用户偏好协商并发布语言修订。

use super::*;

/// Index of the language that best matches `requested`, in its order of preference.
pub(super) fn choose(languages: &[Language], requested: &[impl AsRef<str>]) -> Option<usize> {
    let available: Vec<LanguageIdentifier> =
        languages.iter().map(|l| l.tag.parse().unwrap_or_default()).collect();
    let requested: Vec<LanguageIdentifier> =
        requested.iter().filter_map(|tag| tag.as_ref().parse().ok()).collect();
    let chosen = negotiate_languages(&requested, &available, None, NegotiationStrategy::Lookup);
    let chosen = chosen.first()?;
    available.iter().position(|id| &id == chosen)
}

/// Returns the current language's tag, or `None` before [`Translations::install`].
///
/// # Examples
///
/// ```
/// use fui::i18n::Translations;
///
/// Translations::new().add("en-US", "save = Save").install();
/// assert_eq!(fui::i18n::language().as_deref(), Some("en-US"));
/// ```
pub fn language() -> Option<String> {
    let catalog = CATALOG.read().unwrap_or_else(PoisonError::into_inner);
    let languages = &catalog.as_ref()?.languages;
    let current = languages.get(CURRENT.load(Ordering::Relaxed))?;
    Some(current.tag.clone())
}

/// Returns the tags of the installed languages, the source language first: the choices for a
/// language setting.
pub fn languages() -> Vec<String> {
    let catalog = CATALOG.read().unwrap_or_else(PoisonError::into_inner);
    let languages = catalog.as_ref().map(|c| c.languages.as_slice()).unwrap_or_default();
    languages.iter().map(|l| l.tag.clone()).collect()
}

/// Switches to the installed language that best matches `tag`, and returns whether one did.
/// Prefer [`Ui::set_language`](crate::Ui::set_language) inside an app, which also switches
/// the framework's text and redraws every window.
pub fn set_language(tag: &str) -> bool {
    let catalog = CATALOG.read().unwrap_or_else(PoisonError::into_inner);
    let Some(catalog) = catalog.as_ref() else {
        return false;
    };
    let Some(index) = choose(&catalog.languages, &[tag]) else {
        return false;
    };
    if CURRENT.swap(index, Ordering::Relaxed) != index {
        REVISION.fetch_add(1, Ordering::Release);
    }
    true
}

/// The framework's text for the current language, if translations are installed and changed
/// since `seen`.
pub(crate) fn locale_since(seen: &mut u64) -> Option<Locale> {
    let revision = REVISION.load(Ordering::Acquire);
    if revision == *seen {
        return None;
    }
    *seen = revision;
    current_locale()
}

/// The framework's text for the current language.
pub(crate) fn current_locale() -> Option<Locale> {
    let catalog = CATALOG.read().unwrap_or_else(PoisonError::into_inner);
    let language = catalog.as_ref()?.languages.get(CURRENT.load(Ordering::Relaxed))?;
    let locale = language.locale.or_else(|| Locale::for_language(&language.tag));
    Some(locale.unwrap_or_default())
}
