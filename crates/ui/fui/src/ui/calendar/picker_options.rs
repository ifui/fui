//! 单日期控件的选项构建器：为 `Calendar` 与 `DatePicker` 提供禁用日期、禁用星期、范围限制、占位与宽度设置。

use super::*;

impl Element<'_, '_, Calendar<'_>> {
    /// Disables these dates: they are dimmed and cannot be chosen.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Date;
    ///
    /// let holidays = [Date::new(2026, 12, 25).unwrap()];
    /// # let mut day = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.calendar(&mut day).disabled_dates(&holidays);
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
    /// # let mut day = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.calendar(&mut day).disabled_weekdays(&[5, 6]);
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
    /// # let mut start = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.calendar(&mut start).min(Date::today());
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
    /// # let mut sent = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.calendar(&mut sent).max(Date::today());
    /// # });
    /// ```
    pub fn max(self, date: Date) -> Self {
        self.with(|c| c.limits.max = Some(date))
    }
}

impl Element<'_, '_, DatePicker<'_>> {
    /// Disables these dates: they are dimmed and cannot be chosen.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Date;
    ///
    /// let holidays = [Date::new(2026, 12, 25).unwrap()];
    /// # let mut day = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_picker(&mut day).disabled_dates(&holidays);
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
    /// # let mut day = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_picker(&mut day).disabled_weekdays(&[5, 6]);
    /// # });
    /// ```
    pub fn disabled_weekdays(self, weekdays: &[u8]) -> Self {
        let off = mask(weekdays);
        self.with(|p| p.limits.weekdays = off)
    }

    /// The text shown without a date, by default the [`Locale`](crate::Locale)'s "Pick a date".
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut deadline = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_picker(&mut deadline).placeholder("No deadline");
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
    /// # let mut delivery = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_picker(&mut delivery).min(Date::today().add_days(2));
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
    /// # let mut issued = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_picker(&mut issued).max(Date::today());
    /// # });
    /// ```
    pub fn max(self, date: Date) -> Self {
        self.with(|p| p.limits.max = Some(date))
    }

    /// The width; a plain length is a fixed width. By default it fits a date and the placeholder.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut date = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.date_picker(&mut date).w(200);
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
    /// # let mut date = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.column().w(240).children(|ui| {
    ///     ui.date_picker(&mut date).w_fill();
    /// });
    /// # });
    /// ```
    pub fn w_fill(self) -> Self {
        self.w(Sizing::FILL)
    }
}
