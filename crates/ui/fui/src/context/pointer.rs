//! Pointer: hover, clicks, drags, scroll routing and which popup a press falls in.

mod scroll;
mod widget;

use std::time::Duration;

use fui_render::Rect;

use super::{Context, MOMENTUM_HANDOFF, ScrollFlow};
use crate::id::Id;
use crate::layout::NONE;
use crate::motion::MotionEffect;
use crate::platform::Instant;

/// Longest gap within a double click.
const DOUBLE_CLICK_TIME: Duration = Duration::from_millis(500);
/// Largest distance within a double click, in logical pixels.
const DOUBLE_CLICK_DISTANCE: f32 = 4.0;

/// How near the edge of a scroll area a drag scrolls it at least, in logical pixels. A taller
/// area scrolls from further off, up to three times as far.
const SCROLL_EDGE: f32 = 32.0;
/// How fast a drag at the very edge of a scroll area scrolls it, in logical pixels per second.
const SCROLL_SPEED: f32 = 960.0;
/// Wheel and trackpad scrolls this close together make one gesture, which keeps to one area,
/// unless [`Input::scroll_began`](crate::Input::scroll_began) tells a new one began.
const GESTURE: Duration = Duration::from_millis(300);
/// Logical pixels of wheel scroll that zoom by a factor of e, with Command over a pinch target.
const WHEEL_ZOOM: f32 = 200.0;

/// 指针位置历史、上一遍的窗口尺寸与触摸滚动状态。
#[derive(Default)]
pub(super) struct PointerTrack {
    /// 手指正在滚动：此时不悬停，移动也不需要第二遍。
    pub(super) touch_scrolling: bool,
    /// 上一遍的窗口尺寸；变化会让控件位置失效。
    pub(super) built_size: Option<(f32, f32)>,
    /// 上一帧的指针位置。
    pub(super) last_pointer: Option<(f32, f32)>,
    /// 再上一帧的指针位置，用来判断移动方向。
    pub(super) pointer_before: Option<(f32, f32)>,
    /// 指针最近一次改变位置的时间与位移。
    pub(super) pointer_move: Option<(Instant, (f32, f32))>,
}

/// What [`Context::under_pointer`] returns.
type Hovered = (
    Option<Id>,
    Option<Id>,
    Option<Id>,
    [Option<Id>; 2],
    [Option<Id>; 2],
);

