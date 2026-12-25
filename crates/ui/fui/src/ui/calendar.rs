//! Month calendars and date pickers, for one day or a range of days.

use std::fmt::{self, Display};

use std::ops::Range;

use std::time::Duration;

use super::{Element, IconName, Kind, Response, Ui, Widget};

use crate::date::Date;

use crate::element::Content;

use crate::input::{Key, KeySet};

use crate::layout::Place;

use crate::motion::MotionEffect;

use crate::platform::Instant;

use crate::style::{Sizing, Style};

mod constructors;
mod month;
mod picker;
mod picker_options;
mod range_options;

use self::month::month;

use self::picker::picker;

/// Side of a day cell, in logical pixels, for text at a text scale of 1.
const CELL: f32 = 32.0;

/// Height of the weekday row, in logical pixels.
const WEEKDAYS: f32 = 24.0;

/// Space above and below the band that joins the ends of a range, in logical pixels.
const BAND_INSET: f32 = 2.0;

/// A picker of a range stays open this many times the theme's motion after the range is whole.
const LINGER: f32 = 2.5;

/// Diameter of the dot under today, in logical pixels.
const TODAY_DOT: f32 = 3.0;

/// Opacity of the accent in the band of a chosen range.
const BAND: f32 = 0.14;

/// How much of that a range still being chosen has.
const PENDING: f32 = 0.5;

/// Fixed, so the height does not change between months.
const WEEKS: i64 = 6;

const KEYS: KeySet = KeySet::of(&[
    Key::Left,
    Key::Right,
    Key::Up,
    Key::Down,
    Key::Home,
    Key::End,
    Key::PageUp,
    Key::PageDown,
]);

/// A month calendar made by [`Ui::calendar`], set up through [`Element`].
///
/// # Examples
///
/// ```
/// # use fui::Date;
/// # let mut day = Date::new(2026, 3, 9);
/// # fui::doctest::show(move |ui| {
/// ui.calendar(&mut day).min(Date::new(2026, 1, 1).unwrap());
/// # });
/// ```
#[derive(Debug)]
pub struct Calendar<'v> {
    value: &'v mut Option<Date>,
    limits: Limits,
}

/// A date picker made by [`Ui::date_picker`], set up through [`Element`].
///
/// # Examples
///
/// ```
/// # let mut due = None;
/// # fui::doctest::show(move |ui| {
/// ui.date_picker(&mut due).placeholder("Due date").w(180);
/// # });
/// ```
#[derive(Debug)]
pub struct DatePicker<'v> {
    value: &'v mut Option<Date>,
    limits: Limits,
    placeholder: Range<u32>,
    width: Option<Sizing>,
}

/// A calendar for a range of days made by [`Ui::calendar_range`], set up through [`Element`].
///
/// # Examples
///
/// ```
/// # use fui::Date;
/// # let mut stay = None;
/// # fui::doctest::show(move |ui| {
/// ui.calendar_range(&mut stay).min(Date::today());
/// # });
/// ```
#[derive(Debug)]
pub struct CalendarRange<'v> {
    value: &'v mut Option<(Date, Date)>,
    limits: Limits,
}

/// A picker of a range of days made by [`Ui::date_range_picker`], set up through [`Element`].
///
/// # Examples
///
/// ```
/// # let mut period = None;
/// # fui::doctest::show(move |ui| {
/// ui.date_range_picker(&mut period).placeholder("Any time").w(260);
/// # });
/// ```
#[derive(Debug)]
pub struct DateRangePicker<'v> {
    value: &'v mut Option<(Date, Date)>,
    limits: Limits,
    placeholder: Range<u32>,
    width: Option<Sizing>,
}

/// What a calendar chooses: one day, or a first and a last day.
#[derive(Debug)]
enum Pick<'v> {
    Day(&'v mut Option<Date>),
    Range(&'v mut Option<(Date, Date)>),
}

impl Pick<'_> {
    /// The first and last chosen day; the same day twice for one day.
    fn span(&self) -> Option<(Date, Date)> {
        match self {
            Pick::Day(day) => day.map(|day| (day, day)),
            Pick::Range(range) => **range,
        }
    }
}

/// A range as a button shows it: `2026-03-09 – 2026-03-15`.
struct Span(Date, Date);

impl Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} – {}", self.0, self.1)
    }
}

