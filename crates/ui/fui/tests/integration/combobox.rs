//! Comboboxes: typing in the field filters the options, for one value or several.

use std::cell::Cell;
use std::fmt;
use std::time::Duration;

use crate::common::{highlight, rect_center, row_span, window};
use fui::accesskit::Role;
use fui::{App, Key, Sizing, Ui};
use fui_test::{Harness, Setup};

const FRUITS: [(u8, &str); 5] = [
    (1, "Apple"),
    (2, "Apricot"),
    (3, "Banana"),
    (4, "Cherry"),
    (5, "Grape"),
];

#[derive(Default)]
struct Page {
    fruit: u8,
    changes: u32,
}

impl App for Page {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        // The button above keeps the list below the combobox.
        ui.button("Other");
        let combobox = ui.combobox(&mut self.fruit, &FRUITS).placeholder("Pick");
        self.changes += u32::from(combobox.w(200).changed());
    }
}

fn options(harness: &Harness<impl App>) -> Vec<String> {
    (harness.all(Role::ListBoxOption).iter())
        .map(|option| option.name().unwrap().to_owned())
        .collect()
}

fn open(harness: &mut Harness<impl App>) {
    harness.click_at(harness.only(Role::ComboBox).center());
    harness.frame();
}

mod basics;
mod choosing;
mod composing;
mod creatable;
mod highlight;
mod long_list;
mod multiple;

#[derive(Default)]
struct Many {
    fruits: Vec<u8>,
    changes: u32,
}

impl App for Many {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.button("Other");
        let combobox = ui.multi_combobox(&mut self.fruits, &FRUITS).placeholder("Pick");
        self.changes += u32::from(combobox.changed());
    }
}
