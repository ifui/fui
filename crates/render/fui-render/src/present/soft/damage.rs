//! 软呈现的损伤区域计算：把绘制区域换算为需要提交给窗口系统的矩形列表。

use super::*;

/// A placeholder for [`damage`] to overwrite.
pub(super) const UNSET: softbuffer::Rect = softbuffer::Rect {
    x: 0,
    y: 0,
    width: NonZeroU32::MIN,
    height: NonZeroU32::MIN,
};

/// The parts of a `size` buffer to present after painting `painted`, written to `out`; `None`
/// for all of it.
///
/// Nothing painted means the system asked for the frame, perhaps to restore covered parts.
pub(super) fn damage(
    painted: Option<Region>,
    (width, height): (u32, u32),
    out: &mut [softbuffer::Rect; region::MAX],
) -> Option<&[softbuffer::Rect]> {
    let all = IRect::new(0, 0, width as i32, height as i32);
    let mut count = 0;
    for rect in painted?.iter().map(|rect| rect.intersect(all)) {
        if !rect.is_empty() {
            out[count] = softbuffer::Rect {
                x: rect.x0 as u32,
                y: rect.y0 as u32,
                width: nonzero(rect.width() as u32),
                height: nonzero(rect.height() as u32),
            };
            count += 1;
        }
    }
    (count > 0).then(|| &out[..count])
}

pub(super) fn nonzero(value: u32) -> NonZeroU32 {
    NonZeroU32::new(value).expect("the caller guarantees a nonzero value")
}
