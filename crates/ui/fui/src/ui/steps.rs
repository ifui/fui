//! Steps: the stages of a task done one after another, such as the pages of a wizard.

mod item;

use std::fmt::{self, Debug, Display, Formatter};
use std::ops::Range;

use super::{Element, IconName, IconSource, Kind, Response, Ui, Widget};
use crate::element::Content;
use crate::style::Style;

/// The space between a step's marker and the line to the next step.
const LINE_GAP: f32 = 4.0;

/// Steps, declared with [`Ui::steps`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// ui.steps(1).children(|steps| {
///     steps.item("Account");
///     steps.item("Profile");
///     steps.item("Review");
/// });
/// # });
/// ```
#[must_use = "steps are declared by `children`"]
pub struct Steps<'u, 'a> {
    ui: &'u mut Ui<'a>,
    current: usize,
    vertical: bool,
}

/// Declares the steps of [`Steps`], passed to the closure of [`Steps::children`].
pub struct StepsUi<'u, 'a> {
    ui: &'u mut Ui<'a>,
    current: usize,
    vertical: bool,
    /// How many steps are declared so far.
    count: usize,
    /// The first node of the last step declared.
    last: Option<usize>,
}

/// One step, declared with [`StepsUi::item`] and set up through [`Element`].
#[derive(Debug)]
pub struct StepItem {
    title: Range<u32>,
    description: Option<Range<u32>>,
    icon: Option<IconSource>,
    failed: bool,
    state: State,
    /// Its place among the steps, from 0.
    index: usize,
    vertical: bool,
}

/// Where a step stands against the current one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Done,
    Current,
    Upcoming,
}

impl Debug for Steps<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Steps")
            .field("current", &self.current)
            .field("vertical", &self.vertical)
            .finish_non_exhaustive()
    }
}

impl Debug for StepsUi<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("StepsUi")
            .field("current", &self.current)
            .field("count", &self.count)
            .finish_non_exhaustive()
    }
}

impl<'a> Ui<'a> {
    /// The stages of a task done one after another, such as the pages of a wizard or the states
    /// of an order, in a row joined by lines. `current` is the index of the step being done, from
    /// 0: those before it show a check mark, and those after it are muted. Past the last step,
    /// every step is done.
    ///
    /// Screen readers read the steps as a list named "Steps" (translated by the
    /// [locale](crate::Locale)), the current one as the current step, and those done or failed
    /// by their name followed by "done" or "failed".
    ///
    /// Steps in a row take the width they need and are cut off where the row is too narrow for
    /// them: use [`vertical`](Steps::vertical) there.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut page = 0;
    /// # fui::doctest::show(move |ui| {
    /// ui.steps(page).children(|steps| {
    ///     steps.item("Account");
    ///     steps.item("Profile").description("Name and photo");
    ///     steps.item("Review");
    /// });
    /// if ui.button("Next").disabled(page == 3).clicked() {
    ///     page += 1;
    /// }
    /// # });
    /// ```
    pub fn steps(&mut self, current: usize) -> Steps<'_, 'a> {
        Steps {
            ui: self,
            current,
            vertical: false,
        }
    }
}

