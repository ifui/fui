//! Layout and appearance styles. Lengths are logical pixels.

pub(crate) use fui_render::{Color, Corners};

pub use paint::{BorderStyle, BoxShadow, Gradient, Shadow};
pub(crate) use presets::{FOCUS_RING, ITEM_PADDING};
pub use primitives::{Align, Direction, Edges, Inset, Length, Sizing};
pub(crate) use transition::Look;

/// A node style, reusable with [`Ui::container`](crate::Ui::container).
///
/// [`Ui::row`](crate::Ui::row) and other containers take the same methods. New versions may add
/// fields, so end struct literals with `..Style::default()`.
///
/// # Examples
///
/// ```
/// # use fui::{Style, Theme};
/// fn toolbar(t: &Theme) -> Style {
///     Style::row()
///         .w_fill()
///         .px(16)
///         .py(8)
///         .gap(8)
///         .bg(t.surface)
///         .border(1, t.border)
///         .rounded(t.radius)
/// }
/// # fui::doctest::show(move |ui| {
/// let t = ui.theme();
/// ui.container(toolbar(&t)).children(|ui| {
///     ui.text("File");
///     ui.spacer();
///     ui.button("New");
/// });
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    /// Layout direction.
    pub direction: Direction,
    /// Width rule.
    pub width: Sizing,
    /// Height rule.
    pub height: Sizing,
    /// Minimum width, including padding. Wins over `max_width`.
    pub min_width: f32,
    /// Maximum width, including padding. Infinite by default.
    pub max_width: f32,
    /// Minimum height, including padding. Wins over `max_height`.
    pub min_height: f32,
    /// Maximum height, including padding. Infinite by default.
    pub max_height: f32,
    /// Padding.
    pub padding: Edges,
    /// Spacing between adjacent children.
    pub gap: f32,
    /// Alignment along the layout direction.
    pub main: Align,
    /// Alignment across the layout direction.
    pub cross: Align,
    /// Background color.
    pub background: Option<Color>,
    /// Gradient over the background color, inside a solid border.
    pub gradient: Option<Gradient>,
    /// Corner radii.
    pub radius: Corners,
    /// Border width and color.
    pub border: Option<(f32, Color)>,
    /// Whether the border is solid, dashed or dotted.
    pub border_style: BorderStyle,
    /// Whether children are clipped to the node.
    ///
    /// For sizing, see [`overflow_hidden`](Style::overflow_hidden).
    pub clip: bool,
    /// The outer shadow, with its vertical offset. `None` disables it.
    pub shadow: Option<Shadow>,
    /// The shadow's horizontal offset, ignored when `shadow` is `None`.
    pub shadow_offset_x: f32,
    /// Distance to grow the shadow on each side before blurring, ignored when `shadow` is `None`.
    /// Negative values shrink it.
    pub shadow_spread: f32,
    /// Focus ring outside the border: width and color.
    pub ring: Option<(f32, Color)>,
    /// Subtree opacity, 0–1.
    pub opacity: f32,
    /// Whether a row wraps when full. Lines are `gap_y`, or else `gap`, apart.
    pub wrap: bool,
    /// Minimum column width of a wrapping row. 0 keeps each child's own width.
    pub column_min: f32,
    /// Overrides the container's cross alignment. Vertical in a [stack](Direction::Stack).
    pub align_self: Option<Align>,
    /// Horizontal alignment in a [stack](Direction::Stack). Ignored elsewhere.
    pub justify_self: Option<Align>,
    /// Width to height ratio, applied to a side that would otherwise fit the content.
    pub aspect_ratio: Option<f32>,
    /// Horizontal gap, overriding `gap`.
    pub gap_x: Option<f32>,
    /// Vertical gap, overriding `gap`.
    pub gap_y: Option<f32>,
    /// Priority for keeping width in a narrow row, 0 by default. The lowest narrow first.
    pub layout_priority: f32,
    /// Grid column count. 0 leaves it to `column_min`.
    pub columns: u32,
    /// Grid columns spanned, capped at the column count. 1 by default.
    pub col_span: u32,
    /// Rightward and downward shift that does not move the space taken.
    pub offset: (f32, f32),
    /// Space outside the node, kept from its neighbors and its parent's edges. Negative margins
    /// pull them closer.
    pub margin: Edges,
    /// Taken out of the parent's layout and placed in it by [`inset`](Style::inset). See
    /// [`absolute`](Style::absolute).
    pub absolute: bool,
    /// Distances from the parent's edges for an [absolute](Style::absolute) node; each side is
    /// `None` when not set.
    pub inset: Inset,
}

impl Default for Style {
    fn default() -> Style {
        Style {
            direction: Direction::Column,
            width: Sizing::Fit,
            height: Sizing::Fit,
            min_width: 0.0,
            max_width: f32::INFINITY,
            min_height: 0.0,
            max_height: f32::INFINITY,
            padding: Edges::default(),
            gap: 0.0,
            main: Align::Start,
            cross: Align::Start,
            background: None,
            gradient: None,
            radius: Corners::all(0.0),
            border_style: BorderStyle::Solid,
            border: None,
            clip: false,
            shadow: None,
            shadow_offset_x: 0.0,
            shadow_spread: 0.0,
            ring: None,
            opacity: 1.0,
            wrap: false,
            column_min: 0.0,
            align_self: None,
            justify_self: None,
            aspect_ratio: None,
            gap_x: None,
            gap_y: None,
            layout_priority: 0.0,
            columns: 0,
            col_span: 1,
            offset: (0.0, 0.0),
            margin: Edges::default(),
            absolute: false,
            inset: Inset::default(),
        }
    }
}

// Style 的构建方法按职责分模块：尺寸、间距、对齐、流式布局与视觉样式。
mod alignment;
mod conditional;
mod flow;
mod layout_init;
mod paint;
mod presets;
mod primitives;
mod sizing;
mod spacing;
mod transition;
mod visual;
