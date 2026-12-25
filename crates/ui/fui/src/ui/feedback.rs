//! Badges, alerts, spinners, keys and empty states.

mod alert;
mod badge;
mod empty;
mod kbd;
mod spinner;

pub use alert::Alert;
pub use badge::Badge;
pub use empty::Empty;
pub use kbd::Kbd;
pub use spinner::Spinner;

use std::fmt::Display;
use std::ops::Range;

use fui_render::Color;

use super::{Element, IconName, IconSource, Kind, Response, Ui, Widget};
use crate::element::Content;
use crate::id::Id;
use crate::input::KeySet;
use crate::style::{Align, Style};
use crate::theme::Theme;

/// The color of a [`Badge`] or [`Alert`].
///
/// # Examples
///
/// ```
/// # use fui::Tone;
/// # let failed = true;
/// # fui::doctest::show(move |ui| {
/// let tone = if failed { Tone::Danger } else { Tone::Success };
/// ui.badge(if failed { "Failed" } else { "Passed" }).tone(tone);
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    /// Neutral.
    #[default]
    Neutral,
    /// The accent color.
    Accent,
    /// Success.
    Success,
    /// A warning.
    Warning,
    /// An error or a destructive state.
    Danger,
}

impl Tone {
    /// (tinted background, text color). The text is darkened or lightened as needed to stay
    /// readable on the tint.
    pub(super) fn colors(self, t: &Theme) -> (Color, Color) {
        let (color, strength) = match self {
            Tone::Neutral => return (t.muted, t.foreground),
            Tone::Accent => (t.accent, 0.14),
            Tone::Success => (t.success, 0.14),
            Tone::Warning => (t.warning, 0.16),
            Tone::Danger => (t.danger, 0.14),
        };
        let tint = t.background.mix(color.alpha(1.0), strength).alpha(1.0);
        let text = crate::theme::readable(color, tint, t.foreground);
        (color.alpha(strength), text)
    }

    pub(super) fn icon(self) -> IconName {
        match self {
            Tone::Neutral | Tone::Accent => IconName::Info,
            Tone::Success => IconName::Success,
            Tone::Warning => IconName::Warning,
            Tone::Danger => IconName::Error,
        }
    }
}

macro_rules! tones {
    ($ty:ident, $example:literal) => {
        impl Element<'_, '_, $ty> {
            /// The color.
            ///
            /// # Examples
            ///
            /// ```
            /// # use fui::Tone;
            /// # fui::doctest::show(move |ui| {
            #[doc = concat!($example, ".tone(Tone::Warning);")]
            /// # });
            /// ```
            pub fn tone(self, tone: Tone) -> Self {
                self.with(|w| w.tone = tone)
            }

            /// The accent color.
            ///
            /// # Examples
            ///
            /// ```
            /// # fui::doctest::show(move |ui| {
            #[doc = concat!($example, ".primary();")]
            /// # });
            /// ```
            pub fn primary(self) -> Self {
                self.tone(Tone::Accent)
            }

            /// The success color.
            ///
            /// # Examples
            ///
            /// ```
            /// # fui::doctest::show(move |ui| {
            #[doc = concat!($example, ".success();")]
            /// # });
            /// ```
            pub fn success(self) -> Self {
                self.tone(Tone::Success)
            }

            /// The warning color.
            ///
            /// # Examples
            ///
            /// ```
            /// # fui::doctest::show(move |ui| {
            #[doc = concat!($example, ".warning();")]
            /// # });
            /// ```
            pub fn warning(self) -> Self {
                self.tone(Tone::Warning)
            }

            /// The danger color.
            ///
            /// # Examples
            ///
            /// ```
            /// # fui::doctest::show(move |ui| {
            #[doc = concat!($example, ".danger();")]
            /// # });
            /// ```
            pub fn danger(self) -> Self {
                self.tone(Tone::Danger)
            }

            /// Shows the icon `icon` before the text.
            ///
            /// # Examples
            ///
            /// ```
            /// # use fui::IconName;
            /// # fui::doctest::show(move |ui| {
            #[doc = concat!($example, ".icon(IconName::Star);")]
            /// # });
            /// ```
            pub fn icon(self, icon: impl Into<IconSource>) -> Self {
                self.with(|w| w.icon = Some(icon.into()))
            }
        }
    };
}

tones!(Badge, "ui.badge(\"Beta\")");

tones!(Alert, "ui.alert(\"Saved\")");

#[cfg(test)]
mod tests;
