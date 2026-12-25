//! Combobox: a select whose field is a text input that filters the options.

use std::fmt::Display;

use std::ops::Range;

use super::collapsible::REVEAL;

use super::indicator;

use super::menu::check_mark;

use super::scroll::ScrollSetup;

use super::select::{CHEVRON, chevron, widest};

use super::{Element, IconName, Kind, Response, Size, Ui, Widget};

use crate::element::Content;

use crate::id::Id;

use crate::input::{Key, KeySet};

use crate::layout::Place;

use crate::motion::MotionEffect;

use crate::style::{Sizing, Style};

use fui_render::Rect;

mod builder;
mod panel;
mod widget;

/// Maximum list height in logical pixels at a text scale of 1; more scrolls.
const LIST_MAX: f32 = 240.0;

/// Padding around the list, in logical pixels.
const PAD: f32 = 4.0;

/// Space between chosen options, and around them in the field, in logical pixels.
const CHIP_GAP: f32 = 4.0;

/// The least width the text takes beside the chosen options before it wraps under them.
const INPUT_MIN: f32 = 48.0;

/// Width of a field of several options, unless set.
const MULTI_WIDTH: f32 = 240.0;

/// A combobox, declared with [`Ui::combobox`] or [`Ui::multi_combobox`] and set up through
/// [`Element`].
///
/// # Examples
///
/// ```
/// # let mut city = "";
/// # fui::doctest::show(move |ui| {
/// let cities = [("ber", "Berlin"), ("lis", "Lisbon"), ("osl", "Oslo")];
/// ui.combobox(&mut city, &cities).placeholder("Select a city").w(200);
/// # });
/// ```
#[derive(Debug)]
pub struct Combobox<'v, V, T> {
    value: Chosen<'v, V>,
    options: &'v [(V, T)],
    placeholder: Range<u32>,
    width: Option<Sizing>,
    size: Size,
    off: (u32, u32),
    created: Option<&'v mut Option<String>>,
}

