//! 布局测试共用夹具：固定/自适应节点、节点矩形与带基线的文本节点。

use super::*;

pub(super) fn fixed(w: f32, h: f32) -> Style {
    Style::default().w(Sizing::Fixed(w)).h(Sizing::Fixed(h))
}

pub(super) fn rect(tree: &Tree, i: u32) -> (f32, f32, f32, f32) {
    let r = tree.nodes[i as usize].rect;
    (r.x, r.y, r.w, r.h)
}

/// A text leaf of size `(w, h)` with the given baseline.
pub(super) fn text(t: &mut Tree, w: f32, h: f32, baseline: f32) -> u32 {
    let leaf = t.leaf(Style::default(), (w, h));
    t.set_baseline(leaf, baseline);
    leaf
}
