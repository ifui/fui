//! Widget responses, the [`Widget`] trait and [`Element`], which places widgets.

use std::fmt::Display;

use std::ops::Range;

use fui_render::Rect;

use super::{Kind, Ui};

use crate::id::Id;

use crate::input::Shortcut;

use crate::style::{Align, Edges, Inset, Length, Style};

/// Forwards margin and absolute position methods to [`Style`], kept for the widget's box.
macro_rules! placed {
    ($($name:ident($($arg:ident: $ty:ty),*) => $example:literal;)*) => {
        $(
            #[doc = concat!("Same as [`Style::", stringify!($name), "`], for this widget.")]
            ///
            /// # Examples
            ///
            /// ```
            #[doc = concat!("# fui::doctest::show(move |ui| {\nui.row().size(120, 40).children(|ui| {\n    ui.badge(3)", $example, ";\n});\n# });")]
            /// ```
            pub fn $name(mut self, $($arg: $ty),*) -> Self {
                let style = Style {
                    margin: self.margin,
                    absolute: self.absolute,
                    inset: self.inset,
                    ..Style::default()
                }
                .$name($($arg),*);
                (self.margin, self.absolute, self.inset) = (style.margin, style.absolute, style.inset);
                self
            }
        )*
    };
}

mod access;
mod element_layout;
mod element_options;
mod element_result;
mod response;

/// A widget's interaction result.
///
/// # Examples
///
/// ```
/// # use fui::CursorIcon;
/// # fui::doctest::show(move |ui| {
/// let save = ui.button("Save").response();
/// if save.hovered() {
///     ui.set_cursor(CursorIcon::Pointer);
/// }
/// if save.clicked() {
///     // Save.
/// }
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Response {
    pub(crate) id: Id,
    pub(crate) last_rect: Rect,
    pub(crate) hovered: bool,
    pub(crate) pressed: bool,
    pub(crate) clicked: bool,
    /// A mouse press began on the widget in this pass.
    pub(crate) press_started: bool,
    pub(crate) clicks: u32,
    pub(crate) secondary_clicked: bool,
    pub(crate) middle_clicked: bool,
    pub(crate) focused: bool,
    pub(crate) lost_focus: bool,
    pub(crate) released: bool,
    /// Strength of the focus ring, 0 to 1: it fades in while focus is visible.
    pub(crate) ring: f32,
    pub(crate) changed: bool,
    pub(crate) submitted: bool,
    pub(crate) pasted: bool,
    /// The close button of an alert or a badge was pressed.
    pub(crate) closed: bool,
}

/// A widget that [`Ui::add`] can place.
///
/// # Examples
///
/// ```
/// use fui::{Response, Ui, Widget};
///
/// struct Tag(&'static str);
///
/// impl Widget for Tag {
///     fn show(self, ui: &mut Ui<'_>) -> Response {
///         ui.button(self.0).outline().small().response()
///     }
/// }
///
/// # fui::doctest::show(|ui| {
/// ui.add(Tag("Draft")).tooltip("Not published yet");
/// # });
/// ```
pub trait Widget {
    /// Declares the widget and returns its response.
    fn show(self, ui: &mut Ui<'_>) -> Response;
}

/// A widget being declared, returned by the widget methods of [`Ui`].
///
/// Chain settings; reading a result such as [`clicked`](Element::clicked), or ending the statement,
/// places it.
///
/// # Examples
///
/// ```
/// # use fui::IconName;
/// # let mut name = String::new();
/// # fui::doctest::show(move |ui| {
/// ui.text("Placed when the statement ends").muted();
/// if ui.button("Save").primary().disabled(name.is_empty()).clicked() {
///     // Save.
/// }
/// ui.button("Refresh").icon(IconName::Refresh).icon_only().tooltip("Refresh");
/// # });
/// ```
pub struct Element<'u, 'a, W: Widget> {
    pub(crate) ui: &'u mut Ui<'a>,
    widget: Option<W>,
    disabled: bool,
    /// Tab passes over it.
    skip_tab: bool,
    /// The window's maximize button.
    maximize: bool,
    /// A range of `strings`.
    pub(super) tooltip: Option<Range<u32>>,
    /// The shortcut shown after the tooltip.
    pub(super) tooltip_key: Option<Shortcut>,
    /// The accessible name, a range of `strings`.
    label: Option<Range<u32>>,
    aria_description: Option<Range<u32>>,
    /// What assistive technology is told the widget is and holds, where set.
    role: Option<accesskit::Role>,
    value: Option<Range<u32>>,
    range: Option<(f64, f64, f64, Option<f64>)>,
    /// Declared under its own id, so ids and `Ui::local` keys inside differ between instances.
    scoped: bool,
    /// Cross-axis alignment, and horizontal alignment in a stack.
    align_self: Option<Align>,
    justify_self: Option<Align>,
    /// Layout priority, grid column span and offset.
    layout_priority: Option<f32>,
    col_span: Option<u32>,
    offset: Option<(f32, f32)>,
    margin: Edges,
    absolute: bool,
    inset: Inset,
}
