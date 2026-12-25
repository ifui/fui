//! Number input and number types.

mod builder;
mod view;

pub(super) use view::stepper_steps;

use std::fmt;
use std::ops::RangeInclusive;
use std::time::Duration;

use super::{Element, Kind, Response, Size, Ui, Widget};
use crate::IconName;
use crate::input::Key;
use crate::platform::Instant;
use crate::style::{Sizing, Style};

/// How long a stepper is held before it repeats, and how often it then steps.
const REPEAT_AFTER: Duration = Duration::from_millis(400);
const REPEAT_EVERY: Duration = Duration::from_millis(80);

mod sealed {
    pub trait Sealed: Sized {
        fn interpolate(lo: Self, hi: Self, at: f64, step: Option<Self>) -> Self;
        fn fraction(self, lo: Self, hi: Self) -> f64;
    }
}

/// A number [`Ui::number_input`] and [`Ui::slider`] can edit: any integer, `f32` or `f64`.
/// Integer results are rounded.
///
/// # Examples
///
/// ```
/// # let (mut count, mut volume) = (3_u32, 0.5_f32);
/// # fui::doctest::show(move |ui| {
/// ui.number_input(&mut count, 1..=10);
/// ui.slider(&mut volume, 0.0..=1.0);
/// # });
/// ```
pub trait Num: Copy + PartialOrd + sealed::Sealed {
    #[doc(hidden)]
    const INTEGER: bool;
    #[doc(hidden)]
    fn to_f64(self) -> f64;
    /// Rounds for integers and saturates out of range.
    #[doc(hidden)]
    fn from_f64(value: f64) -> Self;
    /// Returns `lo <= hi`: swaps a reversed range; a NaN float end takes the other end.
    #[doc(hidden)]
    fn bounds(range: &RangeInclusive<Self>) -> (Self, Self);
    /// Clamps to [`Num::bounds`]; float NaN becomes `lo`. Never panics.
    #[doc(hidden)]
    fn clamp_to(self, lo: Self, hi: Self) -> Self;
    /// Integers saturate at the type's limits.
    #[doc(hidden)]
    fn offset(self, step: Self, up: bool) -> Self;
    /// Integers also accept decimals, rounded.
    #[doc(hidden)]
    fn parse(text: &str) -> Option<Self>;
    /// Floats keep `decimals` places.
    #[doc(hidden)]
    fn write_to(self, decimals: usize, out: &mut dyn fmt::Write);
    /// Two NaNs are equal, or a widget bound to NaN would report a change every frame.
    #[doc(hidden)]
    fn same(self, other: Self) -> bool;
}

macro_rules! integers {
    ($($t:ty),*) => {$(
        impl sealed::Sealed for $t {
            fn interpolate(lo: Self, hi: Self, at: f64, step: Option<Self>) -> Self {
                // Only relative distances go through f64; adjacent large integers stay distinct.
                let span = hi as i128 - lo as i128;
                let step = step.map_or(1, |step| step as i128);
                let raw = at * span as f64;
                // The range can end between steps. Give that final, shorter interval its own
                // midpoint, just like the intervals between full steps.
                if raw >= span as f64 - (span % step) as f64 * 0.5 {
                    return hi;
                }
                let offset = (raw / step as f64).round() as i128 * step;
                (lo as i128 + offset.clamp(0, span)) as Self
            }
            fn fraction(self, lo: Self, hi: Self) -> f64 {
                let span = hi as i128 - lo as i128;
                (self as i128 - lo as i128) as f64 / span as f64
            }
        }
        impl Num for $t {
            const INTEGER: bool = true;
            fn to_f64(self) -> f64 {
                self as f64
            }
            fn from_f64(value: f64) -> Self {
                // Float-to-integer `as` saturates; NaN is 0.
                value.round() as $t
            }
            fn bounds(range: &RangeInclusive<Self>) -> (Self, Self) {
                let (a, b) = (*range.start(), *range.end());
                (a.min(b), a.max(b))
            }
            fn clamp_to(self, lo: Self, hi: Self) -> Self {
                self.max(lo).min(hi)
            }
            fn offset(self, step: Self, up: bool) -> Self {
                if up {
                    self.saturating_add(step)
                } else {
                    self.saturating_sub(step)
                }
            }
            fn parse(text: &str) -> Option<Self> {
                text.parse().ok().or_else(|| {
                    let value = text.parse::<f64>().ok()?;
                    value.is_finite().then(|| Self::from_f64(value))
                })
            }
            fn write_to(self, _decimals: usize, out: &mut dyn fmt::Write) {
                let _ = write!(out, "{self}");
            }
            fn same(self, other: Self) -> bool {
                self == other
            }
        }
    )*};
}

