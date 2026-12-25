//! 颜色明度、WCAG 对比度与灰度基底色族。

use fui_render::Color;

/// Rec. 709 luminance (0–1).
pub(super) fn luminance(c: Color) -> f32 {
    0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
}

/// WCAG contrast ratio of two opaque colors, from 1 to 21.
pub(crate) fn contrast(a: Color, b: Color) -> f32 {
    let linear = |v: f32| match v <= 0.04045 {
        true => v / 12.92,
        false => ((v + 0.055) / 1.055).powf(2.4),
    };
    let relative = |c: Color| 0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b);
    let (a, b) = (relative(a), relative(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `text`, moved toward `foreground` until it reads on `background` at the 4.5:1 contrast WCAG
/// asks of body text.
pub(crate) fn readable(text: Color, background: Color, foreground: Color) -> Color {
    (0..=10)
        .map(|step| text.mix(foreground, step as f32 / 10.0))
        .find(|&c| contrast(c, background) >= 4.5)
        .unwrap_or(foreground)
}

/// A family of grays for [`Theme::with_base_color`], after Tailwind's. The default themes are
/// [`Zinc`](BaseColor::Zinc).
///
/// # Examples
///
/// ```
/// use fui::{BaseColor, Color, Theme};
///
/// let warm = Color::hex(0xea580c);
/// let light = Theme::light().with_base_color(BaseColor::Stone).with_accent(warm);
/// let dark = Theme::dark().with_base_color(BaseColor::Stone).with_accent(warm);
/// assert!(dark.is_dark() && !light.is_dark());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum BaseColor {
    /// Pure gray.
    Neutral,
    /// Gray with a hint of warmth.
    Stone,
    /// Gray with a hint of blue, the default.
    #[default]
    Zinc,
    /// Gray with a little more blue.
    Gray,
    /// Blue-gray.
    Slate,
}

impl BaseColor {
    /// Light theme: foreground, muted, muted foreground, border, strong border, secondary, and
    /// the lightest gray. The steps between Tailwind's are those the zinc themes use.
    pub(super) fn light(self) -> [u32; 7] {
        match self {
            BaseColor::Neutral => [
                0x171717, 0xf5f5f5, 0x737373, 0xe5e5e5, 0xc5c5c5, 0xeaeaea, 0xfafafa,
            ],
            BaseColor::Stone => [
                0x1c1917, 0xf5f5f4, 0x78716c, 0xe7e5e4, 0xc8c4c2, 0xebeae9, 0xfafaf9,
            ],
            BaseColor::Zinc => [
                0x18181b, 0xf4f4f5, 0x71717a, 0xe4e4e7, 0xc4c4cc, 0xe9e9eb, 0xfafafa,
            ],
            BaseColor::Gray => [
                0x111827, 0xf3f4f6, 0x6b7280, 0xe5e7eb, 0xc1c6ce, 0xe9ebee, 0xf9fafb,
            ],
            BaseColor::Slate => [
                0x0f172a, 0xf1f5f9, 0x64748b, 0xe2e8f0, 0xbbc6d5, 0xe7ecf3, 0xf8fafc,
            ],
        }
    }

    /// Dark theme: background, foreground, surface, muted, muted foreground, border, strong
    /// border and secondary.
    pub(super) fn dark(self) -> [u32; 8] {
        match self {
            BaseColor::Neutral => [
                0x171717, 0xf5f5f5, 0x1e1e1e, 0x262626, 0xa3a3a3, 0x2e2e2e, 0x474747, 0x333333,
            ],
            BaseColor::Stone => [
                0x1c1917, 0xf5f5f4, 0x221f1d, 0x292524, 0xa8a29e, 0x312d2b, 0x4b4743, 0x363230,
            ],
            BaseColor::Zinc => [
                0x18181b, 0xf4f4f5, 0x1f1f23, 0x27272a, 0xa1a1aa, 0x2e2e33, 0x46464e, 0x333337,
            ],
            BaseColor::Gray => [
                0x111827, 0xf3f4f6, 0x18202f, 0x1f2937, 0x9ca3af, 0x26303f, 0x3e4858, 0x2b3544,
            ],
            BaseColor::Slate => [
                0x0f172a, 0xf1f5f9, 0x162032, 0x1e293b, 0x94a3b8, 0x243043, 0x3a485c, 0x283548,
            ],
        }
    }
}
