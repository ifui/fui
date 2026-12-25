//! 双端范围滑块：声明、构建器与绘制交互。

use super::*;

/// A two-thumb slider, declared with [`Ui::range_slider`].
///
/// # Examples
///
/// ```
/// # let (mut low, mut high) = (20_u32, 80_u32);
/// # fui::doctest::show(move |ui| {
/// ui.range_slider(&mut low, &mut high, 0..=100).step(5).w(240);
/// # });
/// ```
#[derive(Debug)]
pub struct RangeSlider<'v, N> {
    low: &'v mut N,
    high: &'v mut N,
    range: RangeInclusive<N>,
    /// Greater than 0.
    step: Option<N>,
    width: Sizing,
    height: f32,
}

impl<'a> Ui<'a> {
    /// A two-thumb slider setting `low` and `high` within `range`.
    ///
    /// `low` never exceeds `high`. A track press moves the nearer thumb. Thumbs focus separately,
    /// use the keys of [`Ui::slider`] and stop at each other. The width fills by default.
    ///
    /// The values are written only when the user changes them.
    ///
    /// # Examples
    ///
    /// ```
    /// # let (mut min_price, mut max_price) = (100.0_f64, 400.0_f64);
    /// # fui::doctest::show(move |ui| {
    /// if ui.range_slider(&mut min_price, &mut max_price, 0.0..=1000.0).changed() {
    ///     // Filter the list again.
    /// }
    /// # });
    /// ```
    pub fn range_slider<'u, N: Num>(
        &'u mut self,
        low: &'u mut N,
        high: &'u mut N,
        range: RangeInclusive<N>,
    ) -> Element<'u, 'a, RangeSlider<'u, N>> {
        let slider = RangeSlider {
            low,
            high,
            range,
            step: None,
            width: Sizing::FILL,
            height: THUMB,
        };
        Element::new(self, slider)
    }
}

impl<N: Num> Element<'_, '_, RangeSlider<'_, N>> {
    /// Snaps both values to multiples of `step` from the range's start, with reachable endpoints.
    ///
    /// # Examples
    ///
    /// ```
    /// # let (mut from, mut to) = (9_u8, 17_u8);
    /// # fui::doctest::show(move |ui| {
    /// ui.range_slider(&mut from, &mut to, 0..=24).step(1);
    /// # });
    /// ```
    pub fn step(self, step: N) -> Self {
        self.with(|s| s.step = (step > N::from_f64(0.0)).then_some(step))
    }

    /// The width; a plain length is a fixed width.
    ///
    /// # Examples
    ///
    /// ```
    /// # let (mut from, mut to) = (2_u32, 4_u32);
    /// # fui::doctest::show(move |ui| {
    /// ui.range_slider(&mut from, &mut to, 1..=5).w(160);
    /// # });
    /// ```
    pub fn w(self, width: impl Into<Sizing>) -> Self {
        let width = width.into();
        self.with(|s| s.width = width)
    }

    /// Takes the remaining width (the default).
    ///
    /// # Examples
    ///
    /// ```
    /// # let (mut from, mut to) = (0.2_f32, 0.8_f32);
    /// # fui::doctest::show(move |ui| {
    /// ui.row().w_fill().gap(8).children(|ui| {
    ///     ui.text("Range");
    ///     ui.range_slider(&mut from, &mut to, 0.0..=1.0).w_fill();
    /// });
    /// # });
    /// ```
    pub fn w_fill(self) -> Self {
        self.w(Sizing::FILL)
    }

    /// Sets the minimum layout and pointer-target height in logical pixels. The track and both
    /// thumbs stay centered without growing. Heights below the thumb diameter (16), or non-finite
    /// heights, use the default height.
    ///
    /// # Examples
    ///
    /// ```
    /// # let (mut low, mut high) = (20_u8, 80_u8);
    /// # fui::doctest::show(move |ui| {
    /// ui.range_slider(&mut low, &mut high, 0..=100).min_h(40);
    /// # });
    /// ```
    pub fn min_h(self, height: impl Length) -> Self {
        self.with(|slider| slider.height = slider_height(height))
    }
}

