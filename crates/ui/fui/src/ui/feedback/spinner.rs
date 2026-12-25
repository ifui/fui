//! 旋转加载指示器（Spinner）：声明、尺寸构建器、辐条动画绘制与进度语义。

use super::*;

pub(super) const SPOKES: usize = 8;
const TURNS_PER_SECOND: f32 = 1.0;

/// A spinner made by [`Ui::spinner`], set up through [`Element`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// ui.spinner().tooltip("Scanning");
/// # });
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Spinner {
    size: f32,
}

impl<'a> Ui<'a> {
    /// A spinner for work of unknown length. It redraws continuously.
    ///
    /// # Examples
    ///
    /// ```
    /// # let loading = true;
    /// # fui::doctest::show(move |ui| {
    /// if loading {
    ///     ui.row().gap(8).children(|ui| {
    ///         ui.spinner();
    ///         ui.text("Loading…");
    ///     });
    /// }
    /// # });
    /// ```
    pub fn spinner(&mut self) -> Element<'_, 'a, Spinner> {
        let size = self.ctx.theme.font_size + 2.0;
        Element::new(self, Spinner { size })
    }

    pub(in crate::ui) fn spinner_leaf(&mut self, size: f32, color: Color) {
        let elapsed = (self.ctx.now()).saturating_duration_since(self.ctx.epoch).as_secs_f32();
        let head = (elapsed * TURNS_PER_SECOND * SPOKES as f32).floor() as usize % SPOKES;
        self.canvas(size, size).decoration().paint(|p| {
            let c = size / 2.0;
            for i in 0..SPOKES {
                let angle = i as f32 / SPOKES as f32 * std::f32::consts::TAU;
                let (sin, cos) = angle.sin_cos();
                let at = |r: f32| (c + r * cos, c + r * sin);
                let age = (head + SPOKES - i) % SPOKES;
                let alpha = 1.0 - age as f32 / SPOKES as f32 * 0.85;
                p.line(
                    at(size * 0.22),
                    at(size * 0.45),
                    size * 0.1,
                    color.alpha(alpha),
                );
            }
        });
        self.ctx.repaint = true;
    }
}

impl Element<'_, '_, Spinner> {
    /// The side length in logical pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.spinner().size(32);
    /// # });
    /// ```
    pub fn size(self, size: impl crate::style::Length) -> Self {
        self.with(|s| s.size = size.px())
    }
}

impl Widget for Spinner {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.peek_id(Kind::Canvas);
        let color = ui.text_color.unwrap_or(ui.ctx.theme.muted_foreground);
        let response = ui.respond(id);
        ui.spinner_leaf(self.size, color);
        if let Some(&(_, node)) = ui.ctx.widgets.last() {
            ui.describe(id, node, accesskit::Role::ProgressIndicator);
        }
        response
    }
}
