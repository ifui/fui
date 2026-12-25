//! 进度条的声明、宽度配置与绘制。

use super::*;

/// A progress bar, declared with [`Ui::progress`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// ui.progress(0.4).w(120).tooltip("40%");
/// # });
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Progress {
    /// `None` while the length of the work is unknown.
    pub(super) fraction: Option<f64>,
    pub(super) width: Sizing,
}

impl Element<'_, '_, Progress> {
    /// The width; a plain length is a fixed width.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.progress(0.25).w(112);
    /// # });
    /// ```
    pub fn w(self, width: impl Into<Sizing>) -> Self {
        let width = width.into();
        self.with(|p| p.width = width)
    }

    /// Takes the remaining width (the default).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().w_fill().gap(8).children(|ui| {
    ///     ui.text("Name");
    ///     ui.progress(0.5).w_fill();
    /// });
    /// # });
    /// ```
    pub fn w_fill(self) -> Self {
        self.w(Sizing::FILL)
    }
}

impl Widget for Progress {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let fraction = self.fraction;
        // Eases to a new value, from nothing once the length is known.
        let filled = (ui.ctx).animate(ui.peek_id(Kind::Canvas), 0, fraction.unwrap_or(0.0) as f32);
        // Where the moving part starts and ends, as shares of the bar.
        let (start, end) = match fraction {
            Some(_) => (0.0, filled),
            None => {
                let elapsed = (ui.ctx.now()).saturating_duration_since(ui.ctx.epoch).as_secs_f32();
                let start = (elapsed / SWEEP_SECONDS).fract() * (1.0 + SWEEP) - SWEEP;
                ui.ctx.repaint = true;
                (start.max(0.0), (start + SWEEP).min(1.0))
            }
        };
        let response = ui.canvas(self.width, TRACK).decoration().paint(|p| {
            let (w, h) = p.size();
            let theme = *p.theme();
            p.rounded(Rect::new(0.0, 0.0, w, h), h / 2.0, theme.muted);
            if end > start {
                // No narrower than its round ends, and within the bar.
                let fill = (w * (end - start)).max(h);
                let bar = Rect::new((w * start).min(w - fill).max(0.0), 0.0, fill, h);
                p.rounded(bar, h / 2.0, theme.accent);
            }
        });
        if let Some(&(id, node)) = ui.ctx.widgets.last() {
            let access = ui.describe(id, node, accesskit::Role::ProgressIndicator);
            access.numeric = fraction.map(|fraction| (fraction, 0.0, 1.0, None));
        }
        response
    }
}