impl Context {
    /// Returns whether pointer motion changed the hover, requiring a redraw.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.button("Hello");
    /// #     }
    /// # }
    /// # fn main() -> Result<(), fui::Error> {
    /// # let mut target = fui::Offscreen::new(200.0, 100.0, 1.0)?;
    /// # let mut ctx = fui::Context::new(fui::Theme::light());
    /// # let mut app = Hello;
    /// # ctx.frame(&mut target, &mut app);
    /// ctx.input.pointer = Some((10.0, 10.0));
    /// if ctx.hover_changed() {
    ///     ctx.frame(&mut target, &mut app);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn hover_changed(&self) -> bool {
        let hot = (
            self.hot,
            self.hot_decoration,
            self.hot_tooltip,
            self.hot_scroll,
            self.hot_edge,
        );
        self.under_pointer() != hot
    }

    /// Returns whether motion of the pointer asks for a frame: the hover changed, a button is
    /// held, or the pointer is over a [`canvas`](crate::Ui::canvas) or
    /// [`custom_area`](crate::Ui::custom_area) that [tracks it](crate::Element::track_pointer).
    ///
    /// # Examples
    ///
    /// ```
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.button("Hello");
    /// #     }
    /// # }
    /// # fn main() -> Result<(), fui::Error> {
    /// # let mut target = fui::Offscreen::new(200.0, 100.0, 1.0)?;
    /// # let mut ctx = fui::Context::new(fui::Theme::light());
    /// # let mut app = Hello;
    /// # ctx.frame(&mut target, &mut app);
    /// ctx.input.pointer = Some((10.0, 10.0));
    /// if ctx.pointer_moved() {
    ///     ctx.frame(&mut target, &mut app);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn pointer_moved(&self) -> bool {
        self.hover_changed() || self.input.down || self.input.middle_down || self.pointer_tracked
    }

    /// The widget under the pointer, the decoration in it the pointer is on, the vertical and
    /// horizontal scroll areas it hovers, which a touch does not, and those of them whose
    /// scrollbar's edge it is at. A finger that scrolls is over nothing.
    pub(super) fn under_pointer(&self) -> Hovered {
        if self.pointer.touch_scrolling {
            return (None, None, None, [None; 2], [None; 2]);
        }
        // A press holds the pointer past the edge, where its last point still tells a drag where
        // it is: nothing out there is hovered.
        if self.pointer_outside {
            return (None, None, None, [None; 2], [None; 2]);
        }
        let top = |hits| self.topmost(hits).map(|(id, _)| id);
        let scrollers = match self.input.touch {
            true => [None; 2],
            false => [top(&self.scroll_hits), top(&self.scroll_hits_x)],
        };
        let edges = scrollers.map(|area| area.filter(|&id| self.on_scrollbar_edge(id)));
        let (widget, decoration) =
            self.input.pointer.map_or((None, None), |at| self.pointer_hit(at));
        let tooltip = if self.input.touch || self.tooltip_labels.is_empty() {
            None
        } else {
            self.input
                .pointer
                .and_then(|at| self.tooltip_at_pointer(at, decoration.or(widget)))
        };
        (widget, decoration, tooltip, scrollers, edges)
    }

    /// Labels observe hover in layout order, without taking part in press or touch routing.
    fn tooltip_at_pointer(&self, (x, y): (f32, f32), hit: Option<Id>) -> Option<Id> {
        let &(id, node) = self
            .tooltip_labels
            .iter()
            .filter(|&&(id, _)| self.rects_of(id).is_some_and(|(rect, _)| rect.contains(x, y)))
            .max_by_key(|&&(_, node)| (self.layers[node as usize], node))?;
        let layer = self.layers[node as usize];
        let above = hit.and_then(|hit| self.widgets.iter().rev().find(|&&(id, _)| id == hit));
        above
            .is_none_or(|&(_, n)| (layer, node) >= (self.layers[n as usize], n))
            .then_some(id)
    }

    /// The press owner and any decoration passing its press through, at a point in the last layout.
    pub(crate) fn pointer_hit(&self, at: (f32, f32)) -> (Option<Id>, Option<Id>) {
        let widget = topmost_at(&self.hits, at).map(|(id, _)| id);
        match widget.and_then(|id| self.pressed_through.get(&id)) {
            Some(&owner) => (Some(owner), widget),
            None => (widget, None),
        }
    }

    /// Finds the widget that takes the presses on each decoration: the nearest one it is in on
    /// its layer that is not a decoration itself. A decoration in none takes its own.
    pub(super) fn press_through_decorations(&mut self) {
        self.pressed_through.clear();
        if self.decorations.is_empty() {
            return;
        }
        // The widget of each node, if any, but decorations.
        let owners = &mut self.node_widgets;
        owners.clear();
        owners.resize(self.tree.nodes.len(), None);
        for &(id, node) in &self.widgets {
            owners[node as usize] = Some(id);
        }
        for &(_, node) in &self.decorations {
            owners[node as usize] = None;
        }
        for &(id, node) in &self.decorations {
            let layer = self.layers[node as usize];
            let mut at = self.tree.nodes[node as usize].parent;
            while at != NONE && self.layers[at as usize] == layer {
                if let Some(owner) = owners[at as usize] {
                    self.pressed_through.insert(id, owner);
                    break;
                }
                at = self.tree.nodes[at as usize].parent;
            }
        }
    }

    /// Returns whether the hovered widget handles drags, so touch movement should not scroll.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.button("Hello");
    /// #     }
    /// # }
    /// # fn main() -> Result<(), fui::Error> {
    /// # let mut target = fui::Offscreen::new(200.0, 100.0, 1.0)?;
    /// # let mut ctx = fui::Context::new(fui::Theme::light());
    /// # let mut app = Hello;
    /// # ctx.frame(&mut target, &mut app);
    /// ctx.input.pointer = Some((10.0, 10.0));
    /// // Finger movement scrolls unless the widget under it handles dragging.
    /// let scroll_by_touch = !ctx.pointer_grabbed();
    /// assert!(scroll_by_touch);
    /// # Ok(())
    /// # }
    /// ```
    pub fn pointer_grabbed(&self) -> bool {
        self.input
            .pointer
            .is_some_and(|at| self.pointer_hit(at).0.is_some_and(|id| self.grabbers.contains(&id)))
    }

    /// Whether the scroll area `id` is being dragged or flinging.
    pub(crate) fn scrolls(&self, id: Id) -> bool {
        self.inertia.iter().any(|i| i.target() == Some(id))
    }

    /// Stops a fling on a press in its scroll area that nothing above covers, and returns whether
    /// it did, so that the press is not a click. A press elsewhere reaches its widget, and the
    /// fling goes on.
    pub(crate) fn catch_fling(&mut self) -> bool {
        let Some((x, y)) = self.input.pointer else {
            return false;
        };
        let top = self.topmost(&self.hits).map(|(_, layer)| layer);
        let mut caught = false;
        for (inertia, hits) in self.inertia.iter_mut().zip([&self.scroll_hits, &self.scroll_hits_x])
        {
            let Some(id) = inertia.flinging() else {
                continue;
            };
            let on = hits.iter().any(|&(area, rect, layer)| {
                area == id && rect.contains(x, y) && top.is_none_or(|top| layer >= top)
            });
            caught |= on && inertia.catch();
        }
        caught
    }
}

