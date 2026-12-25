//! 可复用绘制样式类型：阴影、渐变与边框线型。

use fui_render::{Color, ColorStop, Corners, GradientShape, Rect};

use super::Length;

/// A shadow, in logical pixels.
///
/// # Examples
///
/// ```
/// # use fui::{Shadow, Style};
/// # fui::doctest::show(move |ui| {
/// let color = ui.theme().shadow;
/// let panel = Style::column().p(12).shadow(12, 4, color);
/// let shadow = Shadow {
///     blur: 12.0,
///     offset: 4.0,
///     color,
/// };
/// assert_eq!(panel.shadow, Some(shadow));
/// ui.container(panel).children(|ui| {
///     ui.text("A raised panel");
/// });
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    /// Distance over which the shadow fades at its edge.
    pub blur: f32,
    /// Downward offset.
    pub offset: f32,
    /// Color.
    pub color: Color,
}

/// A single outer box shadow, with lengths in logical pixels.
///
/// # Examples
///
/// ```
/// # use fui::BoxShadow;
/// # fui::doctest::show(move |ui| {
/// let shadow = BoxShadow::new(12, ui.theme().shadow).offset(6, 2).spread(-2);
/// ui.column().size(160, 80).bg_surface().rounded_md().box_shadow(shadow);
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoxShadow {
    pub(crate) blur: f32,
    pub(crate) offset: (f32, f32),
    pub(crate) spread: f32,
    pub(crate) color: Color,
}

impl BoxShadow {
    /// Returns a shadow with `blur` and `color`, centered on the box without spread.
    /// With zero blur the edge is sharp. A negative blur or a non-finite length draws nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{BoxShadow, Color, Style};
    ///
    /// let raised = Style::column().box_shadow(BoxShadow::new(12, Color::hex(0).alpha(0.15)));
    /// ```
    pub fn new(blur: impl Length, color: Color) -> Self {
        Self {
            blur: blur.px(),
            offset: (0.0, 0.0),
            spread: 0.0,
            color,
        }
    }

    /// Moves the shadow by `x` to the right and `y` down, without moving the box.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{BoxShadow, Color};
    /// let shadow = BoxShadow::new(8, Color::hex(0).alpha(0.15)).offset(-4, 2);
    /// ```
    pub fn offset(mut self, x: impl Length, y: impl Length) -> Self {
        self.offset = (x.px(), y.px());
        self
    }

    /// Expands the shape that casts the shadow by `distance` on each side, before blurring it.
    /// A negative value shrinks it; if either side reaches zero, the shadow stops drawing.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{BoxShadow, Color};
    /// let tight = BoxShadow::new(12, Color::hex(0).alpha(0.15)).spread(-4);
    /// ```
    pub fn spread(mut self, distance: impl Length) -> Self {
        self.spread = distance.px();
        self
    }

    /// The box casting the shadow, after spread and offset and before blur.
    pub(crate) fn caster(self, rect: Rect) -> Option<Rect> {
        let mut caster = rect.inset(-self.spread, -self.spread);
        caster.x += self.offset.0;
        caster.y += self.offset.1;
        let edges = [
            caster.x - self.blur,
            caster.y - self.blur,
            caster.right() + self.blur,
            caster.bottom() + self.blur,
        ];
        (caster.w > 0.0 && caster.h > 0.0 && edges.into_iter().all(f32::is_finite))
            .then_some(caster)
    }

    /// The caster's radii, leaving sharp corners sharp when the shadow expands.
    pub(crate) fn caster_radii(self, rect: Rect, radii: Corners) -> Corners {
        if self.spread == 0.0 {
            return radii;
        }
        let limit = rect.w.min(rect.h) / 2.0;
        radii.map(|r| {
            let r = r.min(limit).max(0.0);
            // For small corners taper the growth to zero, as CSS box shadows do.
            let added = if r < self.spread {
                let q = r / self.spread - 1.0;
                self.spread * (1.0 + q * q * q)
            } else {
                self.spread
            };
            (r + added).max(0.0)
        })
    }
}

/// A background gradient: from one color through an optional middle one to another, laid out
/// over the box; see [`Style::bg_gradient`].
///
/// Colors blend with premultiplied alpha, so a transparent end fades its neighbor without turning
/// gray. It is kept small, as every node's style holds one: colors at 8 bits per channel, as they
/// are drawn, and positions from 0 to 1. For more stops, draw with
/// [`Painter::fill_gradient`](crate::Painter::fill_gradient).
///
/// # Examples
///
/// ```
/// use fui::{Color, Gradient};
///
/// // Left to right, reaching white early.
/// let blue = Color::hex(0x2563eb);
/// let fade = Gradient::linear(90.0, blue, blue.alpha(0.0)).via(Color::hex(0xffffff)).via_at(0.3);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gradient {
    pub(crate) shape: GradientShape,
    /// The first, middle and last colors, as `0xAARRGGBB`.
    pub(crate) colors: [u32; 3],
    /// Where they are, in 1/65535 of the way.
    pub(crate) at: [u16; 3],
    /// Whether it has a middle color.
    pub(crate) via: bool,
}

