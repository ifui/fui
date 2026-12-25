//! Containers and their style methods.

use fui_render::{Color, FontKind, FontWeight};

use super::scroll::{ScrollSetup, Scrollbar};

use super::text::InheritedFont;

use super::{Kind, OverlayPlace, Response, Ui};

use crate::element::Content;

use crate::layout::{MAX_SCALE, MIN_SCALE, Place, Transform, sanitize_scale, sanitize_translate};

use crate::motion::MotionEffect;

use crate::style::{Align, BoxShadow, Edges, Gradient, Length, Look, Sizing, Style};

use crate::theme::Theme;

/// Generates methods forwarding to [`Style`].
macro_rules! styled {
    ($($(#[$doc:meta])* $name:ident($($arg:ident: $ty:ty),*) => $example:literal;)*) => {
        $(
            #[doc = concat!("Same as [`Style::", stringify!($name), "`].")]
            ///
            /// # Examples
            ///
            /// ```
            #[doc = concat!("# fui::doctest::show(move |ui| {\nui.row()", $example, ".children(|ui| {\n    ui.text(\"Content\");\n});\n# });")]
            /// ```
            pub fn $name(mut self, $($arg: $ty),*) -> Self {
                self.style = self.style.$name($($arg),*);
                self
            }
        )*
    };
}

/// Rounds some corners with a theme radius, as the `rounded_sm` family does all of them.
macro_rules! themed_corners {
    ($($name:ident => $side:ident($radius:expr), $size:literal, $which:literal;)*) => {
        $(
            #[doc = concat!("Rounds ", $which, " with ", $size, ".")]
            ///
            /// # Examples
            ///
            /// ```
            #[doc = concat!("# fui::doctest::show(move |ui| {\nui.row().p(8).bg_muted().", stringify!($name), "().children(|ui| {\n    ui.text(\"Content\");\n});\n# });")]
            /// ```
            pub fn $name(self) -> Self {
                let radius: fn(&Theme) -> f32 = $radius;
                let radius = radius(&self.ui.ctx.theme);
                self.$side(radius)
            }
        )*
    };
}

mod appearance;
mod constructors;
mod decorations;
mod font;
mod interaction;
mod place;
mod scroll;
mod style;

#[derive(Debug, Clone, Copy)]
enum Mode {
    Plain,
    Scroll,
    Overlay(OverlayPlace),
}

/// A container being declared: chain style methods, then call [`children`](Container::children).
///
/// Dropped without `children`, it is placed empty.
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// ui.row().w_fill().px(16).py(8).gap(8).children(|ui| {
///     ui.heading("Files");
///     ui.spacer();
///     ui.button("New").primary();
/// });
/// # });
/// ```
pub struct Container<'u, 'a> {
    ui: &'u mut Ui<'a>,
    style: Style,
    mode: Mode,
    disabled: bool,
    text_color: Option<Color>,
    text_size: Option<f32>,
    line_height: Option<f32>,
    tabular_nums: Option<bool>,
    font: InheritedFont,
    /// Looks for hover, press and focus within.
    hover: Look,
    active: Look,
    focus: Look,
    /// A scroll area keeps to its end while there.
    stick_to_end: bool,
    both_axes: bool,
    setup: ScrollSetup,
    drag_window: bool,
    /// 2D scale and translation applied to the container's children.
    child_scale: f32,
    child_translate: (f32, f32),
    /// Grid column and row stretch weight ranges in `Tree::grid_weights`.
    col_weights: (u32, u32),
    row_weights: (u32, u32),
    placed: bool,
}

impl<'u, 'a> Container<'u, 'a> {
    fn new(ui: &'u mut Ui<'a>, style: Style, mode: Mode) -> Container<'u, 'a> {
        Container {
            ui,
            style,
            mode,
            disabled: false,
            text_color: None,
            text_size: None,
            line_height: None,
            tabular_nums: None,
            font: InheritedFont::default(),
            hover: Look::default(),
            active: Look::default(),
            focus: Look::default(),
            stick_to_end: false,
            both_axes: false,
            setup: ScrollSetup::default(),
            drag_window: false,
            child_scale: 1.0,
            child_translate: (0.0, 0.0),
            col_weights: (0, 0),
            row_weights: (0, 0),
            placed: false,
        }
    }
}

impl Drop for Container<'_, '_> {
    fn drop(&mut self) {
        if !self.placed && !std::thread::panicking() {
            self.place(|_| {}, false);
        }
    }
}
