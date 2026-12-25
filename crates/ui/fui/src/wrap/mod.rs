//! Line wrapping without allocation.
//!
//! Lines break where the Unicode line breaking algorithm allows (see [`breaks`]) and at `\n`. An
//! unbreakable run wider than the line is split by grapheme. Trailing spaces take no width. Punctuation
//! squeezed across a seam is measured squeezed (see [`measure::joint`]). Text in styled runs measures
//! each range by its runs and may keep a run on one line (see [`Measure`]).
//!
//! 本模块按职责拆分为行框与对齐、文本度量、断行算法和换行缓存四个子模块，原有项仍从本模块重导出。

mod breaks;
mod layout;
mod line;
mod measure;
mod wrapped;

pub(crate) use layout::{
    ELLIPSIS, LineBox, PARAGRAPH_LIMIT, Paragraphs, align_offset, label_offsets, line_advance,
    paragraph_dir,
};
pub(crate) use line::{break_lines, clamp_lines};
pub(crate) use measure::{LabelMeasure, Measure, measure, truncate};
pub(crate) use wrapped::Wrapped;

#[cfg(test)]
mod tests;
