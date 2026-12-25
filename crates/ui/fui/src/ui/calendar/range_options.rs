//! 日期区间控件的选项构建器：为 `CalendarRange` 与 `DateRangePicker` 提供禁用日期、禁用星期、范围限制、占位与宽度设置。

use super::*;

impl Element<'_, '_, CalendarRange<'_>> {
    /// Disables these dates: they are dimmed and cannot be chosen. Neither end of a range can be one, though a range may reach
    /// across it.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Date;
    ///
    /// let holidays = [Date::new(2026, 12, 25).unwrap()];
    /// # let mut stay = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.calendar_range(&mut stay).disabled_dates(&holidays);
    /// # });
    /// ```
    pub fn disabled_dates(self, dates: &[Date]) -> Self {
        let days = note_dates(self.ui, dates);
        self.with(|c| c.limits.days = days)
    }

    /// Disables these days of every week, numbered as [`Date::weekday`] does: Monday is 0.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut stay = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.calendar_range(&mut stay).disabled_weekdays(&[5, 6]);
    /// # });
    /// ```
    pub fn disabled_weekdays(self, weekdays: &[u8]) -> Self {
        let off = mask(weekdays);
        self.with(|c| c.limits.weekdays = off)
    }

    /// The earliest choosable day. Earlier days are dimmed.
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
    pub fn min(self, date: Date) -> Self {
        self.with(|c| c.limits.min = Some(date))
    }

    /// The latest choosable day. Later days are dimmed.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Date;
    /// # let mut period = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.calendar_range(&mut period).max(Date::today());
    /// # });
    /// ```
    pub fn max(self, date: Date) -> Self {
        self.with(|c| c.limits.max = Some(date))
    }
}

impl Element<'_, '_, DateRangePicker<'_>> {
    /// Disables these dates: they are dimmed and cannot be chosen. Neither end of a range can be one, though a range may reach
    /// across it.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Date;
    ///
    /// let holidays = [Date::new(2026, 12, 25).unwrap()];
    /// # let mut stay = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_range_picker(&mut stay).disabled_dates(&holidays);
    /// # });
    /// ```
    pub fn disabled_dates(self, dates: &[Date]) -> Self {
        let days = note_dates(self.ui, dates);
        self.with(|p| p.limits.days = days)
    }

    /// Disables these days of every week, numbered as [`Date::weekday`] does: Monday is 0.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut stay = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_range_picker(&mut stay).disabled_weekdays(&[5, 6]);
    /// # });
    /// ```
    pub fn disabled_weekdays(self, weekdays: &[u8]) -> Self {
        let off = mask(weekdays);
        self.with(|p| p.limits.weekdays = off)
    }

    /// The text shown without a range, by default the [`Locale`](crate::Locale)'s "Pick a date
    /// range".
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut period = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_range_picker(&mut period).placeholder("Any time");
    /// # });
    /// ```
    pub fn placeholder(mut self, text: impl Display) -> Self {
        let range = self.ui.push_text(text);
        self.spec().placeholder = range;
        self
    }

    /// The earliest choosable day. Earlier days are dimmed.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Date;
    /// # let mut trip = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_range_picker(&mut trip).min(Date::today());
    /// # });
    /// ```
    pub fn min(self, date: Date) -> Self {
        self.with(|p| p.limits.min = Some(date))
    }

    /// The latest choosable day. Later days are dimmed.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Date;
    /// # let mut period = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_range_picker(&mut period).max(Date::today());
    /// # });
    /// ```
    pub fn max(self, date: Date) -> Self {
        self.with(|p| p.limits.max = Some(date))
    }

    /// The width; a plain length is a fixed width. By default it fits a range and the
    /// placeholder.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut period = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_range_picker(&mut period).w(280);
    /// # });
    /// ```
    pub fn w(self, width: impl Into<Sizing>) -> Self {
        let width = width.into();
        self.with(|p| p.width = Some(width))
    }

    /// Takes the remaining width.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut period = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.column().w(320).children(|ui| {
    ///     ui.date_range_picker(&mut period).w_fill();
    /// });
    /// # });
    /// ```
    pub fn w_fill(self) -> Self {
        self.w(Sizing::FILL)
    }
}
