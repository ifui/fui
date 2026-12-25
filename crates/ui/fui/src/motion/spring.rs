//! 弹簧动效：`Spring` 的频率/阻尼参数与解析积分步进，以及供 `Context` 保存的 `SpringValue` 状态。

/// A spring that carries velocity across target changes, so a reversal makes a smooth turn
/// rather than starting a new curve from rest.
///
/// Values are scalars in whatever units the caller works in, such as logical pixels. A new key
/// starts at its target; changing the target keeps the current position and velocity. A theme
/// with [`motion`](crate::Theme::motion) 0 snaps to the target.
///
/// # Examples
///
/// ```
/// use fui::{Rect, Spring, Ui};
///
/// fn indicator(ui: &mut Ui<'_>, target_x: f32) {
///     let spring = Spring::critically_damped();
///     let x = ui.spring_with("indicator", target_x, spring);
///     ui.canvas(200, 8).paint(|p| {
///         let accent = p.theme().accent;
///         p.rect(Rect::new(x, 0.0, 8.0, 8.0), accent);
///     });
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Spring {
    /// Natural frequency in radians per second; larger values move faster. 25 by default.
    pub frequency: f32,
    /// Damping ratio: 1 is critically damped and settles without overshoot; below 1 oscillates,
    /// above 1 returns more slowly.
    pub damping: f32,
}

impl Spring {
    /// A critically damped spring at the default frequency, settling without overshoot.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Spring;
    ///
    /// let spring = Spring::critically_damped();
    /// assert_eq!((spring.frequency, spring.damping), (25.0, 1.0));
    /// ```
    #[must_use]
    pub const fn critically_damped() -> Spring {
        Spring {
            frequency: 25.0,
            damping: 1.0,
        }
    }

    /// Sets the natural frequency in radians per second.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Spring;
    ///
    /// assert_eq!(Spring::critically_damped().frequency(32.0).frequency, 32.0);
    /// ```
    #[must_use]
    pub fn frequency(mut self, frequency: f32) -> Spring {
        self.frequency = frequency;
        self
    }

    /// Sets the damping ratio, 1 for critical damping.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Spring;
    ///
    /// assert_eq!(Spring::critically_damped().damping(0.8).damping, 0.8);
    /// ```
    #[must_use]
    pub fn damping(mut self, damping: f32) -> Spring {
        self.damping = damping;
        self
    }

    /// Whether the spring settles: its frequency and damping must be positive and finite.
    pub(crate) fn settles(self) -> bool {
        self.frequency.is_finite()
            && self.frequency > 0.0
            && self.damping.is_finite()
            && self.damping > 0.0
    }

    /// Advances a value and its velocity toward `target` over `dt` seconds.
    pub(crate) fn step(self, value: f32, velocity: f32, target: f32, dt: f32) -> (f32, f32) {
        if dt <= 0.0 || !dt.is_finite() {
            return (value, velocity);
        }
        let omega = self.frequency;
        let zeta = self.damping;
        let d0 = value - target;
        let v0 = velocity;
        let (d, v) = if (zeta - 1.0).abs() < 1e-3 {
            // (A + Bt) e^-ωt
            let decay = (-omega * dt).exp();
            let b = v0 + omega * d0;
            ((d0 + b * dt) * decay, (v0 - omega * b * dt) * decay)
        } else if zeta < 1.0 {
            // e^-ζωt (A cos(ωd t) + B sin(ωd t))
            let wobble = omega * (1.0 - zeta * zeta).sqrt();
            let decay = (-zeta * omega * dt).exp();
            let (sin, cos) = (wobble * dt).sin_cos();
            let b = (v0 + zeta * omega * d0) / wobble;
            let d = decay * (d0 * cos + b * sin);
            let v = decay * (v0 * cos - ((zeta * omega * v0 + omega * omega * d0) / wobble) * sin);
            (d, v)
        } else {
            // C1 e^r1 t + C2 e^r2 t
            let root = omega * (zeta * zeta - 1.0).sqrt();
            let (r1, r2) = (-zeta * omega + root, -zeta * omega - root);
            let denom = r1 - r2;
            let c1 = (v0 - r2 * d0) / denom;
            let c2 = d0 - c1;
            let (e1, e2) = ((r1 * dt).exp(), (r2 * dt).exp());
            let d = c1 * e1 + c2 * e2;
            let v = c1 * r1 * e1 + c2 * r2 * e2;
            (d, v)
        };
        let (value, velocity) = (target + d, v);
        if value.is_finite() && velocity.is_finite() {
            (value, velocity)
        } else {
            (target, 0.0)
        }
    }
}

impl Default for Spring {
    fn default() -> Spring {
        Spring::critically_damped()
    }
}

/// A scalar moving under a [`Spring`], kept by [`Context`](crate::Context) for each key.
#[derive(Clone, Copy)]
pub(crate) struct SpringValue {
    pub(crate) value: f32,
    pub(super) velocity: f32,
}

impl SpringValue {
    /// At rest at `value`.
    pub(crate) fn at(value: f32) -> SpringValue {
        SpringValue {
            value,
            velocity: 0.0,
        }
    }

    /// Places it at rest at `value`, clearing any velocity.
    pub(crate) fn snap(&mut self, value: f32) {
        *self = SpringValue::at(value);
    }

    /// Moves toward `target` over `dt` seconds, keeping velocity across target changes. Returns
    /// whether it has settled, snapping to `target` once it is close enough.
    pub(crate) fn step(&mut self, target: f32, dt: f32, spring: Spring) -> bool {
        (self.value, self.velocity) = spring.step(self.value, self.velocity, target, dt);
        // Close enough that the rest of the way cannot be seen.
        const DISTANCE: f32 = 0.001;
        const SPEED: f32 = 0.01;
        if (self.value - target).abs() <= DISTANCE && self.velocity.abs() <= SPEED {
            self.snap(target);
            true
        } else {
            false
        }
    }
}
