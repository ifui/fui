//! 缓动曲线：`Easing` 预设与三次贝塞尔曲线求值（牛顿法加二分回退求参数）。

/// The curve a transition follows: the share of the way covered at each share of its time.
///
/// The presets are quadratic. [`Easing::EaseOut`] is the curve of the built-in transitions.
///
/// # Examples
///
/// ```
/// use fui::Easing;
///
/// assert_eq!(Easing::Linear.at(0.25), 0.25);
/// assert_eq!(Easing::EaseOut.at(0.5), 0.75);
/// assert_eq!(Easing::EaseIn.at(0.5), 0.25);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Easing {
    /// Constant speed.
    Linear,
    /// Starts slowly: `t²`.
    EaseIn,
    /// Settles slowly: `1 - (1 - t)²`.
    EaseOut,
    /// Starts and settles slowly: `EaseIn` for the first half, `EaseOut` for the second.
    EaseInOut,
    /// The cubic Bézier curve from (0, 0) to (1, 1) through the control points (`x1`, `y1`) and
    /// (`x2`, `y2`). The x values are kept within 0 to 1; a y outside that range overshoots.
    CubicBezier(f32, f32, f32, f32),
}

impl Easing {
    /// Returns the share of the way covered at `t`, the share of the time (0–1).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Easing;
    ///
    /// let standard = Easing::CubicBezier(0.4, 0.0, 0.2, 1.0);
    /// assert_eq!(standard.at(0.0), 0.0);
    /// assert!(standard.at(0.5) > 0.5);
    /// assert_eq!(standard.at(1.0), 1.0);
    /// ```
    pub fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::EaseIn => t * t,
            Easing::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
            Easing::EaseInOut if t < 0.5 => 2.0 * t * t,
            Easing::EaseInOut => 1.0 - 2.0 * (1.0 - t) * (1.0 - t),
            Easing::CubicBezier(x1, y1, x2, y2) => {
                let (x1, x2) = (x1.clamp(0.0, 1.0), x2.clamp(0.0, 1.0));
                bezier(y1, y2, bezier_param(x1, x2, t))
            }
        }
    }
}

/// One coordinate of the curve at parameter `s`, with end points 0 and 1.
fn bezier(c1: f32, c2: f32, s: f32) -> f32 {
    let r = 1.0 - s;
    3.0 * r * r * s * c1 + 3.0 * r * s * s * c2 + s * s * s
}

/// The parameter where the curve's x is `x`. The x coordinate never decreases with x1 and x2
/// within 0 to 1, so bisection always finds it; Newton's method gets there first when the slope
/// allows.
fn bezier_param(x1: f32, x2: f32, x: f32) -> f32 {
    let mut s = x;
    for _ in 0..8 {
        let error = bezier(x1, x2, s) - x;
        if error.abs() < 1e-6 {
            return s;
        }
        let r = 1.0 - s;
        let slope = 3.0 * r * r * x1 + 6.0 * r * s * (x2 - x1) + 3.0 * s * s * (1.0 - x2);
        if slope.abs() < 1e-6 {
            break;
        }
        s -= error / slope;
        if !(0.0..=1.0).contains(&s) {
            break;
        }
    }
    let (mut low, mut high) = (0.0, 1.0);
    s = x;
    for _ in 0..32 {
        let found = bezier(x1, x2, s);
        if (found - x).abs() < 1e-6 {
            break;
        }
        if found < x {
            low = s;
        } else {
            high = s;
        }
        s = (low + high) / 2.0;
    }
    s
}