/// The hit at `(x, y)`: higher layers win, then later declarations.
fn topmost_at(hits: &[(Id, Rect, u16)], (x, y): (f32, f32)) -> Option<(Id, u16)> {
    let mut best: Option<(Id, u16)> = None;
    for &(id, rect, layer) in hits {
        if rect.contains(x, y) && best.is_none_or(|(_, top)| layer >= top) {
            best = Some((id, layer));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Theme;

    #[test]
    fn a_press_keeps_the_pointer_past_the_edge() {
        let mut ctx = Context::new(Theme::light());
        ctx.input.pointer = Some((120.0, 80.0));
        ctx.input.down = true;
        ctx.pointer_left();
        assert_eq!(
            ctx.input.pointer,
            Some((120.0, 80.0)),
            "a drag goes on past the edge"
        );
        assert!(ctx.pointer_outside, "nothing past the edge is hovered");

        // Its button let go elsewhere, the pointer leaves with nothing to hold it.
        ctx.input.down = false;
        ctx.pointer_left();
        assert_eq!(ctx.input.pointer, None);
    }

    #[test]
    fn a_middle_button_drag_keeps_the_pointer_and_asks_for_frames() {
        let mut ctx = Context::new(Theme::light());
        ctx.input.pointer = Some((120.0, 80.0));
        ctx.begin();
        // The press starts over a widget that does not track the pointer, so nothing but the
        // held button can ask for the frames a pan needs.
        ctx.input.middle_down = true;
        ctx.input.pointer = Some((140.0, 90.0));
        assert!(
            ctx.pointer_moved(),
            "a held middle button asks for a frame on a move"
        );
        ctx.begin();
        assert!(ctx.settle, "moving with the middle button held settles");

        ctx.pointer_left();
        assert_eq!(
            ctx.input.pointer,
            Some((140.0, 90.0)),
            "a middle-button drag goes on past the edge"
        );
        assert!(ctx.pointer_outside, "nothing past the edge is hovered");

        // Its button let go elsewhere, the pointer leaves with nothing to hold it.
        ctx.input.middle_down = false;
        ctx.pointer_left();
        assert_eq!(ctx.input.pointer, None);
    }
}
