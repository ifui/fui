//! Segmented control: a choice of exactly one among a few, shown side by side on a track along
//! which a card slides to the chosen segment.

mod item;

use std::fmt::Display;
use std::ops::Range;

use super::collapsible::REVEAL;
use super::tabs::{card, slide};
use super::toggle::INSET;
use super::{Element, IconSource, Kind, Response, Size, Ui, Widget};
use crate::element::Content;
use crate::id::Id;
use crate::input::KeySet;
use crate::style::Style;

/// What a control knows of its segments, kept from pass to pass: their order for the arrow keys,
/// and the selected one for its Tab stop and its card.
#[derive(Debug, Default)]
struct Segments {
    /// Enabled segments in order, of this pass so far and the previous one.
    items: Vec<Id>,
    last: Vec<Id>,
    /// The selected segment, of this pass so far and the previous one.
    selected: Option<Id>,
    was_selected: Option<Id>,
    /// The segment the arrow keys moved to this pass, selected when declared.
    target: Option<Id>,
}

/// A segmented control being declared, created by [`Ui::segmented`].
///
/// # Examples
///
/// ```
/// # let mut mode = "off";
/// # fui::doctest::show(move |ui| {
/// ui.segmented(&mut mode).small().children(|group| {
///     group.item("off", "Off");
///     group.item("on", "On");
/// });
/// # });
/// ```
#[must_use = "a segmented control is declared by `children`"]
pub struct Segmented<'u, 'a, V> {
    ui: &'u mut Ui<'a>,
    value: &'u mut V,
    size: Size,
    fill: bool,
    label: Option<Range<u32>>,
    aria_description: Option<Range<u32>>,
}

/// Declares the segments of a [`Segmented`] control, passed to the closure of
/// [`Segmented::children`].
pub struct SegmentedUi<'u, 'a, 'v, V> {
    ui: &'u mut Ui<'a>,
    value: &'u mut &'v mut V,
    size: Size,
    fill: bool,
    /// The card slides under the segments, which then draw no fill of their own.
    slides: bool,
    /// The whole control is disabled and dimmed, not just some segments.
    dimmed: bool,
    /// How much of a segment shows before the next one, which keeps a gap only after one.
    before: f32,
    changed: bool,
    segments: Box<Segments>,
}

/// One segment, declared with [`SegmentedUi::item`] and set up through [`Element`].
pub struct SegmentedItem<'g, 'v, V> {
    value: &'g mut &'v mut V,
    changed: &'g mut bool,
    before: &'g mut f32,
    segments: &'g mut Segments,
    choice: V,
    text: Range<u32>,
    icon: Option<IconSource>,
    icon_only: bool,
    badge: Range<u32>,
    hidden: bool,
    size: Size,
    fill: bool,
    slides: bool,
    dimmed: bool,
}

impl<V> std::fmt::Debug for Segmented<'_, '_, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Segmented").finish_non_exhaustive()
    }
}

impl<V> std::fmt::Debug for SegmentedUi<'_, '_, '_, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SegmentedUi").finish_non_exhaustive()
    }
}

impl<V> std::fmt::Debug for SegmentedItem<'_, '_, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SegmentedItem").finish_non_exhaustive()
    }
}

impl<'a> Ui<'a> {
    /// A segmented control: segments of which exactly one is chosen, as a set of radio buttons
    /// is, side by side on a track. Clicking a segment sets `value` to its value; a card slides
    /// to it. For a setting among a few options in a form; [`tabs`](Ui::tabs) switch pages, and
    /// [`toggle_group`](Ui::toggle_group) lets the choice be released.
    ///
    /// The control is one Tab stop: the chosen segment, or the first. Arrows choose the previous
    /// or next segment, wrapping and skipping disabled ones, and Home and End the ends.
    ///
    /// # Examples
    ///
    /// ```
    /// #[derive(PartialEq, Clone, Copy)]
    /// enum Input {
    ///     Off,
    ///     Native,
    ///     English,
    /// }
    /// # let mut input = Input::Native;
    /// # fui::doctest::show(move |ui| {
    /// let changed = ui.segmented(&mut input).aria_label("Input mode").children(|group| {
    ///     group.item(Input::Off, "Off");
    ///     group.item(Input::Native, "Native");
    ///     group.item(Input::English, "English");
    /// });
    /// if changed {
    ///     // Switch the input mode.
    /// }
    /// # });
    /// ```
    pub fn segmented<'u, V: PartialEq>(&'u mut self, value: &'u mut V) -> Segmented<'u, 'a, V> {
        Segmented {
            ui: self,
            value,
            size: Size::Medium,
            fill: false,
            label: None,
            aria_description: None,
        }
    }
}

