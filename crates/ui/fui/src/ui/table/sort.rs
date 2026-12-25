//! 表格排序：`SortDirection`、`Sort` 及列排序的切换与比较。

use super::*;

/// A table column's sort direction.
///
/// # Examples
///
/// ```
/// use fui::{Sort, SortDirection};
///
/// let sort = Sort::ascending(0);
/// assert_eq!(sort.direction, SortDirection::Ascending);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SortDirection {
    /// A to Z, oldest to newest.
    Ascending,
    /// Z to A, newest to oldest.
    Descending,
}

/// A table's sort column and direction, bound with [`Table::sort`].
///
/// The application sorts the rows; the table does not.
///
/// # Examples
///
/// ```
/// use fui::Sort;
///
/// let mut files = vec![("b.txt", 20), ("a.txt", 10)];
/// let sort = Sort::descending(1);
/// files.sort_by(|a, b| sort.order(a.1.cmp(&b.1)));
/// assert_eq!(files[0].0, "b.txt");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sort {
    /// The sorted column's index.
    pub column: usize,
    /// Ascending or descending.
    pub direction: SortDirection,
}

impl Sort {
    /// Sorts column `column`, smallest first.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Sort, SortDirection};
    /// assert_eq!(Sort::ascending(2).column, 2);
    /// ```
    pub const fn ascending(column: usize) -> Sort {
        Sort {
            column,
            direction: SortDirection::Ascending,
        }
    }

    /// Sorts column `column`, largest first.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Sort, SortDirection};
    /// assert_eq!(Sort::descending(0).direction, SortDirection::Descending);
    /// ```
    pub const fn descending(column: usize) -> Sort {
        Sort {
            column,
            direction: SortDirection::Descending,
        }
    }

    /// Reverses `ordering`, the ascending comparison of two rows, when the direction is descending.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Sort;
    ///
    /// let mut sizes = vec![3, 1, 2];
    /// let sort = Sort::descending(0);
    /// sizes.sort_by(|a, b| sort.order(a.cmp(b)));
    /// assert_eq!(sizes, [3, 2, 1]);
    /// ```
    pub fn order(self, ordering: Ordering) -> Ordering {
        match self.direction {
            SortDirection::Ascending => ordering,
            SortDirection::Descending => ordering.reverse(),
        }
    }

    /// Returns the sort after a click on a header: ascending, then descending, then none.
    pub(super) fn toggled(current: Option<Sort>, column: usize) -> Option<Sort> {
        match current {
            Some(Sort {
                column: c,
                direction: SortDirection::Ascending,
            }) if c == column => Some(Sort::descending(column)),
            Some(Sort {
                column: c,
                direction: SortDirection::Descending,
            }) if c == column => None,
            _ => Some(Sort::ascending(column)),
        }
    }
}
