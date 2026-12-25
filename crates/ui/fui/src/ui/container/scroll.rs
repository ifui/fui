//! 滚动容器的行为：末端吸附、双轴滚动、滚动条与对齐吸附。

use super::*;

impl<'u, 'a> Container<'u, 'a> {
    /// Keeps a scroll area at its end while it is there: the bottom, or the right of a horizontal
    /// area. Content added at the end stays in view, as in a chat or a log, until the user
    /// scrolls away, and follows again once they scroll back. The area starts at its end. Other
    /// containers ignore it.
    ///
    /// # Examples
    ///
    /// ```
    /// # let lines = vec!["Build started", "Compiling fui", "Finished"];
    /// # fui::doctest::show(move |ui| {
    /// ui.scroll().w_fill().h(160).stick_to_end().children(|ui| {
    ///     for line in &lines {
    ///         ui.text(line);
    ///     }
    /// });
    /// # });
    /// ```
    pub fn stick_to_end(mut self) -> Self {
        self.stick_to_end = true;
        self
    }

    /// Makes a scroll area scroll down and across at once, for content larger than it both ways,
    /// such as a sheet or a diagram. Its content sizes it neither way, and a trackpad or finger
    /// moves it diagonally. [`Ui::scroll_offset_x`](crate::Ui::scroll_offset_x) reads how far it
    /// is scrolled across. Other containers ignore it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.scroll().both_axes().w_fill().h(200).children(|ui| {
    ///     for row in 1..=40 {
    ///         ui.row().gap(8).children(|ui| {
    ///             for column in 1..=12 {
    ///                 ui.text(format_args!("R{row}C{column}")).w(64);
    ///             }
    ///         });
    ///     }
    /// });
    /// # });
    /// ```
    pub fn both_axes(mut self) -> Self {
        self.both_axes = true;
        self
    }

    /// Sets when the scrollbar of a scroll area shows: by default while the pointer is over the
    /// area and while it scrolls. Other containers ignore it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Scrollbar;
    /// # fui::doctest::show(move |ui| {
    /// // Shown while scrolling, or when the pointer reaches the edge to grab it.
    /// ui.scroll().w_fill().h(160).scrollbar(Scrollbar::Scroll).children(|ui| {
    ///     for n in 1..=50 {
    ///         ui.text(format_args!("Line {n}"));
    ///     }
    /// });
    /// # });
    /// ```
    pub fn scrollbar(mut self, show: Scrollbar) -> Self {
        self.setup.show = show;
        self
    }

    /// Keeps a strip of a scroll area for its scrollbar, so that the bar covers no content, and
    /// showing or hiding it moves nothing: for rows with buttons at their far edge. Other
    /// containers, and a [never shown](Scrollbar::Never) scrollbar, ignore it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # fui::doctest::show(move |ui| {
    /// ui.scroll().w_fill().h(160).scrollbar_gutter().children(|ui| {
    ///     for n in 1..=20 {
    ///         ui.row().w_fill().justify_between().children(|ui| {
    ///             ui.text(format_args!("Process {n}"));
    ///             ui.button("Remove").icon(IconName::Close).icon_only().tooltip("Remove");
    ///         });
    ///     }
    /// });
    /// # });
    /// ```
    pub fn scrollbar_gutter(mut self) -> Self {
        self.setup.gutter = true;
        self
    }

    /// Brings a scroll area to rest with a child's start at its start: once the user stops
    /// scrolling it, it glides to the nearest, as a carousel or a paged list does. Scrolling from
    /// code leaves it where it puts it. Other containers, and an area
    /// scrolling both ways, ignore it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.scroll().flex_row().w(320).gap(8).snap_start().children(|ui| {
    ///     for n in 1..=6 {
    ///         ui.column().size(240, 120).p(16).bg_muted().rounded_lg().children(|ui| {
    ///             ui.text(format_args!("Slide {n}"));
    ///         });
    ///     }
    /// });
    /// # });
    /// ```
    pub fn snap_start(mut self) -> Self {
        self.setup.snap = Some(Align::Start);
        self
    }

    /// Brings a scroll area to rest with a child's center at its center: once the user stops
    /// scrolling it, it glides to the nearest, as a carousel or a paged list does. Scrolling from
    /// code leaves it where it puts it. Other containers, and an area
    /// scrolling both ways, ignore it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.scroll().flex_row().w(320).gap(8).snap_center().children(|ui| {
    ///     for n in 1..=6 {
    ///         ui.column().size(240, 120).p(16).bg_muted().rounded_lg().children(|ui| {
    ///             ui.text(format_args!("Slide {n}"));
    ///         });
    ///     }
    /// });
    /// # });
    /// ```
    pub fn snap_center(mut self) -> Self {
        self.setup.snap = Some(Align::Center);
        self
    }

    /// Brings a scroll area to rest with a child's end at its end: once the user stops
    /// scrolling it, it glides to the nearest, as a carousel or a paged list does. Scrolling from
    /// code leaves it where it puts it. Other containers, and an area
    /// scrolling both ways, ignore it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.scroll().flex_row().w(320).gap(8).snap_end().children(|ui| {
    ///     for n in 1..=6 {
    ///         ui.column().size(240, 120).p(16).bg_muted().rounded_lg().children(|ui| {
    ///             ui.text(format_args!("Slide {n}"));
    ///         });
    ///     }
    /// });
    /// # });
    /// ```
    pub fn snap_end(mut self) -> Self {
        self.setup.snap = Some(Align::End);
        self
    }
}