integers!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

macro_rules! floats {
    ($($t:ty),*) => {$(
        impl sealed::Sealed for $t {
            fn interpolate(lo: Self, hi: Self, at: f64, step: Option<Self>) -> Self {
                let (start, end) = (lo.to_f64(), hi.to_f64());
                let span = end - start;
                let offset = at * span;
                let Some(step) = step.map(Num::to_f64) else {
                    return Num::clamp_to(Self::from_f64(start + offset), lo, hi);
                };
                if offset >= span - (span % step) * 0.5 {
                    return hi;
                }
                let offset = (offset / step).round() * step;
                Num::clamp_to(Self::from_f64(start + offset), lo, hi)
            }
            fn fraction(self, lo: Self, hi: Self) -> f64 {
                (self.to_f64() - lo.to_f64()) / (hi.to_f64() - lo.to_f64())
            }
        }
        impl Num for $t {
            const INTEGER: bool = false;
            fn to_f64(self) -> f64 {
                f64::from(self)
            }
            fn from_f64(value: f64) -> Self {
                value as $t
            }
            fn bounds(range: &RangeInclusive<Self>) -> (Self, Self) {
                let (a, b) = (*range.start(), *range.end());
                let (a, b) = match (a.is_nan(), b.is_nan()) {
                    (true, true) => (0.0, 0.0),
                    (true, false) => (b, b),
                    (false, true) => (a, a),
                    (false, false) => (a, b),
                };
                (a.min(b), a.max(b))
            }
            fn clamp_to(self, lo: Self, hi: Self) -> Self {
                if self.is_nan() { lo } else { self.max(lo).min(hi) }
            }
            fn offset(self, step: Self, up: bool) -> Self {
                if up { self + step } else { self - step }
            }
            fn parse(text: &str) -> Option<Self> {
                text.parse::<$t>().ok().filter(|value| value.is_finite())
            }
            fn write_to(self, decimals: usize, out: &mut dyn fmt::Write) {
                let _ = write!(out, "{self:.decimals$}");
            }
            fn same(self, other: Self) -> bool {
                self == other || (self.is_nan() && other.is_nan())
            }
        }
    )*};
}

floats!(f32, f64);

/// A number input made by [`Ui::number_input`], set up through [`Element`].
///
/// # Examples
///
/// ```
/// # let mut price = 9.5_f64;
/// # fui::doctest::show(move |ui| {
/// ui.number_input(&mut price, 0.0..=1000.0).step(0.5).decimals(2).w(160);
/// # });
/// ```
#[derive(Debug)]
pub struct NumberInput<'v, N> {
    value: &'v mut N,
    range: RangeInclusive<N>,
    /// Positive step of the arrow keys and buttons.
    step: N,
    decimals: Option<usize>,
    width: Sizing,
    size: Size,
    steppers: Steppers,
}

/// Where the − and + buttons sit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Steppers {
    Start,
    #[default]
    End,
    /// − before the field and + after it.
    Around,
    /// Neither button is shown.
    None,
}

impl<'a> Ui<'a> {
    /// A number input for `value` within `range`, changed by typing, the up and down arrows, or
    /// the − and + buttons, which step as pressed and again and again while held; a finger steps
    /// once, as it lifts. It fills the remaining width by default. The − button is disabled at the
    /// start of the range, and the + button at its end.
    ///
    /// `value` is written only on user changes, so an out-of-range value shows as is until then. A
    /// reversed range such as `10..=0` means `0..=10`.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut copies = 1_u32;
    /// # fui::doctest::show(move |ui| {
    /// if ui.number_input(&mut copies, 1..=99).changed() {
    ///     // Update the preview.
    /// }
    /// # });
    /// ```
    pub fn number_input<'u, N: Num>(
        &'u mut self,
        value: &'u mut N,
        range: RangeInclusive<N>,
    ) -> Element<'u, 'a, NumberInput<'u, N>> {
        let input = NumberInput {
            value,
            range,
            step: N::from_f64(1.0),
            decimals: None,
            width: Sizing::FILL,
            size: Size::Medium,
            steppers: Steppers::End,
        };
        Element::new(self, input)
    }
}
