//! 工具提示（Tooltip）的构建器与延迟显隐逻辑，以及悬停提示的定位与绘制。

use super::*;

/// How long the pointer rests on a widget before its tooltip shows.
const TOOLTIP_DELAY: Duration = Duration::from_millis(100);

/// The widest a tooltip grows before its text wraps.
const TOOLTIP_WIDTH: f32 = 320.0;

/// After a tooltip, how long the next one shows without that wait: moving along a toolbar
/// names each button at once.
const TOOLTIP_WARM: Duration = Duration::from_millis(500);

/// A tooltip being set up, created by [`Ui::tooltip_with`] and shown when dropped, after its settings
/// are chained. It holds the [`Ui`] until then, so finish the statement before drawing more.
///
/// # Examples
///
/// ```
/// # use fui::Side;
/// # fui::doctest::show(move |ui| {
/// let save = ui.button("Save").response();
/// ui.tooltip_with(&save, "Writes the file").side(Side::Top);
/// # });
/// ```
pub struct Tooltip<'u, 'a> {
    ui: &'u mut Ui<'a>,
    target: Response,
    focus_trigger: Option<Response>,
    text: Range<u32>,
    side: Side,
    align: Align,
    delay: Option<Duration>,
    key: Option<Shortcut>,
}

impl<'u, 'a> Tooltip<'u, 'a> {
    pub(in crate::ui) fn new(ui: &'u mut Ui<'a>, target: Response, text: Range<u32>) -> Self {
        Tooltip {
            ui,
            target,
            focus_trigger: None,
            text,
            side: Side::Bottom,
            align: Align::Start,
            delay: None,
            key: None,
        }
    }

    /// The side of the widget to appear on, below by default. Without room there, it appears
    /// on the opposite side.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Side;
    /// # fui::doctest::show(move |ui| {
    /// let save = ui.button("Save").response();
    /// ui.tooltip_with(&save, "Writes the file").side(Side::Top);
    /// # });
    /// ```
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Where along that side: [`Align::Start`] lines it up with the start of the widget, the
    /// default, [`Align::Center`] centers it on it and [`Align::End`] lines up the ends.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Align;
    /// # fui::doctest::show(move |ui| {
    /// let save = ui.button("Save").response();
    /// ui.tooltip_with(&save, "Writes the file").align(Align::Center);
    /// # });
    /// ```
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// How long the pointer rests on the widget before the tooltip shows, 100 ms by default.
    /// A set delay applies to every showing; only the default keeps the quicker repeat after
    /// another tooltip.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::time::Duration;
    /// # fui::doctest::show(move |ui| {
    /// let save = ui.button("Save").response();
    /// ui.tooltip_with(&save, "Writes the file").delay(Duration::from_millis(600));
    /// # });
    /// ```
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = Some(delay);
        self
    }

    /// Uses a separate control's keyboard focus to show the tooltip at its original anchor.
    /// The anchor still triggers on hover. The tooltip text describes the control for assistive
    /// technology, unless it already has an explicit description. Declare both widgets first.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Side;
    /// # let mut sync = false;
    /// # fui::doctest::show(move |ui| {
    /// let label = ui.text("Sync").response();
    /// let control = ui.switch(&mut sync, "").aria_label("Sync").response();
    /// ui.tooltip_with(&label, "Keeps this device up to date")
    ///     .focus_trigger(&control)
    ///     .side(Side::Top);
    /// # });
    /// ```
    pub fn focus_trigger(mut self, control: &Response) -> Self {
        self.focus_trigger = (control.id != self.target.id).then_some(*control);
        self
    }

    /// Shows the content declared by `f` in the tooltip instead of its text, such as a title
    /// over a line that explains it. The text stays what assistive technology reads.
    ///
    /// Inside, text is small and the theme's grays are those of the tooltip, so that muted text,
    /// key caps and separators show on it as they do on the window. A tooltip goes as the
    /// pointer leaves its widget, so it is for content to read, and controls inside are
    /// disabled: content to click belongs in a [`hover_card`](Ui::hover_card). Returns the
    /// result of `f`, or `None` while the tooltip does not show.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let save = ui.button("Save").response();
    /// ui.tooltip_with(&save, "Save: writes the file to disk").children(|ui| {
    ///     ui.text("Save").font_medium();
    ///     ui.text("Writes the file to disk");
    /// });
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
        // Shown here, not when dropped.
        std::mem::ManuallyDrop::new(self).show(Style::column().gap(2), |ui| {
            let theme = ui.ctx.theme.on_tooltip();
            ui.with_theme(theme, |ui| {
                ui.text_size = Some(ui.ctx.theme.font_size_sm);
                let outer = std::mem::replace(&mut ui.disabled, true);
                let result = f(ui);
                ui.disabled = outer;
                result
            })
        })
    }

    fn show<R>(&mut self, style: Style, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
        self.ui.tooltip_layer(
            (&self.target, self.focus_trigger.as_ref()),
            self.text.clone(),
            (self.side, self.align, self.delay),
            style,
            f,
        )
    }
}

