//! `Ui` 上的日历控件构造入口（`calendar`、`date_picker`、`calendar_range`、`date_range_picker`）及其 `Widget` 实现。

use super::*;

impl<'a> Ui<'a> {
    /// A calendar of one month with `value` selected. Clicking a day sets `value`, and the
    /// arrow buttons change the month. While focused, the arrow keys move by a day or week, Home
    /// and End go to the ends of the week, and Page Up and Page Down move by a month.
    ///
    /// Today is marked with a dot. Names and the first weekday come from the [`Locale`](crate::Locale).
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Date;
    /// # let mut day = Some(Date::today());
    /// # fui::doctest::show(move |ui| {
    /// if ui.calendar(&mut day).changed() {
    ///     // Show the events of `day`.
    /// }
    /// # });
    /// ```
    pub fn calendar<'u>(
        &'u mut self,
        value: &'u mut Option<Date>,
    ) -> Element<'u, 'a, Calendar<'u>> {
        let calendar = Calendar {
            value,
            limits: Limits::default(),
        };
        Element::new(self, calendar)
    }

    /// A button showing `value` as `2026-03-09`. Clicking opens a [calendar](Ui::calendar), where
    /// choosing a day sets `value` and closes it. The calendar's keys work there; Enter keeps the
    /// selected day and Escape closes it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Date;
    /// # let mut birthday: Option<Date> = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_picker(&mut birthday).max(Date::today());
    /// if let Some(date) = birthday {
    ///     ui.text(format_args!("Born in {}", date.year()));
    /// }
    /// # });
    /// ```
    pub fn date_picker<'u>(
        &'u mut self,
        value: &'u mut Option<Date>,
    ) -> Element<'u, 'a, DatePicker<'u>> {
        let picker = DatePicker {
            value,
            limits: Limits::default(),
            placeholder: 0..0,
            width: None,
        };
        Element::new(self, picker)
    }
}

impl<'a> Ui<'a> {
    /// A calendar of one month for choosing a range of days. The first click chooses one end
    /// and the second the other, in either order, or one drag from one end to the other;
    /// `value` is set when both are chosen, to the earlier and the later day. Clicking the same
    /// day twice chooses that day alone.
    ///
    /// The days between the ends are tinted, and while the second day is awaited the range
    /// follows the pointer. While focused, the keys of a [calendar](Ui::calendar) move between
    /// days, Space or Enter chooses the day, and Escape gives up a range begun.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Date;
    /// # let mut stay: Option<(Date, Date)> = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.calendar_range(&mut stay);
    /// if let Some((arrival, departure)) = stay {
    ///     let nights = arrival.days_until(departure);
    ///     ui.text(format_args!("{nights} nights"));
    /// }
    /// # });
    /// ```
    pub fn calendar_range<'u>(
        &'u mut self,
        value: &'u mut Option<(Date, Date)>,
    ) -> Element<'u, 'a, CalendarRange<'u>> {
        let calendar = CalendarRange {
            value,
            limits: Limits::default(),
        };
        Element::new(self, calendar)
    }

    /// A button showing `value` as `2026-03-09 – 2026-03-15`. Clicking opens a
    /// [calendar for a range](Ui::calendar_range), which closes a moment after both ends are
    /// chosen.
    /// Escape closes it and leaves `value` as it was.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Date;
    /// # let mut period: Option<(Date, Date)> = None;
    /// # fui::doctest::show(move |ui| {
    /// if ui.date_range_picker(&mut period).max(Date::today()).changed() {
    ///     // Load the report for `period`.
    /// }
    /// # });
    /// ```
    pub fn date_range_picker<'u>(
        &'u mut self,
        value: &'u mut Option<(Date, Date)>,
    ) -> Element<'u, 'a, DateRangePicker<'u>> {
        let picker = DateRangePicker {
            value,
            limits: Limits::default(),
            placeholder: 0..0,
            width: None,
        };
        Element::new(self, picker)
    }
}

impl Widget for Calendar<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        month(ui, Pick::Day(self.value), self.limits, false).0
    }
}

impl Widget for CalendarRange<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        month(ui, Pick::Range(self.value), self.limits, false).0
    }
}

impl Widget for DatePicker<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        let pick = Pick::Day(self.value);
        picker(ui, pick, self.limits, self.placeholder, self.width)
    }
}

impl Widget for DateRangePicker<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        let pick = Pick::Range(self.value);
        picker(ui, pick, self.limits, self.placeholder, self.width)
    }
}
