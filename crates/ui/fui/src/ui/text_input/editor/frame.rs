//! 输入框每帧的光标、输入法合成、闪烁、可见行与滚动状态更新，以及触摸手柄的位置计算。

use super::super::moves_caret;
use super::*;
use crate::context::Caret;
use crate::layout::Transform;

/// What one frame of an input needs from the widget that owns it: focus, text state and layout.
pub(in crate::ui::text_input) struct Frame {
    pub(in crate::ui::text_input) focused: bool,
    pub(in crate::ui::text_input) highlights: Range<u32>,
    pub(in crate::ui::text_input) before: Cursor,
    pub(in crate::ui::text_input) kept: Option<Cursor>,
    pub(in crate::ui::text_input) line: f32,
    pub(in crate::ui::text_input) least_rows: Option<u32>,
    pub(in crate::ui::text_input) max_rows: Option<u32>,
    pub(in crate::ui::text_input) view: (f32, f32),
    pub(in crate::ui::text_input) scroll: (f32, f32),
    pub(in crate::ui::text_input) sideways: Option<Id>,
    pub(in crate::ui::text_input) last: Rect,
    pub(in crate::ui::text_input) inset: f32,
    pub(in crate::ui::text_input) pad_bottom: f32,
    pub(in crate::ui::text_input) transform: Transform,
}

/// What the frame's caret, composition, scrolling and touch bookkeeping produced for drawing.
pub(in crate::ui::text_input) struct Shown {
    pub(in crate::ui::text_input) filled: bool,
    pub(in crate::ui::text_input) committed: Option<Range<u32>>,
    pub(in crate::ui::text_input) composition: Option<Composition>,
    pub(in crate::ui::text_input) caret_shown: bool,
    pub(in crate::ui::text_input) caret_point: (f32, f32),
    pub(in crate::ui::text_input) scroll: (f32, f32),
    pub(in crate::ui::text_input) rows: u32,
}