impl Drop for Tooltip<'_, '_> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let (text, key) = (self.text.clone(), self.key);
            self.show(Style::row().gap(8), |ui| {
                let t = ui.ctx.theme;
                ui.text_from(text).text_sm().text_color(t.tooltip_foreground);
                if let Some(key) = key {
                    ui.widget_text(key).text_sm().text_color(t.tooltip_foreground.alpha(0.6));
                }
            });
        }
    }
}

impl<'a> Ui<'a> {
    pub(in crate::ui) fn tooltip_range(
        &mut self,
        target: &Response,
        text: Range<u32>,
        key: Option<Shortcut>,
    ) {
        let mut tooltip = Tooltip::new(self, *target, text);
        tooltip.key = key;
    }

    /// The tooltip of `target`, described to assistive technology by `text`, laid out by `style`
    /// around what `f` declares while it shows; `place` is its side, alignment and delay.
    fn tooltip_layer<R>(
        &mut self,
        (target, focus_trigger): (&Response, Option<&Response>),
        text: Range<u32>,
        (side, align, delay): (Side, Align, Option<Duration>),
        style: Style,
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> Option<R> {
        if self.inert && focus_trigger.is_some() {
            return None;
        }
        let control = focus_trigger.unwrap_or(target);
        if focus_trigger.is_some()
            && !self.disabled
            && !self.ctx.widgets.iter().any(|&(id, _)| id == target.id)
            && let Some(label) = self.ctx.access.iter().rev().find(|a| {
                a.id == target.id
                    && matches!(a.role, accesskit::Role::Label | accesskit::Role::Heading)
            })
        {
            self.ctx.tooltip_labels.push((target.id, label.node));
        }
        let ctx = &mut *self.ctx;
        if let Some(access) = ctx.access.iter_mut().rev().find(|a| a.is_of(control.id)) {
            access.tooltip = text;
        }
        let now = ctx.now();
        let closer = match focus_trigger {
            Some(control) => target.id.with(("tooltip focus", control.id)),
            None => target.id.with("tooltip"),
        };
        let keyboard = ctx.focus_visible
            && ctx.has_focus(control.id)
            && (focus_trigger.is_none() || ctx.focus_target(control.id).is_some());
        let hovered = target.hovered || ctx.hot_tooltip == Some(target.id);
        if ctx.tooltip_hidden == Some(closer) && !hovered && !keyboard {
            ctx.tooltip_hidden = None;
        }
        let escaped = ctx.is_top_closer(closer) && ctx.input.keys.contains(&Key::Escape);
        let activated = focus_trigger.is_some() && keyboard && ctx.keyboard_activation == ctx.focus;
        if escaped || target.clicked || control.clicked || activated {
            ctx.tooltip_hidden = Some(closer);
        }
        let hidden = ctx.tooltip_hidden == Some(closer);
        let resting = hovered && !ctx.input.down && !ctx.tooltip_pressed;
        let wait = delay.unwrap_or(TOOLTIP_DELAY);
        let rested = resting
            && ctx.hot_since.is_some_and(|since| {
                // A delay too long for the clock never comes due.
                let at = since.checked_add(wait);
                // Moving along a toolbar after another tooltip skips the default wait.
                let warm = delay.is_none()
                    && ctx.tooltip_at.is_some_and(|shown| now < shown + TOOLTIP_WARM);
                let due = at.is_some_and(|at| now >= at);
                if let Some(at) = at.filter(|at| now < *at && !warm) {
                    ctx.wake_at(at);
                }
                due || warm
            });
        let anchor = if focus_trigger.is_some() {
            ctx.visible_anchor(target.id, keyboard || rested)
        } else {
            Some(target.last_rect)
        };
        let open = !hidden && anchor.is_some() && (keyboard || rested);
        if open {
            ctx.tooltip_at = Some(now);
        }
        let shown = self.float_shown(closer, open);
        if shown <= 0.0 {
            return None;
        }
        let t = self.ctx.theme;
        let style = style
            .max_w(t.wider(TOOLTIP_WIDTH))
            .padding(Edges::xy(8.0, 4.0))
            .bg(t.tooltip)
            .rounded(t.radius_sm)
            .opacity(shown);
        let place = Place::Anchored {
            anchor: anchor?,
            side,
            align,
        };
        let (result, id, node) = self.float_layer(place.following(target.id), style, false, f);
        if open {
            // Over everything, it takes Escape first, as in a dialog.
            self.ctx.register_closer_at(closer, node);
            self.describe(id, node, accesskit::Role::Tooltip);
        }
        Some(result)
    }
}
