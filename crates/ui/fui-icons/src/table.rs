//! 全部图标的几何数据表：编译期生成，运行时按枚举下标切片。

use super::draw::{Drawing, draw};
use super::names::IconName;
use super::shape::Shape;

impl IconName {
    /// The icon's strokes.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_icons::{IconName, Shape};
    ///
    /// let close = IconName::Close.shapes();
    /// assert_eq!(close.len(), 2);
    /// assert!(matches!(close[0], Shape::Line { .. }));
    /// ```
    pub fn shapes(self) -> Shapes {
        let at = self as usize;
        Shapes(&TABLE.0[usize::from(TABLE.1[at])..usize::from(TABLE.1[at + 1])])
    }
}

/// How many shapes the icons have between them.
const TOTAL: usize = {
    let (mut total, mut at) = (0, 0);
    while at < IconName::ALL.len() {
        let mut shapes = Drawing::EMPTY;
        draw(IconName::ALL[at], &mut shapes);
        total += shapes.len;
        at += 1;
    }
    // The table counts in `u16`.
    assert!(total <= u16::MAX as usize);
    total
};

/// The shapes of every icon one after another, in the order of [`IconName::ALL`], and where
/// those of each begin. Worked out as the crate is built, which takes less room in a program
/// than code that draws each icon.
static TABLE: ([Shape; TOTAL], [u16; IconName::ALL.len() + 1]) = {
    let mut all = [Drawing::EMPTY.items[0]; TOTAL];
    let mut starts = [0; IconName::ALL.len() + 1];
    let (mut total, mut at) = (0, 0);
    while at < IconName::ALL.len() {
        // The place of an icon in the table is its number.
        assert!(IconName::ALL[at] as usize == at);
        let mut shapes = Drawing::EMPTY;
        draw(IconName::ALL[at], &mut shapes);
        let mut shape = 0;
        while shape < shapes.len {
            all[total + shape] = shapes.items[shape];
            shape += 1;
        }
        total += shapes.len;
        at += 1;
        starts[at] = total as u16;
    }
    (all, starts)
};

/// The strokes of an icon, returned by [`IconName::shapes`]. It dereferences to a slice.
#[derive(Debug, Clone, Copy)]
pub struct Shapes(&'static [Shape]);

impl core::ops::Deref for Shapes {
    type Target = [Shape];

    fn deref(&self) -> &[Shape] {
        self.0
    }
}

impl<'a> IntoIterator for &'a Shapes {
    type Item = &'a Shape;
    type IntoIter = core::slice::Iter<'a, Shape>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
