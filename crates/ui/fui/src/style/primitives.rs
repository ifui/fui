//! 基础尺寸原语：长度单位、尺寸规则、方向、对齐、内缩与四边距离。

/// A length in logical pixels.
///
/// # Examples
///
/// ```
/// use fui::Style;
///
/// let style = Style::row().gap(8).p(12.5);
/// assert_eq!((style.gap, style.padding.left), (8.0, 12.5));
/// ```
pub trait Length: Copy {
    /// Converts to logical pixels.
    fn px(self) -> f32;
}

impl Length for f32 {
    fn px(self) -> f32 {
        self
    }
}

impl Length for f64 {
    fn px(self) -> f32 {
        self as f32
    }
}

impl Length for i32 {
    fn px(self) -> f32 {
        self as f32
    }
}

impl Length for u32 {
    fn px(self) -> f32 {
        self as f32
    }
}

impl Length for usize {
    fn px(self) -> f32 {
        self as f32
    }
}

/// A sizing rule along one direction.
///
/// # Examples
///
/// ```
/// # use fui::Sizing;
/// # fui::doctest::show(move |ui| {
/// ui.row().w_fill().gap(8).children(|ui| {
///     ui.column().w(120).children(|ui| {
///         ui.text("Fixed 120");
///     });
///     ui.column().w(Sizing::Percent(0.25)).children(|ui| {
///         ui.text("A quarter");
///     });
///     ui.column().w(Sizing::Grow(2.0)).children(|ui| {
///         ui.text("The rest");
///     });
/// });
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sizing {
    /// Just fits the content.
    Fit,
    /// Fits the content, then takes a weighted share of the parent's remaining space.
    Grow(f32),
    /// A fixed size.
    Fixed(f32),
    /// A fraction (0–1) of the parent's content area.
    Percent(f32),
}

impl Sizing {
    /// Same as [`Sizing::Grow`] with weight 1.
    ///
    /// A parent sized to its content (the default) has no remaining space to give.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Sizing;
    /// # fui::doctest::show(move |ui| {
    /// ui.row().w_fill().children(|ui| {
    ///     ui.column().w(Sizing::FILL).children(|ui| {
    ///         ui.text("Takes the remaining width");
    ///     });
    ///     ui.button("OK");
    /// });
    /// # });
    /// ```
    pub const FILL: Sizing = Sizing::Grow(1.0);
}

/// A plain length is a fixed size.
impl<L: Length> From<L> for Sizing {
    fn from(length: L) -> Sizing {
        Sizing::Fixed(length.px())
    }
}

/// A layout direction.
///
/// # Examples
///
/// ```
/// use fui::{Direction, Style};
///
/// assert_eq!(Style::row().direction, Direction::Row);
/// assert_eq!(Style::column().direction, Direction::Column);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Left to right.
    Row,
    /// Top to bottom.
    Column,
    /// On top of each other.
    ///
    /// Children align individually, later ones on top. Fits the largest child.
    Stack,
}

/// Alignment of children along or across the layout direction.
///
/// `Between` applies only along it, and `Stretch` and `Baseline` only across it. Elsewhere they
/// act as `Start`. Across it, `Around` and `Evenly` center.
///
/// # Examples
///
/// ```
/// # use fui::{Align, Style};
/// let toolbar = Style::row().justify_between();
/// assert_eq!((toolbar.main, toolbar.cross), (Align::Between, Align::Center));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// Start.
    Start,
    /// Center.
    Center,
    /// End.
    End,
    /// Free space between the children, none at the ends.
    Between,
    /// Fills the cross size.
    Stretch,
    /// In a row, aligns first text baselines. A child without text aligns its bottom edge.
    Baseline,
    /// Equal space on both sides of each child, so the ends get half.
    Around,
    /// Equal space between the children and at both ends.
    Evenly,
}

/// Distances of an [absolute](Style::absolute) node from its parent's edges, in logical
/// pixels; each side is `None` when not set.
///
/// # Examples
///
/// ```
/// use fui::Style;
///
/// let badge = Style::row().absolute().top(-4).right(-4);
/// assert_eq!((badge.inset.top, badge.inset.left), (Some(-4.0), None));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Inset {
    /// From the left edge.
    pub left: Option<f32>,
    /// From the right edge.
    pub right: Option<f32>,
    /// From the top edge.
    pub top: Option<f32>,
    /// From the bottom edge.
    pub bottom: Option<f32>,
}

/// Four side distances in logical pixels.
///
/// # Examples
///
/// ```
/// use fui::{Edges, Style};
///
/// let padding = Edges {
///     top: 24.0,
///     ..Edges::xy(16, 8)
/// };
/// let page = Style::column().padding(padding);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Edges {
    /// Left.
    pub left: f32,
    /// Right.
    pub right: f32,
    /// Top.
    pub top: f32,
    /// Bottom.
    pub bottom: f32,
}

impl Edges {
    /// Returns edges with the same distance on all four sides.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Edges, Style};
    ///
    /// let style = Style::column().padding(Edges::all(16));
    /// assert_eq!(style.padding.left, 16.0);
    /// ```
    pub fn all(v: impl Length) -> Edges {
        let v = v.px();
        Edges {
            left: v,
            right: v,
            top: v,
            bottom: v,
        }
    }

    /// Returns edges with `x` on the left and right and `y` on the top and bottom.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Edges;
    ///
    /// let edges = Edges::xy(16, 8);
    /// assert_eq!((edges.left, edges.top), (16.0, 8.0));
    /// ```
    pub fn xy(x: impl Length, y: impl Length) -> Edges {
        let (x, y) = (x.px(), y.px());
        Edges {
            left: x,
            right: x,
            top: y,
            bottom: y,
        }
    }
}
