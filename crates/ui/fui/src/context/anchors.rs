//! 锚点、可见区域与坐标换算查询。

use super::*;

impl Context {
    /// Keeps the geometry an overlay used so that a change can request another layout pass.
    pub(crate) fn track_overlay_anchor(&mut self, place: Place, widget: Option<Id>) {
        if self.relayout {
            return;
        }
        // A tooltip can already be tracking the same anchor with a visibility check.
        if let Some(id) = widget {
            if self.overlay_anchors.last().is_some_and(|&(anchor, _, _)| anchor == id) {
                return;
            }
            self.overlay_anchors.push((id, false, self.full_rect_of(id)));
        } else if let Place::Anchored { anchor, .. } | Place::Below(anchor) = place
            && anchor.w > 0.0
            && anchor.h > 0.0
        {
            // Legacy rect-only placement has no ID: match only exact previous full bounds.
            self.overlay_anchors.extend(self.rects.iter().filter_map(|(&id, &(_, full))| {
                (full == anchor).then_some((id, false, Some(full)))
            }));
        }
    }

    /// Uses the full bounds of a visible anchor, optionally tracking changes for a rebuild.
    pub(crate) fn visible_anchor(&mut self, id: Id, track: bool) -> Option<Rect> {
        let anchor = self.visible_anchor_rect(id);
        if track && !self.relayout {
            self.overlay_anchors.push((id, true, anchor));
        }
        anchor
    }

    pub(super) fn visible_anchor_rect(&self, id: Id) -> Option<Rect> {
        let (visible, full) = self.rects_of(id)?;
        let (w, h) = self.pointer.built_size?;
        let visible = visible.intersect(Rect::new(0.0, 0.0, w, h));
        (visible.w > 0.0 && visible.h > 0.0).then_some(full)
    }

    /// Full rect after the previous layout.
    pub(crate) fn full_rect_of(&self, id: Id) -> Option<Rect> {
        self.rects.get(&id).map(|&(_, full)| full)
    }

    /// The previous pass's visible and full rects of `id`.
    pub(crate) fn rects_of(&self, id: Id) -> Option<(Rect, Rect)> {
        self.rects.get(&id).copied()
    }

    /// The previous pass's full rect of `id` in its own local coordinates.
    pub(crate) fn local_rect_of(&self, id: Id) -> Option<Rect> {
        self.local_rects
            .get(&id)
            .map(|&(rect, _)| rect)
            .or_else(|| self.full_rect_of(id))
    }

    /// The previous pass's visible and full rects of `id` in its own local coordinates.
    pub(crate) fn local_rects_of(&self, id: Id) -> Option<(Rect, Rect)> {
        if let Some(&(local, t)) = self.local_rects.get(&id) {
            let (visible, _) = self.rects.get(&id).copied()?;
            Some((t.inverse_rect(visible), local))
        } else {
            self.rects_of(id)
        }
    }

    /// The previous pass's local-to-window transform of `id`, or identity.
    pub(crate) fn widget_transform(&self, id: Id) -> Transform {
        self.local_rects.get(&id).map_or(Transform::IDENTITY, |&(_, t)| t)
    }

    /// The pointer mapped into `id`'s local coordinates from the previous pass.
    pub(crate) fn local_pointer_for(&self, id: Id) -> Option<(f32, f32)> {
        let at = self.input.pointer?;
        Some(self.widget_transform(id).inverse_point(at))
    }

    /// Records a key and warns once about duplicates in debug builds.
    pub(crate) fn check_key(&mut self, id: Id) {
        if cfg!(debug_assertions) && !self.keys.insert(id) && self.warned.insert(id) {
            eprintln!(
                "fui: duplicate key under one parent ({id:?}); its items share focus, caret and scroll state"
            );
        }
    }
}