impl<'v, 'r> Editor<'v, 'r> {
    /// Updates the caret, composition, blinking, visible rows and scrolling for this frame.
    pub(in crate::ui::text_input) fn frame(
        &mut self,
        ctx: &mut Context,
        response: &mut Response,
        frame: Frame,
        composed: &'v mut String,
    ) -> Shown {
        let mut scroll = frame.scroll;
        let cursor = self.cursor;
        let filled = !self.value.is_empty();
        // Assistive technology reads what is committed, not the composition.
        let mut committed = None;
        let composition =
            (frame.focused && !self.read_only && !ctx.input.preedit.is_empty()).then(|| {
                let from = ctx.strings.len() as u32;
                match self.layout.password {
                    true => masked(self.value, |dots| ctx.strings.push_str(dots)),
                    false => ctx.strings.push_str(self.value),
                }
                committed = Some(from..ctx.strings.len() as u32);
                let marked = frame.highlights.start as usize..frame.highlights.end as usize;
                let input = (ctx.input.preedit.as_str(), ctx.input.preedit_cursor);
                self.compose(composed, input, &mut ctx.input_highlights[marked])
            });
        // The caret blinks while focus stays, and shows at once when it moves, the input is
        // pressed, its text changes or a composition starts or ends.
        let blinking = frame.focused && ctx.window_focused;
        // A composition shows the caret throughout: the input method sends the frames.
        let composing = composition.is_some();
        let was_composing = !ctx.followed.preedit.is_empty();
        if blinking {
            // A preedit that came or went shows the caret at once, on its first and last frames.
            let composed = composing != was_composing;
            let again = composed
                || response.pressed
                || response.changed
                || frame.kept.is_some_and(|kept| kept != cursor);
            match again {
                true => ctx.restart_caret(self.id),
                false => ctx.blink_caret(self.id),
            }
            if !composing && let Some(at) = ctx.caret_next() {
                ctx.wake_at(at);
            }
        } else {
            ctx.end_caret(self.id);
        }
        let caret_shown = blinking && (composing || ctx.caret_shown());
        let caret_point = self.caret_point();
        // A growing input is as tall as its text, up to its limit, and does not scroll until then.
        let advance = self.layout.advance;
        let (rows, view, fits) = match (frame.least_rows, frame.max_rows) {
            (Some(least), Some(most)) => {
                let lines = self.lines.len() as u32;
                let shown = lines.clamp(least, most.max(least));
                let height = frame.line + advance * (shown - 1) as f32;
                (shown, (frame.view.0, height), lines <= shown)
            }
            _ => (frame.least_rows.unwrap_or(1), frame.view, false),
        };
        // The caret comes into view when it moves, its keys are pressed, the text or a composition
        // changes, or the focus arrives by other than a press; otherwise the wheel and the
        // scrollbar can take the text elsewhere.
        let steered = frame.focused && ctx.input.widget_keys().iter().any(|&key| moves_caret(key));
        let shown = composition.as_ref().map_or(("", 0), |composition| {
            (ctx.input.preedit.as_str(), composition.converting.end)
        });
        let pressing = ctx.input.pressed || ctx.input.down || ctx.input.released;
        let pressed = pressing || ctx.input.secondary;
        let followed =
            frame.focused && frame.last.w > 0.0 && ctx.followed.update(self.id, shown, pressed);
        let moved = response.changed
            || steered
            || followed
            || frame.kept.is_some() && cursor != frame.before;
        if moved {
            scroll = self.scroll_to(caret_point, scroll, view, frame.line);
        }
        if fits {
            scroll.1 = 0.0;
        }
        if moved || fits {
            let offset = if self.multiline { scroll.1 } else { scroll.0 };
            ctx.scroll.entry(self.id).or_default().offset = offset;
        }
        if let Some(x) = frame.sideways.filter(|_| moved) {
            ctx.scroll.entry(x).or_default().offset = scroll.0;
        }
        let local_caret_rect = Rect::new(
            frame.last.x + frame.inset - scroll.0 + caret_point.0,
            frame.last.y + frame.pad_bottom - scroll.1 + caret_point.1,
            CARET,
            frame.line,
        );
        let goal = self
            .goal
            .filter(|_| frame.focused && ctx.focus == Some(self.id))
            .map(|x| (cursor, x));
        ctx.carets.insert(
            self.id,
            Caret {
                cursor,
                rect: frame.transform.rect(local_caret_rect),
                goal,
                seen: ctx.frames,
            },
        );
        // Growing, it may take the caret out of view in the area around it, which follows.
        let keyed = !ctx.input.widget_keys().is_empty() && cursor != frame.before;
        let composed_on = followed && composition.is_some();
        if self.multiline && frame.max_rows.is_some() && (response.changed || keyed || composed_on)
        {
            ctx.reveal_caret = Some((self.id, local_caret_rect));
        }
        // Report the selection's ends for touch handles, omitting an end scrolled out of view. A
        // long press on no text leaves only a caret, until typing or a key press.
        let typed = !ctx.input.widget_text().is_empty() || !ctx.input.widget_keys().is_empty();
        let collapsed = !cursor.has_selection();
        let keep = !collapsed
            || (!typed && (ctx.touch.long_press == Some(self.id) || ctx.touch.collapsed));
        if frame.focused && ctx.touch.owner == Some(self.id) && keep && composition.is_none() {
            let origin = (
                frame.last.x + frame.inset - scroll.0,
                frame.last.y + frame.pad_bottom - scroll.1,
            );
            let range = cursor.selection();
            let ends = [range.start, range.end].map(|pos| {
                // The caret's handle stays with the caret, on the side it is drawn against.
                let (x, y) = match pos == cursor.caret {
                    true => self.caret_point(),
                    false => self.point(pos),
                };
                let (x, y) = (origin.0 + x, origin.1 + y);
                let inside = x >= frame.last.x - 1.0
                    && x <= frame.last.right() + 1.0
                    && y >= frame.last.y - 1.0
                    && y + frame.line <= frame.last.bottom() + 1.0;
                inside.then_some((
                    frame.transform.x + x * frame.transform.scale,
                    frame.transform.y + y * frame.transform.scale,
                    frame.transform.y + (y + frame.line) * frame.transform.scale,
                ))
            });
            ctx.touch.write(ctx.theme, true, ends, collapsed);
        }
        Shown {
            filled,
            committed,
            composition,
            caret_shown,
            caret_point,
            scroll,
            rows,
        }
    }
}