impl<N: Num> Widget for RangeSlider<'_, N> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        let RangeSlider {
            low: low_target,
            high: high_target,
            range,
            step,
            width,
            height,
        } = self;
        let disabled = ui.disabled;
        let (lo, hi) = N::bounds(&range);
        let step = step.or_else(|| N::INTEGER.then(|| N::from_f64(1.0)));
        // Reversed values are read in ascending order, and written back so only on a user change.
        let previous = match (*low_target, *high_target) {
            (low, high) if low > high => (high, low),
            values => values,
        };
        let (mut low, mut high) = previous;
        // The low thumb uses the canvas id and the high one its own, so each takes focus.
        let id = ui.peek_id(Kind::Canvas);
        let upper = id.with("high");
        // For assistive technology, the two as one: the low thumb has the widget's own id.
        let whole = id.with("whole");
        let before = ui.respond(id);
        // Grab the nearer thumb; if they coincide, choose by the pointer's side.
        let pressing = !disabled && ui.ctx.input.pressed && ui.ctx.hot == Some(id);
        let pointer = ui.ctx.local_pointer_for(id).map(|(x, _)| x);
        let rect = ui.ctx.local_rect_of(id).unwrap_or(before.last_rect);
        if pressing && let Some(x) = pointer {
            let at = position_at(x, rect);
            let (low, high) = (fraction_of(low, lo, hi), fraction_of(high, lo, hi));
            let (to_low, to_high) = ((at - low).abs(), (high - at).abs());
            let grab_high = to_high < to_low || (to_high == to_low && at > high);
            ui.local_mut((id, "grabbed"), || false, |g| *g = grab_high);
        }
        let grab_high = ui.local((id, "grabbed"), || false);
        let (_, ring_low) = ui.take_focus(id, KEYS);
        if pressing && grab_high {
            ui.ctx.focus = Some(upper);
        }
        let (_, ring_high) = ui.take_focus(upper, KEYS);
        if !disabled {
            ui.grab(&before);
        }
        let focus = ui.ctx.focus.filter(|_| !disabled);
        let (on_low, on_high) = (focus == Some(id), focus == Some(upper));
        if on_low {
            low = nudged(ui, low, (lo, high), step);
        }
        if on_high {
            high = nudged(ui, high, (low, hi), step);
        }
        if before.pressed
            && let Some(x) = pointer
        {
            let value = value_at(x, rect, (lo, hi), step);
            if grab_high {
                high = value.clamp_to(low, hi);
            } else {
                low = value.clamp_to(lo, high);
            }
        }
        let (t_low, t_high) = (fraction_of(low, lo, hi), fraction_of(high, lo, hi));
        let held = before.hovered || before.pressed;
        let hover_low = ui.ctx.fade(id, 0, held && !grab_high, 1.0);
        let hover_high = ui.ctx.fade(upper, 0, held && grab_high, 1.0);
        let around = ui.open(Style::column().w(width).h(height), Content::Box);
        let mut response = slider_canvas(ui, width, height).paint(|p| {
            let (track, accent) = slider_track(p, disabled);
            let (x_low, x_high) = (thumb_x(t_low, track.w), thumb_x(t_high, track.w));
            p.rect(Rect::new(x_low, track.y, x_high - x_low, TRACK), accent);
            let mut thumbs = [
                (x_low, ring_low, hover_low),
                (x_high, ring_high, hover_high),
            ];
            if !grab_high {
                thumbs.swap(0, 1);
            }
            for (x, ring, hover) in thumbs {
                thumb(p, x, accent, ring, hover);
            }
        });
        if let Some(&(_, node)) = ui.ctx.widgets.last() {
            ui.focus_order(id, node);
            ui.focus_order(upper, node);
            let step = step.map(Num::to_f64);
            let locale = ui.ctx.locale;
            let ends = [
                (
                    id,
                    locale.minimum,
                    (low.to_f64(), lo.to_f64(), high.to_f64(), step),
                ),
                (
                    upper,
                    locale.maximum,
                    (high.to_f64(), low.to_f64(), hi.to_f64(), step),
                ),
            ];
            for (thumb, name, numeric) in ends {
                let name = ui.push_text(name);
                let access = ui.describe(thumb, node, accesskit::Role::Slider);
                (access.label, access.owner) = (name, Some(whole));
                access.numeric = Some(numeric);
                access.disabled = disabled;
            }
        }
        ui.ctx.tree.close();
        // After its thumbs, so that what is said of the widget goes to the whole.
        let group = ui.describe(whole, around, accesskit::Role::Group);
        (group.owner, group.disabled) = (Some(id), disabled);
        response.changed = !low.same(previous.0) || !high.same(previous.1);
        if response.changed {
            (*low_target, *high_target) = (low, high);
        }
        response
    }
}
