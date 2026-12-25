//! 字形颜色绘制使用的像素区域与裁剪覆盖度计算。

use super::*;

/// A block of pixels: `top` is the height of its top edge above the baseline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Area {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) width: usize,
    pub(crate) height: usize,
}

impl Area {
    pub(crate) fn right(self) -> i32 {
        self.left + self.width as i32
    }

    pub(crate) fn bottom(self) -> i32 {
        self.top - self.height as i32
    }

    pub(crate) fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }

    pub(crate) fn union(self, other: Area) -> Area {
        let (left, top) = (self.left.min(other.left), self.top.max(other.top));
        let (right, bottom) = (
            self.right().max(other.right()),
            self.bottom().min(other.bottom()),
        );
        Area {
            left,
            top,
            width: (right - left) as usize,
            height: (top - bottom) as usize,
        }
    }

    pub(crate) fn intersection(self, other: Area) -> Option<Area> {
        let (left, top) = (self.left.max(other.left), self.top.min(other.top));
        let (right, bottom) = (
            self.right().min(other.right()),
            self.bottom().max(other.bottom()),
        );
        (right > left && top > bottom).then(|| Area {
            left,
            top,
            width: (right - left) as usize,
            height: (top - bottom) as usize,
        })
    }
}

/// What a clip lets through: coverage from 0 to 255 over an area.
pub(crate) struct Clip {
    pub(crate) area: Area,
    pub(crate) cover: Vec<u8>,
}

impl Clip {
    pub(crate) fn empty() -> Clip {
        Clip {
            area: Area {
                left: 0,
                top: 0,
                width: 0,
                height: 0,
            },
            cover: Vec::new(),
        }
    }

    /// Rasterizes `path`, in pixels.
    pub(crate) fn of(path: &GlyphPath) -> Clip {
        let (cover, at) = mask(
            path,
            Style::Fill(Fill::NonZero),
            None,
            Vector::new(0.0, 0.0),
        );
        let area = Area {
            left: at.left,
            top: at.top,
            width: at.width as usize,
            height: at.height as usize,
        };
        Clip { area, cover }
    }

    /// What both this and `parent` let through.
    pub(crate) fn within(self, parent: &Clip) -> Clip {
        let Some(area) = self.area.intersection(parent.area) else {
            return Clip::empty();
        };
        let mut cover = Vec::with_capacity(area.width * area.height);
        for row in 0..area.height {
            let y = area.top - row as i32;
            let at = |clip: &Clip, x: i32| {
                let index =
                    (clip.area.top - y) as usize * clip.area.width + (x - clip.area.left) as usize;
                u16::from(clip.cover[index])
            };
            for column in 0..area.width {
                let x = area.left + column as i32;
                cover.push(((at(&self, x) * at(parent, x) + 127) / 255) as u8);
            }
        }
        Clip { area, cover }
    }
}