impl<'a, V: PartialEq> Segmented<'_, 'a, V> {
    /// The small size.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut view = 0;
    /// # fui::doctest::show(move |ui| {
    /// ui.segmented(&mut view).small().children(|group| {
    ///     group.item(0, "Day");
    ///     group.item(1, "Week");
    /// });
    /// # });
    /// ```
    pub fn small(mut self) -> Self {
        self.size = Size::Small;
        self
    }

    /// The large size.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut view = 0;
    /// # fui::doctest::show(move |ui| {
    /// ui.segmented(&mut view).large().children(|group| {
    ///     group.item(0, "Day");
    ///     group.item(1, "Week");
    /// });
    /// # });
    /// ```
    pub fn large(mut self) -> Self {
        self.size = Size::Large;
        self
    }

    /// Takes the available width and shares it equally among the segments. By default each is
    /// as wide as its content.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut view = 0;
    /// # fui::doctest::show(move |ui| {
    /// ui.segmented(&mut view).w_fill().children(|group| {
    ///     group.item(0, "Day");
    ///     group.item(1, "Week");
    ///     group.item(2, "Month");
    /// });
    /// # });
    /// ```
    pub fn w_fill(mut self) -> Self {
        self.fill = true;
        self
    }

    /// Names the control for screen readers, as a form label would.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut theme = 0;
    /// # fui::doctest::show(move |ui| {
    /// ui.segmented(&mut theme).aria_label("Theme").children(|group| {
    ///     group.item(0, "Light");
    ///     group.item(1, "Dark");
    /// });
    /// # });
    /// ```
    pub fn aria_label(mut self, text: impl Display) -> Self {
        self.label = Some(self.ui.push_text(text));
        self
    }

    /// Tells assistive technology more than the name does, without drawing anything.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut theme = 0;
    /// # fui::doctest::show(move |ui| {
    /// ui.segmented(&mut theme).aria_description("Applies to every window").children(|group| {
    ///     group.item(0, "Light");
    ///     group.item(1, "Dark");
    /// });
    /// # });
    /// ```
    pub fn aria_description(mut self, text: impl Display) -> Self {
        self.aria_description = Some(self.ui.push_text(text));
        self
    }

    /// Declares the segments with `f`, and returns whether the choice changed this frame.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # let mut view = 0;
    /// # fui::doctest::show(move |ui| {
    /// ui.segmented(&mut view).children(|group| {
    ///     group.item(0, "List").icon(IconName::List).icon_only().tooltip("List");
    ///     group.item(1, "Images").icon(IconName::Image).icon_only().tooltip("Images");
    /// });
    /// # });
    /// ```
    pub fn children(mut self, f: impl FnOnce(&mut SegmentedUi<'_, 'a, '_, V>)) -> bool {
        let ui = self.ui;
        let t = ui.ctx.theme;
        let id = ui.next_id(Kind::Container);
        let key = id.with("segments");
        let mut segments = match ui.ctx.locals.remove(&key) {
            Some((kept, _)) => kept.downcast::<Segments>().unwrap_or_default(),
            None => Box::default(),
        };
        std::mem::swap(&mut segments.items, &mut segments.last);
        segments.items.clear();
        segments.was_selected = segments.selected.take();
        segments.target = ui.roving_focus(&segments.last, true);
        let style = Style::stack().h(self.size.height(&t)).p(INSET);
        let style = style.bg(t.muted).rounded(t.radius).dimmed(&t, ui.disabled);
        let node = ui.open(if self.fill { style.w_fill() } else { style }, Content::Box);
        // Laid out as a widget, for where the card goes; it takes no input itself.
        ui.ctx.widgets.push((id, node));
        let at = segments.was_selected.and_then(|item| slide(ui, id, item, INSET, 0.0));
        if let Some((x, w, h)) = at {
            ui.leaf(card(&t).w(w).h(h).offset(x, 0), (0.0, 0.0), Content::Box);
        }
        let items = ui.ctx.access.len();
        // Each segment keeps the gap before it, so that one hiding takes its gap along.
        let row = Style::row().h_fill().items_stretch();
        ui.open(if self.fill { row.w_fill() } else { row }, Content::Box);
        let dimmed = ui.disabled;
        let mut group = SegmentedUi {
            ui,
            value: &mut self.value,
            size: self.size,
            fill: self.fill,
            slides: at.is_some(),
            dimmed,
            before: 0.0,
            changed: false,
            segments,
        };
        f(&mut group);
        let SegmentedUi {
            ui,
            changed,
            segments,
            ..
        } = group;
        ui.ctx.tree.close();
        let frame = ui.ctx.frames;
        ui.ctx.locals.insert(key, (segments as Box<dyn std::any::Any>, frame));
        ui.ctx.tree.close();
        // The segments are its parts, so that a field names the whole.
        for access in &mut ui.ctx.access[items..] {
            access.owner.get_or_insert(id);
        }
        let access = ui.describe(id, node, accesskit::Role::RadioGroup);
        access.label = self.label.unwrap_or_default();
        access.description = self.aria_description.unwrap_or_default();
        changed
    }
}

impl<'a, 'v, V: PartialEq> SegmentedUi<'_, 'a, 'v, V> {
    /// A segment for `value`, named by `text`.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut zoom = 100;
    /// # fui::doctest::show(move |ui| {
    /// ui.segmented(&mut zoom).children(|group| {
    ///     group.item(50, "50%");
    ///     group.item(100, "100%");
    ///     group.item(200, "200%").disabled(true);
    /// });
    /// # });
    /// ```
    pub fn item(
        &mut self,
        value: V,
        text: impl Display,
    ) -> Element<'_, 'a, SegmentedItem<'_, 'v, V>> {
        let text = self.ui.push_text(text);
        let segment = SegmentedItem {
            value: &mut *self.value,
            changed: &mut self.changed,
            before: &mut self.before,
            segments: &mut self.segments,
            choice: value,
            text,
            icon: None,
            icon_only: false,
            badge: 0..0,
            hidden: false,
            size: self.size,
            fill: self.fill,
            slides: self.slides,
            dimmed: self.dimmed,
        };
        Element::new(&mut *self.ui, segment)
    }
}

impl<V: PartialEq> Element<'_, '_, SegmentedItem<'_, '_, V>> {}
