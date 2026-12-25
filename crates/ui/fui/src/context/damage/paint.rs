//! 节点绘制内容哈希、绘制矩形与圆角裁剪祖先检测。

use std::hash::{Hash, Hasher};

use super::hash::{hash_cmd, hash_color, hash_font};
use super::*;
use crate::id::FxHasher;

impl Context {
    /// Antialiasing reaches 2 pixels past text; other content stays within its rect.
    pub(super) fn text_pad(&self, i: usize) -> f32 {
        match self.elements[i] {
            Content::Text { .. } | Content::Rich { .. } | Content::Input { .. } => 2.0,
            _ => 0.0,
        }
    }

    /// The shadow's ink before clipping, in window coordinates at the scrolled position of its box.
    pub(super) fn shadow_ink(&self, i: usize) -> Option<Rect> {
        let node = &self.tree.nodes[i];
        let shadow = node.style.visible_shadow()?;
        let t = self.tree.transform_of(i);
        if !t.is_identity() {
            let eff = self.scale * t.scale;
            let rect = boxed(&node.style, node.rect, eff);
            let caster = shadow.caster(rect)?;
            let blur = shadow.blur + 2.0 / eff;
            return Some(t.rect(caster.inset(-blur, -blur)));
        }
        let ((x, y), (dx, dy)) = self.tree.drawn[i];
        let unscrolled = Rect::new(x, y, node.rect.w, node.rect.h);
        let rect = boxed(&node.style, unscrolled, self.scale);
        let caster = shadow.caster(rect)?;
        // Allow for rounding the caster and the blur in physical pixels.
        let blur = shadow.blur + 2.0 / self.scale;
        let mut ink = caster.inset(-blur, -blur);
        ink.x += dx as f32 / self.scale;
        ink.y += dy as f32 / self.scale;
        Some(ink)
    }
    /// Where node `i` paints, within its clip: its rect or all its lines, its shadow and ring,
    /// and `pad` window logical pixels more.
    pub(crate) fn reach(&self, i: usize, pad: f32) -> Rect {
        let node = &self.tree.nodes[i];
        let t = self.tree.transform_of(i);
        let ring = node.style.ring.map_or(0.0, |(w, _)| w.max(0.0));
        let local_pad = if t.scale < 1.0 { pad / t.scale } else { pad };
        let mut out = ring + local_pad + self.elements[i].overflow();
        let mut r = node.rect;
        // Squeezed text still draws all lines: size by content.
        if let Content::Text { .. } | Content::Rich { .. } = self.elements[i] {
            (r.w, r.h) = (r.w.max(node.content.0), r.h.max(node.content.1));
        }
        // The focus ring of a link inside text reaches past it.
        if let Content::Rich { .. } = self.elements[i] {
            out += crate::style::FOCUS_RING + crate::rich::RING_GAP;
        }
        let mut reach = t.rect(r.inset(-out, -out));
        if let Some(ink) = self.shadow_ink(i) {
            reach = union(reach, ink);
        }
        let reach = reach.intersect(self.clips[i]);
        if visible(reach) {
            reach
        } else {
            Rect::new(0.0, 0.0, 0.0, 0.0)
        }
    }

