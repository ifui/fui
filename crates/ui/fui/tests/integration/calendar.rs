//! Calendar, date picker and time input.

use crate::common::{sized, window};

use fui::accesskit::{Action, ActionData, ActionRequest, Role, TreeId};
use fui::{App, Date, Key, Locale, Time, Ui};
use fui_test::Harness;

fn date(year: i32, month: u8, day: u8) -> Option<Date> {
    Some(Date::new(year, month, day).unwrap())
}

struct Month {
    day: Option<Date>,
    min: Option<Date>,
    max: Option<Date>,
    /// Disables weekends and the 10th of March.
    closed: bool,
    changes: u32,
}

impl Month {
    fn on(day: Option<Date>) -> Month {
        Month {
            day,
            min: None,
            max: None,
            closed: false,
            changes: 0,
        }
    }
}

impl App for Month {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let calendar = ui.calendar(&mut self.day);
        let calendar = calendar.when_some(self.min, |c, min| c.min(min));
        let calendar = calendar.when_some(self.max, |c, max| c.max(max));
        let calendar = calendar.when(self.closed, |c| {
            let holiday = date(2026, 3, 10).unwrap();
            c.disabled_weekdays(&[5, 6]).disabled_dates(&[holiday])
        });
        self.changes += u32::from(calendar.changed());
    }
}

fn heading<A: App>(harness: &Harness<A>) -> String {
    let groups = harness.all(Role::Group);
    groups.last().unwrap().name().unwrap().to_owned()
}

/// Day names from the top left.
fn days<A: App>(harness: &Harness<A>) -> Vec<String> {
    (harness.all(Role::Button).iter())
        .filter_map(|button| button.name().map(str::to_owned))
        .filter(|label| label.len() == 10 && label.as_bytes()[4] == b'-')
        .collect()
}

mod dates;
mod picker;
mod range;
mod time;