/// Notes `dates` among the frame's disabled ones.
fn note_dates(ui: &mut Ui<'_>, dates: &[Date]) -> (u32, u32) {
    let days = &mut ui.ctx.disabled_days;
    let start = days.len() as u32;
    days.extend_from_slice(dates);
    (start, days.len() as u32)
}

/// A bit for each of `weekdays`.
fn mask(weekdays: &[u8]) -> u8 {
    weekdays.iter().filter(|&&day| day < 7).fold(0, |bits, day| bits | 1 << day)
}

/// Selectable dates, both ends included.
#[derive(Debug, Clone, Copy, Default)]
struct Limits {
    min: Option<Date>,
    max: Option<Date>,
    /// Disabled dates, as a range of the frame's list.
    days: (u32, u32),
    /// Disabled weekdays, a bit for each, Monday's lowest.
    weekdays: u8,
}

impl Limits {
    /// Whether `date` can be chosen; `off` is the frame's list of disabled dates.
    fn allows(self, date: Date, off: &[Date]) -> bool {
        self.min.is_none_or(|min| date >= min)
            && self.max.is_none_or(|max| date <= max)
            && self.weekdays & (1 << date.weekday()) == 0
            && !off[self.days.0 as usize..self.days.1 as usize].contains(&date)
    }

    /// The date `step` days at a time from `date`, itself first, that can be chosen: none
    /// within a year.
    fn seek(self, mut date: Date, step: i64, off: &[Date]) -> Option<Date> {
        for _ in 0..=366 {
            if self.allows(date, off) {
                return Some(date);
            }
            let next = self.clamp(date.add_days(step));
            if next == date {
                break;
            }
            date = next;
        }
        None
    }

    fn clamp(self, date: Date) -> Date {
        let date = self.max.map_or(date, |max| date.min(max));
        self.min.map_or(date, |min| date.max(min))
    }
}

/// The shown month (its first day) and last frame's value; a change by the app turns to it.
#[derive(Debug, Clone, Copy)]
struct View {
    month: Date,
    seen: Option<(Date, Date)>,
    /// Choosing a range: the day chosen first, while the second is awaited.
    anchor: Option<Date>,
    /// Choosing a range: the day the keyboard is on.
    cursor: Option<Date>,
    /// Choosing a range: the day a range begun reaches to, the last the pointer or the
    /// keyboard was on, so the range stays when the pointer leaves the days.
    reach: Option<Date>,
    /// The day under the pointer last frame.
    hovered: Option<Date>,
    /// Whether the button that began the range is still held: releasing it on another day
    /// completes the range.
    dragging: bool,
}

struct Heading {
    pattern: &'static str,
    month: &'static str,
    year: i32,
}

impl Display for Heading {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut rest = self.pattern;
        while let Some(at) = rest.find('{') {
            f.write_str(&rest[..at])?;
            rest = &rest[at..];
            if let Some(after) = rest.strip_prefix("{month}") {
                f.write_str(self.month)?;
                rest = after;
            } else if let Some(after) = rest.strip_prefix("{year}") {
                write!(f, "{}", self.year)?;
                rest = after;
            } else {
                f.write_str("{")?;
                rest = &rest[1..];
            }
        }
        f.write_str(rest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heading_follows_the_pattern() {
        let heading = |pattern| Heading {
            pattern,
            month: "March",
            year: 2026,
        };
        assert_eq!(heading("{month} {year}").to_string(), "March 2026");
        assert_eq!(heading("{year}年{month}").to_string(), "2026年March");
        assert_eq!(heading("{year} {other} {").to_string(), "2026 {other} {");
    }

    #[test]
    fn limits_clamp_to_the_nearest_allowed_day() {
        let day = |d| Date::new(2026, 3, d).unwrap();
        let limits = Limits {
            min: Some(day(5)),
            max: Some(day(20)),
            ..Limits::default()
        };
        assert!(limits.allows(day(5), &[]) && limits.allows(day(20), &[]));
        assert!(!limits.allows(day(4), &[]) && !limits.allows(day(21), &[]));
        assert_eq!(limits.clamp(day(1)), day(5));
        assert_eq!(limits.clamp(day(31)), day(20));
        assert_eq!(Limits::default().clamp(day(31)), day(31));
    }
}
