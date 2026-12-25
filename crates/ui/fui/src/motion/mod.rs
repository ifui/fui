//! Durations, easing curves and effect preferences for motion.
//!
//! 动效时长、曲线与效果偏好的公开入口：`MotionEffect`/`MotionEffects` 偏好、`Motion` 时长曲线，并装配弹簧与缓动曲线子模块。

mod easing;
mod spring;

pub use easing::Easing;
pub use spring::Spring;
pub(crate) use spring::SpringValue;

/// A built-in motion effect that can be turned off on its own.
///
/// A theme's [`motion`](crate::Theme::motion) duration is the master switch: 0 turns every effect
/// off. [`Theme::with_motion_effect`](crate::Theme::with_motion_effect) turns one off while the
/// others keep moving, and [`Theme::motion_enabled`](crate::Theme::motion_enabled) tells whether
/// an effect plays.
///
/// # Examples
///
/// ```
/// use fui::{MotionEffect, Theme};
///
/// let theme = Theme::light().with_motion_effect(MotionEffect::Scroll, false);
/// assert!(!theme.motion_enabled(MotionEffect::Scroll));
/// assert!(theme.motion_enabled(MotionEffect::Feedback));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MotionEffect {
    /// Wheel smoothing, smooth list scrolling and scroll snapping.
    Scroll,
    /// Items sliding into place in a reorderable list.
    Reorder,
    /// Popups, menus, dialogs and toasts fading or sliding in and out.
    Popup,
    /// Hover, focus, press, selection and other control state changes.
    Feedback,
}

/// Which built-in motion effects a theme plays.
///
/// Every effect plays by default. A theme's [`motion`](crate::Theme::motion) duration still turns
/// all of them off when it is 0.
///
/// # Examples
///
/// ```
/// use fui::{MotionEffects, Theme};
///
/// let effects = MotionEffects { scroll: false, ..MotionEffects::all() };
/// let theme = Theme::light().with_motion_effects(effects);
/// assert!(!theme.motion_effects.scroll);
/// assert!(theme.motion_effects.feedback);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotionEffects {
    /// Wheel smoothing, smooth list scrolling and scroll snapping.
    pub scroll: bool,
    /// Items sliding into place in a reorderable list.
    pub reorder: bool,
    /// Popups, menus, dialogs and toasts fading or sliding in and out.
    pub popup: bool,
    /// Hover, focus, press, selection and other control state changes.
    pub feedback: bool,
}

impl MotionEffects {
    /// Every effect on, as in [`Theme::light`](crate::Theme::light).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::MotionEffects;
    ///
    /// assert_eq!(MotionEffects::all(), MotionEffects::default());
    /// ```
    #[must_use]
    pub const fn all() -> MotionEffects {
        MotionEffects {
            scroll: true,
            reorder: true,
            popup: true,
            feedback: true,
        }
    }

    /// Whether `effect` is on.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{MotionEffect, MotionEffects};
    ///
    /// let effects = MotionEffects { popup: false, ..MotionEffects::all() };
    /// assert!(!effects.enabled(MotionEffect::Popup));
    /// ```
    #[must_use]
    pub const fn enabled(&self, effect: MotionEffect) -> bool {
        match effect {
            MotionEffect::Scroll => self.scroll,
            MotionEffect::Reorder => self.reorder,
            MotionEffect::Popup => self.popup,
            MotionEffect::Feedback => self.feedback,
        }
    }
}

impl Default for MotionEffects {
    fn default() -> MotionEffects {
        MotionEffects::all()
    }
}

/// How a value moves toward its target: the seconds a change across the whole range takes, and
/// the curve it follows.
///
/// # Examples
///
/// ```
/// use fui::{Easing, Motion};
///
/// let page = Motion::new(0.18).cubic_bezier(0.2, 0.0, 0.0, 1.0);
/// assert_eq!(page.easing, Easing::CubicBezier(0.2, 0.0, 0.0, 1.0));
/// assert_eq!(Motion::new(0.12).easing, Easing::EaseOut);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Motion {
    /// Seconds for a change across the whole range, 0 to 1. 0 jumps to the target.
    pub seconds: f32,
    /// Curve.
    pub easing: Easing,
}

impl Motion {
    /// Takes `seconds` for a change across the whole range, easing out.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Motion;
    ///
    /// assert_eq!(Motion::new(0.18).seconds, 0.18);
    /// ```
    #[must_use]
    pub fn new(seconds: f32) -> Motion {
        Motion {
            seconds,
            easing: Easing::EaseOut,
        }
    }

    /// Moves at a constant speed.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Easing, Motion};
    ///
    /// assert_eq!(Motion::new(1.0).linear().easing, Easing::Linear);
    /// ```
    #[must_use]
    pub fn linear(self) -> Motion {
        self.easing(Easing::Linear)
    }

    /// Starts slowly and ends fast.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Easing, Motion};
    ///
    /// assert_eq!(Motion::new(0.12).ease_in().easing, Easing::EaseIn);
    /// ```
    #[must_use]
    pub fn ease_in(self) -> Motion {
        self.easing(Easing::EaseIn)
    }

    /// Starts fast and settles slowly, as the built-in transitions do. The default.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Easing, Motion};
    ///
    /// assert_eq!(Motion::new(0.12).ease_out().easing, Easing::EaseOut);
    /// ```
    #[must_use]
    pub fn ease_out(self) -> Motion {
        self.easing(Easing::EaseOut)
    }

    /// Starts and ends slowly.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Easing, Motion};
    ///
    /// assert_eq!(Motion::new(0.2).ease_in_out().easing, Easing::EaseInOut);
    /// ```
    #[must_use]
    pub fn ease_in_out(self) -> Motion {
        self.easing(Easing::EaseInOut)
    }

    /// Follows the cubic Bézier curve from (0, 0) to (1, 1) through the control points
    /// (`x1`, `y1`) and (`x2`, `y2`). See [`Easing::CubicBezier`].
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Easing, Motion};
    ///
    /// let motion = Motion::new(0.18).cubic_bezier(0.4, 0.0, 0.2, 1.0);
    /// assert_eq!(motion.easing, Easing::CubicBezier(0.4, 0.0, 0.2, 1.0));
    /// ```
    #[must_use]
    pub fn cubic_bezier(self, x1: f32, y1: f32, x2: f32, y2: f32) -> Motion {
        self.easing(Easing::CubicBezier(x1, y1, x2, y2))
    }

    /// Sets the curve.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Easing, Motion};
    ///
    /// let curve = Easing::CubicBezier(0.2, 0.0, 0.0, 1.0);
    /// assert_eq!(Motion::new(0.18).easing(curve).easing, curve);
    /// ```
    #[must_use]
    pub fn easing(mut self, easing: Easing) -> Motion {
        self.easing = easing;
        self
    }
}

#[cfg(test)]
mod tests;
