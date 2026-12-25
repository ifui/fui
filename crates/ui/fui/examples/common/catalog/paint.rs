//! 目录应用的绘制入口、渐变与自定义区域绘制。

use super::support::{CELLS_TAG, CUSTOM_TAG, WAVE_TAG};
use super::*;

impl App for Catalog {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        SHOWN.with_borrow_mut(Vec::clear);
        ui.scroll().fill().children(|ui| {
            ui.column().w_fill().px(28).py(24).children(|ui| {
                ui.column().gap(6).children(|ui| {
                    ui.title("FUI widget catalog");
                    ui.text(
                        "One widget per row; all drawn by FUI on the CPU, with no native controls.",
                    )
                    .muted();
                });
                self.rows(ui);
            });
        });
    }

    fn paint(&mut self, tag: u32, frame: &mut Frame<'_>, rect: Rect) {
        match tag {
            CUSTOM_TAG => {}
            WAVE_TAG => return self.paint_wave(frame, rect),
            CELLS_TAG => return self.paint_cells(frame, rect),
            _ => return,
        }
        // One column per pixel, so no banding.
        let steps = rect.w.ceil().max(2.0) as usize;
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let color = fui::Color::hex(0x2563eb).mix(fui::Color::hex(0xdb2777), t);
            let cell = Rect::new(rect.x + i as f32, rect.y, 1.0, rect.h);
            frame.rect(cell.intersect(rect), color);
        }
    }
}

impl Catalog {
    /// Bars two pixels apart, as tall as two sines multiplied, one of them moving with time.
    fn paint_wave(&self, frame: &mut Frame<'_>, rect: Rect) {
        let bars = (rect.w / 2.0) as usize;
        for i in 0..bars {
            let x = i as f32 / bars as f32;
            let moving = (x * 9.0 - self.wave_time * 2.0).sin() * (x * 53.0).sin();
            let level = moving * (1.0 - (2.0 * x - 1.0).abs());
            let h = (level.abs() * rect.h).max(1.0);
            let bar = Rect::new(rect.x + i as f32 * 2.0, rect.y + (rect.h - h) / 2.0, 1.0, h);
            frame.rect(bar, self.ink);
        }
    }

    /// A grid of cells, each as strong as a number made from its place and the version.
    fn paint_cells(&self, frame: &mut Frame<'_>, rect: Rect) {
        let (size, gap) = (12.0, 2.0);
        let (columns, rows) = (
            ((rect.w + gap) / (size + gap)) as u64,
            ((rect.h + gap) / (size + gap)) as u64,
        );
        for row in 0..rows {
            for column in 0..columns {
                let seed = (row * columns + column + 1) * (self.cells_version * 2 + 1);
                let mixed = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
                let mixed = (mixed ^ (mixed >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
                let level = (mixed >> 61) as f32 / 7.0;
                let (x, y) = (column as f32 * (size + gap), row as f32 * (size + gap));
                let cell = Rect::new(rect.x + x, rect.y + y, size, size);
                frame.rounded(cell, 2.0, self.ink.alpha(0.08 + 0.92 * level));
            }
        }
    }
}
