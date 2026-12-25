//! Themes: choice by appearance, changes during a build, interaction in custom widgets and
//! transitions with their own motion.

use std::time::Duration;

use fui::{
    App, Appearance, Color, Context, Motion, MotionEffect, MotionEffects, Rect, TextScale, Theme,
    Ui,
};
use fui_test::{Harness, Setup};

/// Runs `app` in a 300 × 200 window with the light theme.
fn light<A: App>(app: A) -> Harness<A> {
    themed(Theme::light(), app)
}

/// Runs `app` in a 300 × 200 window with `theme` as it is, its transitions kept.
fn themed<A: App>(theme: Theme, app: A) -> Harness<A> {
    Harness::with(Setup::new().size(300, 200).theme(theme).motion(true), app)
}

/// The two themes without motion: a change shows at once.
fn still() -> (Theme, Theme) {
    let still = |theme: Theme| Theme {
        motion: 0.0,
        ..theme
    };
    (still(Theme::light()), still(Theme::dark()))
}

/// The pixel at `(x, y)`.
fn pixel<A: App>(harness: &Harness<A>, x: f32, y: f32) -> Color {
    let image = harness.snapshot();
    Color::hex(image.pixels[(y as u32 * image.width + x as u32) as usize] & 0x00ff_ffff)
}

/// The bottom left pixel.
fn corner<A: App>(harness: &Harness<A>) -> Color {
    pixel(harness, 0.0, harness.snapshot().height as f32 - 1.0)
}

mod appearance;
mod easing;
mod scaled;
mod scope;
mod springs;
mod tokens;
mod transitions;
mod typography;

#[derive(Default)]
struct Toggle {
    /// Switches to dark on the next build, without input.
    switch: bool,
    dark_at_top: bool,
    button: Rect,
}

impl App for Toggle {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.dark_at_top = ui.theme().is_dark();
        let button = ui.button("深色").response();
        self.button = button.rect();
        if button.clicked() || self.switch {
            ui.set_appearance(Appearance::Dark);
        }
    }
}
