//! 交互状态外观差量及其颜色、渐变、阴影和边框的插值。

use fui_render::{Color, Corners, GradientShape};

use super::paint::{pack, unpack};
use super::{BorderStyle, BoxShadow, Gradient, Style};

/// Appearance fields an interaction state changes from the base style.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Look {
    background: Option<Option<Color>>,
    gradient: Option<Option<Gradient>>,
    border: Option<Option<(f32, Color)>>,
    border_style: Option<BorderStyle>,
    radius: Option<Corners>,
    shadow: Option<Option<BoxShadow>>,
    ring: Option<Option<(f32, Color)>>,
    opacity: Option<f32>,
}

impl Look {
    pub(crate) fn diff(base: &Style, changed: &Style) -> Look {
        let shadow = changed.outer_shadow();
        Look {
            background: (changed.background != base.background).then_some(changed.background),
            gradient: (changed.gradient != base.gradient).then_some(changed.gradient),
            border: (changed.border != base.border).then_some(changed.border),
            border_style: (changed.border_style != base.border_style)
                .then_some(changed.border_style),
            radius: (changed.radius != base.radius).then_some(changed.radius),
            shadow: (shadow != base.outer_shadow()).then_some(shadow),
            ring: (changed.ring != base.ring).then_some(changed.ring),
            opacity: (changed.opacity != base.opacity).then_some(changed.opacity),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        *self == Look::default()
    }

    /// Blends from `base` to this look at `t` (0–1).
    pub(crate) fn blend(&self, base: Style, t: f32) -> Style {
        if t <= 0.0 {
            return base;
        }
        let mut style = base;
        if let Some(to) = self.background {
            style.background = blend_color(base.background, to, t);
        }
        if let Some(to) = self.gradient {
            style.gradient = blend_gradient(base.gradient, to, t);
        }
        if let Some(to) = self.border {
            style.border = blend_line(base.border, to, t);
        }
        if let Some(to) = self.border_style.filter(|_| t >= 0.5) {
            style.border_style = to;
        }
        if let Some(to) = self.radius {
            let from = base.radius.to_array();
            let to = to.to_array();
            style.radius = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t).into();
        }
        if let Some(to) = self.shadow {
            if let Some(shadow) = blend_shadow(base.outer_shadow(), to, t) {
                style = style.box_shadow(shadow);
            } else {
                style.shadow = None;
            }
        }
        if let Some(to) = self.ring {
            style.ring = blend_line(base.ring, to, t);
        }
        if let Some(to) = self.opacity {
            style.opacity = base.opacity + (to - base.opacity) * t;
        }
        style
    }
}

/// A missing color is the other one, fully transparent.
fn blend_color(from: Option<Color>, to: Option<Color>, t: f32) -> Option<Color> {
    match (from, to) {
        (None, None) => None,
        (Some(a), Some(b)) => Some(a.mix(b, t)),
        (None, Some(b)) => Some(b.alpha(b.a * t)),
        (Some(a), None) => Some(a.alpha(a.a * (1.0 - t))),
    }
}

fn blend_line(
    from: Option<(f32, Color)>,
    to: Option<(f32, Color)>,
    t: f32,
) -> Option<(f32, Color)> {
    let (a, _) = from.or(to)?;
    let b = to.map_or(a, |(w, _)| w);
    let color = blend_color(from.map(|(_, c)| c), to.map(|(_, c)| c), t)?;
    Some((a + (b - a) * t, color))
}

/// A missing end takes the other's layout with transparent colors. Ends of different shapes
/// switch halfway, and the end is reached exactly.
fn blend_gradient(from: Option<Gradient>, to: Option<Gradient>, t: f32) -> Option<Gradient> {
    if t >= 1.0 {
        return to;
    }
    let clear = |mut g: Gradient| {
        g.colors = g.colors.map(|c| c & 0xff_ffff);
        g
    };
    let (a, b) = match (from, to) {
        (None, None) => return None,
        (Some(a), Some(b)) => (a, b),
        (None, Some(b)) => (clear(b), b),
        (Some(a), None) => (a, clear(a)),
    };
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    let shape = match (a.shape, b.shape) {
        (GradientShape::Linear(x), GradientShape::Linear(y)) => GradientShape::Linear(lerp(x, y)),
        (GradientShape::Radial, GradientShape::Radial) => GradientShape::Radial,
        _ => return Some(if t < 0.5 { a } else { b }),
    };
    let (a, b) = (a.with_middle(), b.with_middle());
    let mut blended = a;
    blended.shape = shape;
    for i in 0..3 {
        blended.colors[i] = pack(unpack(a.colors[i]).mix(unpack(b.colors[i]), t));
        blended.at[i] = lerp(a.at[i] as f32, b.at[i] as f32).round() as u16;
    }
    Some(blended)
}

/// A missing end takes the other's geometry with a transparent color.
fn blend_shadow(from: Option<BoxShadow>, to: Option<BoxShadow>, t: f32) -> Option<BoxShadow> {
    if t >= 1.0 {
        return to;
    }
    let (a, b) = match (from, to) {
        (Some(a), Some(b)) => (a, b),
        _ => {
            let mut shadow = from.or(to)?;
            shadow.color.a *= if from.is_some() { 1.0 - t } else { t };
            return Some(shadow);
        }
    };
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    Some(BoxShadow {
        blur: lerp(a.blur, b.blur),
        offset: (lerp(a.offset.0, b.offset.0), lerp(a.offset.1, b.offset.1)),
        spread: lerp(a.spread, b.spread),
        color: a.color.mix(b.color, t),
    })
}