/// What the application keeps: one value, or several in the order they were chosen.
#[derive(Debug)]
enum Chosen<'v, V> {
    One(&'v mut V),
    Many(&'v mut Vec<V>),
}

#[derive(Debug, Default)]
struct State {
    /// The text in the field: what the user typed, or the chosen option until they type.
    query: String,
    /// The user typed since the list opened, and the text filters the options.
    typed: bool,
    /// Highlighted index among the matches.
    active: usize,
    /// Last pointer position: the highlight follows the pointer only when it moves.
    pointer: Option<(f32, f32)>,
    /// The highlight still needs scrolling into view.
    reveal: bool,
    /// The matching options as (option index, text), and the lowercase query and option text
    /// they are found with: kept between frames so that filtering does not allocate.
    matches: Vec<(usize, Range<u32>)>,
    needle: String,
    lower: String,
    /// Some option's text is the typed text, ignoring case and the spaces around it.
    exact: bool,
    /// The text of the row that creates the typed text, while there is one.
    create: Option<Range<u32>>,
    /// List keys that came with text the input has yet to take: the next pass handles them,
    /// with the options the text leaves.
    later: Vec<Key>,
}

impl State {
    /// Whether the typed text filters the options.
    fn filters(&self) -> bool {
        self.typed && !self.query.is_empty()
    }

    /// Collects the options whose text contains the typed text, ignoring case.
    fn collect_matches<V, T: Display>(
        &mut self,
        ui: &mut Ui<'_>,
        options: &[(V, T)],
        matches: &mut Vec<(usize, Range<u32>)>,
    ) {
        self.needle.clear();
        self.needle.extend(self.query.chars().flat_map(char::to_lowercase));
        self.exact = false;
        let han = han_anchor(&self.needle);
        // Text of Han characters alone matches as it is.
        let han_only = han.is_some_and(|han| han.len() == self.needle.len());
        let (start, end) = {
            let trimmed = self.needle.trim();
            let start = self.needle.len() - self.needle.trim_start().len();
            (start, start + trimmed.len())
        };
        for (i, (_, label)) in options.iter().enumerate() {
            let range = ui.push_text(label);
            let text = &ui.ctx.strings[range.start as usize..range.end as usize];
            if han.is_some_and(|han| !text.contains(han)) {
                continue;
            }
            if !han_only {
                lowercase_into(&mut self.lower, text);
                self.exact |= self.lower == self.needle[start..end];
                if !self.lower.contains(self.needle.as_str()) {
                    continue;
                }
            } else {
                self.exact |= text == &self.needle[start..end];
            }
            matches.push((i, range));
        }
    }
}

/// Writes `text` in lowercase to `out`, the leading ASCII in one step.
fn lowercase_into(out: &mut String, text: &str) {
    // Checking the whole text first is faster when it is all ASCII. The first non-ASCII byte
    // begins a character.
    let ascii = if text.is_ascii() {
        text.len()
    } else {
        text.bytes().position(|b| !b.is_ascii()).unwrap_or(0)
    };
    let (head, rest) = text.split_at(ascii);
    out.clear();
    out.push_str(head);
    out.make_ascii_lowercase();
    out.extend(rest.chars().flat_map(char::to_lowercase));
}

fn is_han(ch: char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(&ch)
}

/// The first run of CJK Unified Ideographs in `needle`. Lowercasing keeps these characters and
/// makes none from others, so text whose lowercase contains the run contains it as it is.
fn han_anchor(needle: &str) -> Option<&str> {
    let mut chars = needle.char_indices();
    let (start, _) = chars.find(|&(_, ch)| is_han(ch))?;
    let end = chars.find(|&(_, ch)| !is_han(ch)).map_or(needle.len(), |(at, _)| at);
    Some(&needle[start..end])
}

impl<'a> Ui<'a> {
    /// A select you can type in. The field shows the option whose value equals `value`; clicking
    /// it, or typing in it, lists the options under it, and what is typed filters them,
    /// ignoring case. Up and Down move through the matches, Enter chooses one, and Escape closes
    /// the list and puts the chosen option back in the field.
    ///
    /// Each option is a value and the text shown for it. When no option equals `value`, the
    /// [placeholder](Element::placeholder) is shown.
    ///
    /// Prefer [`Ui::select`] for a handful of options.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut zone = "utc";
    /// # fui::doctest::show(move |ui| {
    /// let zones = [("utc", "UTC"), ("cet", "Central European Time"), ("jst", "Japan Standard Time")];
    /// if ui.combobox(&mut zone, &zones).changed() {
    ///     // Apply the time zone.
    /// }
    /// # });
    /// ```
    pub fn combobox<'u, V: PartialEq + Clone, T: Display>(
        &'u mut self,
        value: &'u mut V,
        options: &'u [(V, T)],
    ) -> Element<'u, 'a, Combobox<'u, V, T>> {
        self.combobox_of(Chosen::One(value), options)
    }

    /// A combobox for several options. The chosen ones are shown in the field, each with a
    /// button that removes it, and `values` holds their values in the order they were chosen.
    /// Choosing an option again removes it, the list stays open, and Backspace in the empty
    /// field removes the last one.
    ///
    /// The field is 240 wide unless you set a [width](Element::w), and grows taller as the
    /// options wrap.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut tags = vec!["bug"];
    /// # fui::doctest::show(move |ui| {
    /// let all = [("bug", "Bug"), ("docs", "Documentation"), ("perf", "Performance")];
    /// if ui.multi_combobox(&mut tags, &all).placeholder("Add labels").changed() {
    ///     // Save the labels.
    /// }
    /// # });
    /// ```
    pub fn multi_combobox<'u, V: PartialEq + Clone, T: Display>(
        &'u mut self,
        values: &'u mut Vec<V>,
        options: &'u [(V, T)],
    ) -> Element<'u, 'a, Combobox<'u, V, T>> {
        self.combobox_of(Chosen::Many(values), options)
    }

    fn combobox_of<'u, V: PartialEq + Clone, T: Display>(
        &'u mut self,
        value: Chosen<'u, V>,
        options: &'u [(V, T)],
    ) -> Element<'u, 'a, Combobox<'u, V, T>> {
        let combobox = Combobox {
            value,
            options,
            placeholder: 0..0,
            width: None,
            size: Size::Medium,
            off: (0, 0),
            created: None,
        };
        Element::new(self, combobox)
    }
}

#[cfg(test)]
mod tests;
