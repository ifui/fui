//! A time of day, typed or stepped in the segments of one field.

mod view;

use fui_render::Rect;

use super::number::stepper_steps;
use super::{Element, IconName, Kind, Response, Size, Ui, Widget};
use crate::context::ImeTarget;
use crate::date::Time;
use crate::element::Content;
use crate::input::{Key, KeySet};
use crate::locale::Locale;
use crate::style::{Sizing, Style};

/// A time field; see [`Ui::time_input`].
///
/// # Examples
///
/// ```
/// # let mut start = None;
/// # fui::doctest::show(move |ui| {
/// ui.time_input(&mut start).step(15);
/// # });
/// ```
#[derive(Debug)]
pub struct TimeInput<'v> {
    value: &'v mut Option<Time>,
    min: Option<Time>,
    max: Option<Time>,
    step: u8,
    width: Option<Sizing>,
    size: Size,
    steppers: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Segment {
    Hour,
    Minute,
    Period,
}

/// What the segments show, which may be part of a time: the app's exists only once both the hour
/// and the minute do.
#[derive(Debug, Clone, Copy)]
struct Entry {
    /// On the 24-hour clock; set with `set_hour`, which keeps `afternoon` true to it.
    hour: Option<u8>,
    minute: Option<u8>,
    /// The half of the day, also before there is an hour.
    afternoon: bool,
    /// A digit typed that a second may follow, and where.
    first: Option<(Segment, u8)>,
    /// The app's time as last seen, to take up one it sets.
    seen: Option<Time>,
    /// The segment last focused, which the buttons step, and whether one of them has the
    /// keyboard now.
    current: Segment,
    stepping: bool,
}

const KEYS: KeySet = KeySet::of(&[
    Key::Up,
    Key::Down,
    Key::Left,
    Key::Right,
    Key::Backspace,
    Key::Delete,
    Key::Enter,
]);

impl<'a> Ui<'a> {
    /// A field for a time of day: the hour and the minute, and the morning or afternoon where
    /// the [locale](crate::Locale::twelve_hour_clock) counts to 12.
    ///
    /// Each is a Tab stop of its own. Type its digits, or step it with Up and Down or with the
    /// buttons beside the field, which step the one last focused; Left and Right move between
    /// them, and Backspace empties one. `value` is `None` until both the hour and the minute are
    /// given.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut alarm = fui::Time::new(7, 30);
    /// # fui::doctest::show(move |ui| {
    /// if ui.time_input(&mut alarm).changed() {
    ///     // Set the alarm.
    /// }
    /// # });
    /// ```
    pub fn time_input<'u>(
        &'u mut self,
        value: &'u mut Option<Time>,
    ) -> Element<'u, 'a, TimeInput<'u>> {
        let input = TimeInput {
            value,
            min: None,
            max: None,
            step: 1,
            width: None,
            size: Size::Medium,
            steppers: true,
        };
        Element::new(self, input)
    }
}

impl Element<'_, '_, TimeInput<'_>> {
    /// The earliest time: one typed or stepped before it becomes it. A range does not reach over
    /// midnight.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut start = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.time_input(&mut start).min(fui::Time::new(9, 0).unwrap());
    /// # });
    /// ```
    pub fn min(self, time: Time) -> Self {
        self.with(|t| t.min = Some(time))
    }

    /// The latest time: one typed or stepped after it becomes it.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut end = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.time_input(&mut end).max(fui::Time::new(18, 0).unwrap());
    /// # });
    /// ```
    pub fn max(self, time: Time) -> Self {
        self.with(|t| t.max = Some(time))
    }

    /// The minutes Up and Down go by, from the full hour. Any minute can still be typed.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut meeting = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.time_input(&mut meeting).step(15);
    /// # });
    /// ```
    pub fn step(self, minutes: u8) -> Self {
        self.with(|t| t.step = minutes.clamp(1, 59))
    }

    /// The field's width, which is otherwise the segments'; the buttons stay beside it.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut start = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.time_input(&mut start).w(120);
    /// # });
    /// ```
    pub fn w(self, width: impl Into<Sizing>) -> Self {
        let width = width.into();
        self.with(|t| t.width = Some(width))
    }

    /// Fills the width available.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut start = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.time_input(&mut start).w_fill();
    /// # });
    /// ```
    pub fn w_fill(self) -> Self {
        self.w(Sizing::FILL)
    }

    /// The small size of controls.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut start = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.time_input(&mut start).small();
    /// # });
    /// ```
    pub fn small(self) -> Self {
        self.with(|t| t.size = Size::Small)
    }

    /// The large size of controls.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut start = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.time_input(&mut start).large();
    /// # });
    /// ```
    pub fn large(self) -> Self {
        self.with(|t| t.size = Size::Large)
    }

    /// Omits the − and + buttons beside the field; the keyboard still types and steps the
    /// segments.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut start = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.time_input(&mut start).no_steppers();
    /// # });
    /// ```
    pub fn no_steppers(self) -> Self {
        self.with(|t| t.steppers = false)
    }
}

