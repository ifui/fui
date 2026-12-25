//! Design tokens.

use fui_render::Color;

use crate::motion::MotionEffects;

/// Design tokens.
///
/// New fields may be added: end struct literals with `..Theme::light()` or `..Theme::dark()`.
///
/// # Examples
///
/// ```
/// use fui::{Color, Theme};
///
/// let theme = Theme {
///     radius: 8.0,
///     ..Theme::light()
///         .with_accent(Color::hex(0x16a34a))
///         .with_font_size(15.0)
/// };
/// assert_eq!(theme.spacing, Theme::light().spacing);
/// assert!(!theme.is_dark());
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    /// Window background.
    pub background: Color,
    /// Body text.
    pub foreground: Color,
    /// Cards, inputs and other raised surfaces.
    pub surface: Color,
    /// Subtle fill: hover, groups, panels.
    pub muted: Color,
    /// Secondary text, placeholders.
    pub muted_foreground: Color,
    /// Dividers, card and input borders.
    pub border: Color,
    /// Hover border.
    pub border_strong: Color,
    /// Primary buttons, selection, caret.
    pub accent: Color,
    /// Hovered accent.
    pub accent_hover: Color,
    /// Pressed accent.
    pub accent_active: Color,
    /// Text on accent.
    pub accent_foreground: Color,
    /// The switch thumb when off (white by default). On, it uses [`Theme::accent_foreground`].
    pub switch_thumb_off: Color,
    /// Neutral buttons and badges.
    pub secondary: Color,
    /// Text on [`Theme::secondary`].
    pub secondary_foreground: Color,
    /// Destructive actions.
    pub danger: Color,
    /// Hovered danger.
    pub danger_hover: Color,
    /// Pressed danger.
    pub danger_active: Color,
    /// Text on danger.
    pub danger_foreground: Color,
    /// Success.
    pub success: Color,
    /// Text on success.
    pub success_foreground: Color,
    /// Warning.
    pub warning: Color,
    /// Text on warning.
    pub warning_foreground: Color,
    /// Focus ring.
    pub ring: Color,
    /// Shadow.
    pub shadow: Color,
    /// Dims the window under a dialog.
    pub scrim: Color,
    /// Tooltip background.
    pub tooltip: Color,
    /// Tooltip text.
    pub tooltip_foreground: Color,
    /// Selected text background.
    pub selection: Color,

    /// Body text, in logical pixels: 13 on macOS, as in its own interface, and 14 elsewhere.
    /// [`Theme::with_font_size`] sets the same size on every platform.
    pub font_size: f32,
    /// Notes.
    pub font_size_sm: f32,
    /// Headings.
    pub font_size_heading: f32,
    /// Titles.
    pub font_size_title: f32,
    /// The text size the font sizes and the control and row heights include, as a factor of the
    /// sizes at 1; see [`Theme::with_text_scale`]. The themes a window shows include the system's
    /// text size.
    pub text_scale: f32,

    /// Checkboxes, tags.
    pub radius_sm: f32,
    /// Buttons, inputs.
    pub radius: f32,
    /// Cards, panels.
    pub radius_lg: f32,
    /// Small controls.
    pub control_height_sm: f32,
    /// Buttons, inputs, selects and tab bars.
    pub control_height: f32,
    /// Large controls.
    pub control_height_lg: f32,
    /// Rows in menus, lists, tables, trees, sidebars and accordions.
    pub row_height: f32,
    /// Base unit of spacing.
    pub spacing: f32,
    /// Transition seconds; 0 disables all motion. Individual effects can be turned off with
    /// [`Theme::with_motion_effect`].
    pub motion: f32,
    /// Which built-in motion effects play when [`Theme::motion`] is not 0.
    pub motion_effects: MotionEffects,
    /// Disabled opacity (0–1).
    pub disabled_opacity: f32,
}

pub use color::BaseColor;
#[cfg(test)]
pub(crate) use color::contrast;
pub(crate) use color::readable;
pub(crate) use typography::TEXT_SCALES;

mod color;
mod metrics;
mod palette;
mod typography;

#[cfg(test)]
mod tests;