impl<'a> Steps<'_, 'a> {
    /// Lays the steps out in a column, each with its description beside it, as for a history
    /// or a narrow sidebar.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.steps(2).vertical().children(|steps| {
    ///     steps.item("Ordered").description("12 May, 09:14");
    ///     steps.item("Shipped").description("13 May, 17:40");
    ///     steps.item("Delivered");
    /// });
    /// # });
    /// ```
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Declares the steps with `f`, returning what it returns.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.steps(0).children(|steps| {
    ///     for name in ["Choose", "Pay", "Confirm"] {
    ///         steps.item(name);
    ///     }
    /// });
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut StepsUi<'_, 'a>) -> R) -> R {
        let Steps {
            ui,
            current,
            vertical,
        } = self;
        let t = ui.ctx.theme;
        let label = ui.push_text(ui.ctx.locale.steps);
        let id = ui.next_id(Kind::Container);
        let style = if vertical {
            Style::column().w_fill()
        } else {
            Style::row().w_fill().items_start().gap(t.spacing)
        };
        let node = ui.open(style, Content::Box);
        let (result, count, last) = ui.nested(id, |ui| {
            let mut steps = StepsUi {
                ui,
                current,
                vertical,
                count: 0,
                last: None,
            };
            let result = f(&mut steps);
            (result, steps.count, steps.last)
        });
        ui.ctx.tree.close();
        // In a column, each step draws the line down to the next: the last has none to draw to.
        if let (true, Some(first)) = (vertical, last) {
            let elements = &ui.ctx.elements[first..];
            if let Some(line) = elements.iter().position(|e| matches!(e, Content::Rule)) {
                ui.ctx.tree.nodes[first + line].style.background = None;
            }
        }
        let access = ui.describe(id, node, accesskit::Role::List);
        (access.label, access.size_of_set) = (label, Some(count));
        result
    }
}

impl<'a> StepsUi<'_, 'a> {
    /// A step named `text`, shown with its number, or a check mark once done.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.steps(1).children(|steps| {
    ///     steps.item("Upload");
    ///     steps.item("Process");
    /// });
    /// # });
    /// ```
    pub fn item(&mut self, text: impl Display) -> Element<'_, 'a, StepItem> {
        let index = self.count;
        self.count += 1;
        let state = match index.cmp(&self.current) {
            std::cmp::Ordering::Less => State::Done,
            std::cmp::Ordering::Equal => State::Current,
            std::cmp::Ordering::Greater => State::Upcoming,
        };
        let t = self.ui.ctx.theme;
        if index > 0 && !self.vertical {
            // The line from the step before, as far down as the middle of the markers.
            let line = if state == State::Upcoming {
                t.border
            } else {
                t.accent
            };
            let size = t.control_height_sm;
            let slot = Style::row().w_fill().min_w(t.spacing * 2.0).h(size).items_center();
            self.ui.open(slot, Content::Box);
            self.ui.leaf(
                Style::default().w_fill().h(1).bg(line),
                (0.0, 0.0),
                Content::Rule,
            );
            self.ui.ctx.tree.close();
        }
        let title = self.ui.push_text(text);
        self.last = Some(self.ui.ctx.tree.nodes.len());
        let step = StepItem {
            title,
            description: None,
            icon: None,
            failed: false,
            state,
            index,
            vertical: self.vertical,
        };
        Element::new(&mut *self.ui, step)
    }
}

impl Element<'_, '_, StepItem> {
    /// Muted text under the step's name, such as what it asks for or when it was done.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.steps(0).children(|steps| {
    ///     steps.item("Verify").description("We sent a code to your email");
    ///     steps.item("Done");
    /// });
    /// # });
    /// ```
    pub fn description(mut self, text: impl Display) -> Self {
        let range = self.ui.push_text(text);
        self.spec().description = Some(range);
        self
    }

    /// An icon in place of the step's number, or of its check mark once done.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # fui::doctest::show(move |ui| {
    /// ui.steps(1).children(|steps| {
    ///     steps.item("Sign in").icon(IconName::User);
    ///     steps.item("Pay").icon(IconName::CreditCard);
    /// });
    /// # });
    /// ```
    pub fn icon(self, icon: impl Into<IconSource>) -> Self {
        self.with(|step| step.icon = Some(icon.into()))
    }

    /// Marks the step as failed, in the danger color with a cross, as when a payment is declined
    /// on the current step.
    ///
    /// # Examples
    ///
    /// ```
    /// # let declined = true;
    /// # fui::doctest::show(move |ui| {
    /// ui.steps(1).children(|steps| {
    ///     steps.item("Cart");
    ///     steps.item("Payment").failed(declined);
    ///     steps.item("Confirmation");
    /// });
    /// # });
    /// ```
    pub fn failed(self, failed: bool) -> Self {
        self.with(|step| step.failed = failed)
    }
}
