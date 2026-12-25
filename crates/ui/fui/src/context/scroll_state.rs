//! 滚动区域状态：偏移、视口、内容长度、滚动条拖动与贴边跟随。

use fui_render::Rect;

use crate::id::Id;
use crate::layout::Transform;
use crate::platform::Instant;
use crate::ui::ScrollMetrics;
use crate::ui::list::{RowGoal, RowRequest};

/// How far from the end, in logical pixels, an area still counts as at its end: layout rounding
/// can leave it a fraction short.
pub(super) const END_SLACK: f32 = 1.0;

/// 列表的行定位请求与仍在滑行的目标。
#[derive(Default)]
pub(crate) struct RowScroll {
    /// 本帧要求滚到的行，按声明顺序处理。
    pub(crate) row_requests: Vec<RowRequest>,
    /// 列表仍在滑向的行目标，由后续帧继续执行。
    pub(crate) row_goals: Vec<RowGoal>,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ScrollState {
    /// Scrolled distance along the scroll axis, in logical pixels.
    pub(crate) offset: f32,
    /// Visible length in the previous frame.
    pub(crate) viewport: f32,
    /// Content length in the previous frame.
    pub(crate) extent: f32,
    pub(crate) frame: Rect,
    /// Local-to-window transform of the scroll area's node.
    pub(crate) transform: Transform,
    /// The scroll area's own clip, before adding any header that also takes wheel input.
    pub(crate) clip: Rect,
    /// Which caller read the clip for the last layout, and which is asking in this pass.
    pub(crate) viewport_reader: Option<Id>,
    pub(crate) viewport_query: Option<Id>,
    /// While dragging the scrollbar: press position relative to the thumb start.
    pub(crate) grab: f32,
    pub(crate) horizontal: bool,
    /// The row height of a virtual list with rows of one height, else 0.
    pub(crate) row: f32,
    /// Enclosing scroll area on the same layer and axis, if any.
    pub(crate) parent: Option<Id>,
    /// Offset after the previous layout, to tell input moving away from the end from growth.
    pub(super) laid: f32,
    /// Whether input moved away from the end, even while still within `END_SLACK`.
    pub(super) detached: bool,
    /// The last pass that declared it.
    pub(super) seen: u64,
    /// When input or its momentum last scrolled it, and when its scrollbar was last wanted: it
    /// shows a moment after both. Code scrolling it does not show it.
    pub(crate) moved_at: Option<Instant>,
    pub(crate) wanted_at: Option<Instant>,
    /// When a snapping area last came to rest on a snap point: it snaps again only once input has
    /// moved it since, not when code or new content does.
    pub(crate) settled_at: Option<Instant>,
}

impl ScrollState {
    /// Whether a layout has measured it.
    pub(crate) fn laid_out(&self) -> bool {
        self.seen > 0
    }

    /// The last layout's clip when it belongs to this reader.
    pub(crate) fn viewport_for(&self, area: Id, owner: Id) -> Option<Rect> {
        (self.laid_out() && (area == owner || self.viewport_reader == Some(owner)))
            .then_some(self.clip)
    }

    /// Its offset within what its content allows, its viewport and its extent.
    pub(crate) fn metrics(&self) -> ScrollMetrics {
        let max = (self.extent - self.viewport).max(0.0);
        ScrollMetrics {
            offset: self.offset.clamp(0.0, max),
            viewport: self.viewport,
            extent: self.extent,
        }
    }

    /// Whether the end of the content is in view, or all of it; an area not laid out yet is. One
    /// scrolled away from the end is not, even while it is still within `END_SLACK` of it.
    pub(crate) fn at_end(&self) -> bool {
        let metrics = self.metrics();
        let (offset, max) = (metrics.offset, metrics.max_offset());
        let backed_up = self.seen != 0 && self.offset < self.laid && offset < max;
        !self.detached && !backed_up && offset >= max - END_SLACK
    }

    /// Whether its content is longer than its viewport.
    pub(crate) fn overflows(&self) -> bool {
        self.viewport > 0.0 && self.extent > self.viewport
    }

    /// Moves the content and the view together, as when what is above the view changes height.
    pub(crate) fn shift(&mut self, by: f32) {
        self.offset += by;
        self.laid += by;
        self.extent += by;
    }

    /// Distance left to scroll in `delta`'s direction, in logical pixels.
    pub(crate) fn room(&self, delta: f32) -> f32 {
        let max = self.metrics().max_offset();
        if delta > 0.0 {
            (max - self.offset).max(0.0)
        } else if delta < 0.0 {
            self.offset.max(0.0)
        } else {
            0.0
        }
    }
}
