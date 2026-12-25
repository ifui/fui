//! 画布、波形与自定义区域绘制区块。

use super::support::*;
use super::*;

impl Catalog {
    pub(super) fn custom(&mut self, ui: &mut Ui<'_>) {
        group(ui, "Custom drawing");
        row(ui, "ui.canvas", "Canvas: draw with Painter", |ui| {
            ui.canvas(400, 56).paint(|p| {
                let (w, h) = p.size();
                let accent = p.theme().accent;
                let values = [0.42, 0.7, 0.55, 0.9, 0.35, 0.62, 0.8, 0.48];
                // Bars with gaps between them, touching both edges of the canvas.
                let gap = 8.0;
                let bar = (w + gap) / values.len() as f32 - gap;
                for (i, v) in values.iter().enumerate() {
                    let rect = Rect::new(i as f32 * (bar + gap), h - v * h, bar, v * h);
                    p.rounded(rect, 4.0, accent);
                }
            });
        });
        row(ui, "ui.canvas", "Lines, circles, icons and text", |ui| {
            ui.canvas(400, 56).paint(|p| {
                let t = *p.theme();
                p.line((4.0, 28.0), (120.0, 28.0), 2.0, t.border_strong);
                p.circle((164.0, 28.0), 20.0, 2.0, t.accent);
                p.icon(
                    IconName::Star,
                    Rect::new(212.0, 16.0, 24.0, 24.0),
                    t.foreground,
                );
                p.text(
                    Font::ui(14.0),
                    (260.0, 19.0),
                    "Drawn text",
                    t.muted_foreground,
                );
            });
        });
        row(
            ui,
            "ui.custom_area",
            "Custom widget: drawn in App::paint",
            |ui| {
                // `App::paint` gets the tag back and draws into the area.
                ui.custom_area(CUSTOM_TAG, 400, 24);
            },
        );
        row(ui, "ui.custom_area", "Animated: a waveform", |ui| {
            // `App::paint` draws 200 bars straight into the frame; none of them is a widget.
            self.ink = ui.theme().accent;
            ui.custom_area(WAVE_TAG, 400, 56);
            let now = ui.elapsed().as_secs_f32();
            if self.wave_playing {
                // The wave moves with the clock, and asks for the next frame only while playing.
                self.wave_time += now - self.wave_seen;
                ui.request_repaint();
            }
            self.wave_seen = now;
            let label = if self.wave_playing { "Pause" } else { "Play" };
            if ui.button(label).small().clicked() {
                self.wave_playing = !self.wave_playing;
            }
        });
        row(
            ui,
            "ui.custom_area",
            "Drawn again only when the data changes",
            |ui| {
                // With a revision, the area is repainted only when the number changes.
                ui.custom_area(CELLS_TAG, 400, 64).revision(self.cells_version);
                if ui.button("Shuffle").small().clicked() {
                    self.cells_version += 1;
                }
            },
        );
    }
}