    /// What node `i` paints.
    pub(super) fn paint(&self, i: usize) -> Paint {
        let node = &self.tree.nodes[i];
        let style = &node.style;
        // Shadows and focus rings draw outside; 2 more pixels cover text antialiasing.
        let ink = self.reach(i, 2.0);
        let mut h = FxHasher(0);
        for v in [node.rect.w, node.rect.h].into_iter().chain(style.radius.to_array()) {
            v.to_bits().hash(&mut h);
        }
        style.clip.hash(&mut h);
        for e in [
            style.padding.left,
            style.padding.top,
            style.padding.right,
            style.padding.bottom,
        ] {
            e.to_bits().hash(&mut h);
        }
        hash_color(style.background, &mut h);
        if let Some(g) = style.gradient {
            match g.shape {
                GradientShape::Linear(angle) => angle.to_bits().hash(&mut h),
                _ => u32::MAX.hash(&mut h),
            }
            (g.colors, g.at, g.via).hash(&mut h);
        }
        style.border_style.hash(&mut h);
        for line in [style.border, style.ring] {
            // A border is not a ring of the same width and color.
            line.is_some().hash(&mut h);
            if let Some((width, color)) = line {
                width.to_bits().hash(&mut h);
                hash_color(Some(color), &mut h);
            }
        }
        if let Some(s) = style.visible_shadow() {
            [s.blur, s.offset.0, s.offset.1, s.spread].map(f32::to_bits).hash(&mut h);
            hash_color(Some(s.color), &mut h);
        }
        self.opacities[i].to_bits().hash(&mut h);
        self.paint.based.get(i).hash(&mut h);
        // A change of the app's theme redraws everything; a scoped one counts per node.
        self.scoped_ink(i).hash(&mut h);
        let text = |r: &std::ops::Range<u32>| &self.strings[r.start as usize..r.end as usize];
        match &self.elements[i] {
            Content::Box => 0u8.hash(&mut h),
            Content::Rule => 10u8.hash(&mut h),
            Content::Text {
                text: t,
                font,
                color,
                lines,
                ellipsis,
                metrics,
                align,
                selection,
                ..
            } => {
                1u8.hash(&mut h);
                selection.hash(&mut h);
                text(t).hash(&mut h);
                hash_font(*font, &mut h);
                metrics.hash(&mut h);
                (ellipsis, *align as u8).hash(&mut h);
                for &(a, b) in &self.lines[lines.start as usize..lines.end as usize] {
                    (a - t.start, b - t.start).hash(&mut h);
                }
                hash_color(Some(*color), &mut h);
            }
            Content::Switch {
                on,
                hover,
                press,
                thumb,
            } => {
                (6u8, on.to_bits(), hover.to_bits(), press.to_bits()).hash(&mut h);
                hash_color(Some(*thumb), &mut h);
            }
            Content::Input {
                text: t,
                preedit,
                converting,
                selection,
                lines,
                highlights,
                caret_at,
                scroll,
                advance,
                placeholder,
                focused,
                caret,
                size,
                mono,
            } => {
                (2u8, mono, caret).hash(&mut h);
                (
                    text(t),
                    preedit.clone(),
                    converting.clone(),
                    selection.clone(),
                )
                    .hash(&mut h);
                for &(a, b) in &self.input_lines[lines.start as usize..lines.end as usize] {
                    (a - t.start, b - t.start).hash(&mut h);
                }
                let highlights = highlights.start as usize..highlights.end as usize;
                for (range, color) in &self.input_highlights[highlights] {
                    range.hash(&mut h);
                    hash_color(Some(*color), &mut h);
                }
                let floats = [caret_at.0, caret_at.1, scroll.0, scroll.1, *advance, *size];
                floats.map(f32::to_bits).hash(&mut h);
                (placeholder, focused).hash(&mut h);
            }
            Content::Check {
                checked,
                mixed,
                hover,
            } => {
                (3u8, checked.to_bits(), mixed.to_bits(), hover.to_bits()).hash(&mut h);
            }
            Content::Radio { on, hover } => (8u8, on.to_bits(), hover.to_bits()).hash(&mut h),
            Content::Drawing { cmds, .. } => {
                5u8.hash(&mut h);
                for cmd in &self.cmds[cmds.start as usize..cmds.end as usize] {
                    hash_cmd(cmd, &self.strings, &mut h);
                }
            }
            Content::Rich {
                text: t,
                font,
                color,
                runs,
                pieces,
                ellipsis,
                metrics,
                align,
                selection,
                ..
            } => {
                9u8.hash(&mut h);
                (text(t), selection, *align as u8).hash(&mut h);
                hash_font(*font, &mut h);
                metrics.hash(&mut h);
                hash_color(Some(*color), &mut h);
                ellipsis.map(f32::to_bits).hash(&mut h);
                for run in &self.runs[runs.start as usize..runs.end as usize] {
                    let look = &run.look;
                    (run.text.0 - t.start, run.text.1 - t.start).hash(&mut h);
                    hash_font(look.font, &mut h);
                    hash_color(Some(look.color), &mut h);
                    hash_color(look.background, &mut h);
                    let sizes = [look.pad, look.radius, look.underline, run.ring];
                    sizes.map(f32::to_bits).hash(&mut h);
                    look.line_through.hash(&mut h);
                }
                for p in &self.pieces[pieces.start as usize..pieces.end as usize] {
                    (p.text.0 - t.start, p.text.1 - t.start, p.row, p.rtl).hash(&mut h);
                    [p.x, p.w, p.pads.0, p.pads.1].map(f32::to_bits).hash(&mut h);
                }
            }
            Content::Image(bitmap) => (7u8, bitmap.key(), bitmap.size()).hash(&mut h),
            Content::Custom { key, revision } => {
                (4u8, key).hash(&mut h);
                revision.unwrap_or(self.frames).hash(&mut h);
                revision.is_some().hash(&mut h);
            }
        }
        let t = self.tree.transform_of(i);
        if !t.is_identity() {
            t.scale.to_bits().hash(&mut h);
        }
        let look = h.finish();
        let drawn = self.tree.drawn[i];
        for v in [ink.x, ink.y, ink.w, ink.h, drawn.0.0, drawn.0.1] {
            v.to_bits().hash(&mut h);
        }
        if !t.is_identity() {
            [t.x, t.y].map(f32::to_bits).hash(&mut h);
        }
        drawn.1.hash(&mut h);
        Paint {
            ink,
            drawn,
            look,
            hash: h.finish(),
            parent: node.parent,
            pinned: node.pin.is_some(),
        }
    }

    /// Whether node `i` or any ancestor on the same layer clips to rounded corners.
    pub(super) fn under_rounded_clip(&self, mut i: usize) -> bool {
        loop {
            let node = &self.tree.nodes[i];
            if node.style.clip && node.style.radius.max() > 0.0 {
                return true;
            }
            if node.parent == NONE || node.float.is_some() {
                return false;
            }
            i = node.parent as usize;
        }
    }
}