impl Gradient {
    /// From `from` to `to` along a line at `angle` degrees, clockwise from pointing up: 90 runs
    /// left to right, 180 top to bottom.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Color, Gradient};
    ///
    /// let shade = Gradient::linear(180.0, Color::hex(0xffffff), Color::hex(0xf4f4f5));
    /// ```
    pub fn linear(angle: f32, from: Color, to: Color) -> Gradient {
        Gradient::new(GradientShape::Linear(angle), from, to)
    }

    /// From `from` at the center to `to` at the corners.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Color, Gradient};
    ///
    /// let blue = Color::hex(0x2563eb);
    /// let glow = Gradient::radial(blue.alpha(0.3), blue.alpha(0.0));
    /// ```
    pub fn radial(from: Color, to: Color) -> Gradient {
        Gradient::new(GradientShape::Radial, from, to)
    }

    fn new(shape: GradientShape, from: Color, to: Color) -> Gradient {
        Gradient {
            shape,
            colors: [pack(from), pack(from), pack(to)],
            at: [0, u16::MAX / 2, u16::MAX],
            via: false,
        }
    }

    /// Passes through `color`, halfway unless [`via_at`](Self::via_at) says where.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Color, Gradient};
    ///
    /// let black = Color::hex(0x000000);
    /// let band = Gradient::linear(90.0, black, black).via(Color::hex(0xffffff));
    /// ```
    pub fn via(mut self, color: Color) -> Gradient {
        (self.colors[1], self.via) = (pack(color), true);
        self
    }

    /// Starts the first color at `at`, from 0 to 1, keeping it before.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Color, Gradient};
    ///
    /// // Solid for the first fifth.
    /// let fade = Gradient::linear(90.0, Color::hex(0x2563eb), Color::hex(0xffffff)).from_at(0.2);
    /// ```
    pub fn from_at(mut self, at: f32) -> Gradient {
        self.at[0] = position(at);
        self
    }

    /// Puts the middle color at `at`, from 0 to 1.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Color, Gradient};
    ///
    /// let white = Color::hex(0xffffff);
    /// let early = Gradient::linear(90.0, white, white).via(Color::hex(0x2563eb)).via_at(0.25);
    /// ```
    pub fn via_at(mut self, at: f32) -> Gradient {
        self.at[1] = position(at);
        self
    }

    /// Ends the last color at `at`, from 0 to 1, keeping it after.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Color, Gradient};
    ///
    /// // Faded out by four fifths of the way.
    /// let blue = Color::hex(0x2563eb);
    /// let fade = Gradient::linear(90.0, blue, blue.alpha(0.0)).to_at(0.8);
    /// ```
    pub fn to_at(mut self, at: f32) -> Gradient {
        self.at[2] = position(at);
        self
    }

    /// Along a line or out from the center.
    pub fn shape(&self) -> GradientShape {
        self.shape
    }

    /// The same gradient with a middle color: without one, the color it already passes through
    /// halfway between its ends.
    pub(super) fn with_middle(mut self) -> Gradient {
        if !self.via {
            let at = (self.at[0] as f32 + self.at[2] as f32) / 2.0;
            let [from, _, to] = self.colors.map(unpack);
            let alpha = (from.a + to.a) / 2.0;
            let channel = |f: f32, t: f32| match alpha {
                a if a > 0.0 => (f * from.a + t * to.a) / 2.0 / a,
                _ => (f + t) / 2.0,
            };
            let middle = Color {
                r: channel(from.r, to.r),
                g: channel(from.g, to.g),
                b: channel(from.b, to.b),
                a: alpha,
            };
            (self.colors[1], self.at[1], self.via) = (pack(middle), at.round() as u16, true);
        }
        self
    }

    /// Its stops in order, in the first `.1` of `.0`.
    pub(crate) fn stops(&self) -> ([ColorStop; 3], usize) {
        let stop = |i: usize| ColorStop::new(unpack(self.colors[i]), self.at[i] as f32 / 65535.0);
        match self.via {
            true => ([stop(0), stop(1), stop(2)], 3),
            false => ([stop(0), stop(2), stop(2)], 2),
        }
    }
}

/// `color` as `0xAARRGGBB`.
pub(super) fn pack(color: Color) -> u32 {
    let level = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    level(color.a) << 24 | level(color.r) << 16 | level(color.g) << 8 | level(color.b)
}

/// The color `0xAARRGGBB`.
pub(super) fn unpack(argb: u32) -> Color {
    Color::hex(argb & 0xff_ffff).alpha((argb >> 24) as f32 / 255.0)
}

/// `at`, from 0 to 1, in 1/65535 of the way.
fn position(at: f32) -> u16 {
    (at.clamp(0.0, 1.0) * 65535.0).round() as u16
}

/// How a border is drawn; see [`Style::border_dashed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum BorderStyle {
    /// One line.
    #[default]
    Solid,
    /// Dashes about three times as long as the border is wide, with gaps as long.
    Dashed,
    /// Round dots as wide as the border, about as far apart.
    Dotted,
}
