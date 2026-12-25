//! 把响应式区域转成控件节点、文本节点并接入绘制。

use super::*;

impl<'a> Ui<'a> {
    /// Interaction from the previous frame's position and the input so far; disabled gets none.
    pub(super) fn respond(&mut self, id: Id) -> Response {
        self.respond_with_focus(id, !self.disabled)
    }

    pub(super) fn respond_with_focus(&mut self, id: Id, focusable: bool) -> Response {
        let live = !self.disabled && !self.inert;
        let focused = focusable && self.ctx.focus == Some(id);
        if focused {
            self.ctx.focus_holders.push(id);
        }
        let ctx = &*self.ctx;
        let clicked = live && ctx.clicked == Some(id);
        Response {
            id,
            last_rect: ctx.full_rect_of(id).unwrap_or_default(),
            hovered: live && (ctx.hovered() == Some(id) || ctx.hovered_decoration() == Some(id)),
            pressed: live && (ctx.active == Some(id) || ctx.touched == Some(id)),
            clicked,
            press_started: live && ctx.press_started == Some(id),
            clicks: if clicked { ctx.clicks.max(1) } else { 0 },
            secondary_clicked: live && ctx.secondary == Some(id),
            middle_clicked: live && ctx.middle_clicked == Some(id),
            focused,
            lost_focus: !focused && ctx.focus_held.contains(&id),
            released: live && ctx.released == Some(id),
            ring: 0.0,
            changed: false,
            submitted: false,
            pasted: false,
            closed: false,
        }
    }

    /// Registers a widget, which the pointer passes through when `passive`.
    pub(super) fn widget(&mut self, id: Id, node: u32, passive: bool) {
        self.ctx.widgets.push((id, node));
        if passive {
            self.ctx.passive.insert(id);
        }
    }

    /// Registers a widget that only shows something, such as an image or an icon. In a widget
    /// that takes presses, such as a card clicked as a whole, its presses go to that widget.
    pub(super) fn decoration(&mut self, id: Id, node: u32) {
        self.ctx.widgets.push((id, node));
        self.ctx.decorations.push((id, node));
    }

    pub(super) fn open(&mut self, style: Style, element: Content) -> u32 {
        let node = self.ctx.tree.open(style);
        self.ctx.elements.push(element);
        node
    }

    pub(super) fn leaf(&mut self, style: Style, content: (f32, f32), element: Content) -> u32 {
        let node = self.ctx.tree.leaf(style, content);
        self.ctx.elements.push(element);
        debug_assert_eq!(self.ctx.elements.len(), self.ctx.tree.nodes.len());
        debug_assert_ne!(node, NONE);
        node
    }

    /// A single-line text leaf that does not shrink.
    pub(super) fn text_leaf(
        &mut self,
        text: impl Display,
        size: f32,
        color: Color,
        bold: bool,
    ) -> u32 {
        let text = self.push_text(text);
        self.text_leaf_range(text, size, color, bold)
    }

    pub(super) fn text_leaf_range(
        &mut self,
        text: Range<u32>,
        size: f32,
        color: Color,
        bold: bool,
    ) -> u32 {
        self.text_node(TextSpec {
            text,
            font: match bold {
                true => Font::ui(size).bold(),
                false => Font::ui(size),
            },
            color,
            wrap: false,
            line_clamp: None,
            shrink: false,
            line_height: None,
            align: Align::Start,
            width: Sizing::Fit,
        })
    }

    pub(super) fn text_node(&mut self, spec: TextSpec) -> u32 {
        let TextSpec {
            ref text,
            font: face,
            wrap,
            shrink,
            ..
        } = spec;
        let ctx = &mut *self.ctx;
        let s = &ctx.strings[text.start as usize..text.end as usize];
        let width = |s: &str| self.renderer.font_system().measure(face, s);
        let m = self.renderer.font_system().metrics(face);
        let metrics = LineBox::new(&m, face.size, spec.line_height);
        // Minimum width: the widest unbreakable unit when wrapping, the ellipsis when truncating.
        let (content, min) = if wrap {
            let (w, min) = ctx.labels.widths(face, s, || {
                crate::wrap::measure(
                    s,
                    crate::wrap::LabelMeasure::new(self.renderer.font_system(), face, s),
                )
            });
            (w.ceil(), Some(min.ceil()))
        } else {
            (
                width(s).ceil(),
                shrink.then(|| width(crate::wrap::ELLIPSIS)),
            )
        };
        let style = Style::default().w(spec.width);
        let node = match min {
            Some(min) => (self.ctx.tree).wrap_leaf(style, (content, metrics.line), min),
            None => self.ctx.tree.leaf(style, (content, metrics.line)),
        };
        // First baseline, for baseline alignment.
        self.ctx.tree.set_baseline(node, crate::paint::baseline_in(&m, metrics.line));
        self.ctx.elements.push(Content::Text {
            text: spec.text,
            font: face,
            color: spec.color,
            wrap,
            line_clamp: spec.line_clamp,
            lines: 0..0,
            ellipsis: false,
            metrics,
            align: spec.align,
            selection: 0..0,
        });
        node
    }

    pub(super) fn push_text(&mut self, text: impl Display) -> Range<u32> {
        let start = self.ctx.strings.len() as u32;
        let _ = write!(self.ctx.strings, "{text}");
        start..self.ctx.strings.len() as u32
    }

    pub(super) fn measure(&self, range: Range<u32>, size: f32) -> f32 {
        let text = &self.ctx.strings[range.start as usize..range.end as usize];
        self.renderer.font_system().measure(Font::ui(size), text).ceil()
    }

    pub(super) fn glyph_height(&self, size: f32) -> f32 {
        let m = self.renderer.font_system().metrics(Font::ui(size));
        (m.ascent + m.descent).ceil()
    }
}
