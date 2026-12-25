//! The FUI icon set: line icons on a 24 × 24 grid, stroked 2 units wide with round caps and
//! joins.
//!
//! Every icon is plain geometry made of [`Shape`]s, so any renderer can draw it. With the `std`
//! feature, on by default, [`IconName::to_svg`] writes an icon as SVG. The crate has no
//! dependencies and, without `std`, supports `no_std`.
//!
//! # Examples
//!
//! ```
//! use fui_icons::{IconName, Shape};
//!
//! for shape in &IconName::Folder.shapes() {
//!     match shape {
//!         Shape::Line { from, to } => println!("line from {from:?} to {to:?}"),
//!         Shape::Circle { center, radius } => println!("circle at {center:?}, radius {radius}"),
//!         Shape::Arc { center, radius, start, end } => {
//!             println!("arc at {center:?}, radius {radius}, from {start}° to {end}°")
//!         }
//!     }
//! }
//! ```
#![no_std]

#[cfg(feature = "std")]
extern crate std;

mod category;
mod draw;
mod names;
mod place;
mod shape;
#[cfg(feature = "std")]
mod svg;
mod table;

pub use category::Category;
pub use names::IconName;
pub use place::Placement;
pub use shape::Shape;
pub use table::Shapes;

/// The side length of the grid the icons are drawn on.
pub const GRID: f32 = 24.0;

/// The stroke width, in grid units.
pub const STROKE_WIDTH: f32 = 2.0;

/// The most shapes an icon has.
const MAX_SHAPES: usize = 40;

#[cfg(test)]
mod tests;