impl Entry {
    fn of(time: Option<Time>) -> Entry {
        Entry {
            hour: time.map(Time::hour),
            minute: time.map(Time::minute),
            afternoon: time.is_some_and(|t| t.hour() >= 12),
            first: None,
            seen: time,
            current: Segment::Hour,
            stepping: false,
        }
    }

    /// The time, once both the hour and the minute are given.
    fn time(&self) -> Option<Time> {
        Time::new(self.hour?, self.minute?)
    }

    fn set_hour(&mut self, hour: u8) {
        (self.hour, self.afternoon) = (Some(hour), hour >= 12);
    }

    fn set_afternoon(&mut self, afternoon: bool) {
        self.afternoon = afternoon;
        self.hour = self.hour.map(|h| h % 12 + 12 * u8::from(afternoon));
    }

    /// Steps `segment`, round from its end to its start.
    fn step(&mut self, segment: Segment, up: bool, minutes: u8, twelve: bool) {
        match segment {
            Segment::Hour => {
                // The 12-hour clock goes round within the morning or the afternoon.
                let (base, count) = match twelve {
                    true => (12 * u8::from(self.afternoon), 12),
                    false => (0, 24),
                };
                let at = match self.hour {
                    Some(h) => (h - base + if up { 1 } else { count - 1 }) % count,
                    // From empty to the first the segment shows, 1 or 0, or the last.
                    None if up => u8::from(twelve),
                    None if twelve => 0,
                    None => 23,
                };
                self.set_hour(base + at);
            }
            Segment::Minute => {
                let last = 59 / minutes * minutes;
                self.minute = Some(match self.minute {
                    Some(m) if up => {
                        Some((m / minutes + 1) * minutes).filter(|&next| next < 60).unwrap_or(0)
                    }
                    Some(0) => last,
                    Some(m) => (m - 1) / minutes * minutes,
                    None if up => 0,
                    None => last,
                });
            }
            Segment::Period => self.set_afternoon(!self.afternoon),
        }
    }

    /// Takes a digit typed in `segment`, and returns whether no other can follow it.
    fn digit(&mut self, segment: Segment, digit: u8, twelve: bool) -> bool {
        let most = match segment {
            Segment::Hour if twelve => 12,
            Segment::Hour => 23,
            _ => 59,
        };
        let (number, full) = match self.first.take() {
            Some((at, first)) if at == segment && first * 10 + digit <= most => {
                (first * 10 + digit, true)
            }
            _ => (digit, digit * 10 > most),
        };
        if !full {
            self.first = Some((segment, digit));
        }
        match segment {
            // There is no hour 0 on the 12-hour clock: it only leads to one.
            Segment::Hour if twelve => {
                if number > 0 {
                    self.set_hour(number % 12 + 12 * u8::from(self.afternoon));
                }
            }
            Segment::Hour => self.set_hour(number),
            _ => self.minute = Some(number),
        }
        full
    }
}

/// A digit, also in the full width an input method may type.
fn digit_of(c: char) -> Option<u8> {
    match c {
        '0'..='9' => Some(c as u8 - b'0'),
        '０'..='９' => Some((u32::from(c) - u32::from('０')) as u8),
        _ => None,
    }
}

/// Whether `c` means the afternoon or the morning: a character only one of their names has.
fn afternoon_of(c: char, locale: &Locale) -> Option<bool> {
    let c = c.to_ascii_uppercase();
    match (locale.am.contains(c), locale.pm.contains(c)) {
        (true, false) => Some(false),
        (false, true) => Some(true),
        _ => None,
    }
}
