//! `Widget for RichText`：连接链接焦点、按主题解析片段外观、测量与换行布局、绘制内容及无障碍描述。

use super::*;

impl<K> Widget for RichText<K> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let disabled = ui.disabled;
        let mut response = ui.respond(self.id);
        // Links take focus and claim Space and Enter only when the paragraph is enabled.
        for i in self.links.start as usize..self.links.end as usize {
            let (id, run) = ui.ctx.links[i];
            let (start, end) = ui.ctx.runs[run as usize].text;
            if start < end {
                let (_, ring) = ui.take_focus(id, KeySet::ACTIVATE);
                ui.ctx.runs[run as usize].ring = ring;
            }
        }
        let ctx = &mut *ui.ctx;
        let theme = ctx.theme;
        let runs = self.runs.start as usize..self.runs.end as usize;
        for run in &mut ctx.runs[runs.clone()] {
            if disabled {
                (run.hover, run.pressed, run.ring) = (0.0, false, 0.0);
            }
            run.look = look(run, &theme, self.size, self.color, self.font);
            run.look.font.tabular_nums = run.tabular_nums.unwrap_or(self.tabular_nums);
        }
        let fonts = ui.renderer.font_system();
        let face = Font::ui(self.size);
        let s = &ctx.strings[self.text.start as usize..self.text.end as usize];
        let mut widths = RunWidths {
            fonts,
            runs: &ctx.runs[runs],
            base: self.text.start,
            font: face,
        };
        let m = fonts.metrics(face);
        let metrics = LineBox::new(&m, self.size, self.line_height);
        // Minimum width: the widest unbreakable part when wrapping, the ellipsis when truncating.
        let (content, min) = if self.wrap {
            let (w, min) = crate::wrap::measure(s, widths);
            (w.ceil(), min.ceil())
        } else {
            let w = widths.width(s, 0..s.len());
            (w.ceil(), fonts.measure(face, crate::wrap::ELLIPSIS))
        };
        let style = Style::default().w(self.width);
        let node = ctx.tree.wrap_leaf(style, (content, metrics.line), min);
        ctx.tree.set_baseline(node, crate::paint::baseline_in(&m, metrics.line));
        ctx.elements.push(Content::Rich {
            text: self.text.clone(),
            font: face,
            color: self.color,
            wrap: self.wrap,
            line_clamp: self.line_clamp,
            runs: self.runs.clone(),
            links: self.links.clone(),
            lines: 0..0,
            pieces: 0..0,
            metrics,
            ellipsis: None,
            align: self.align,
            selection: 0..0,
        });
        if self.selectable {
            ctx.widgets.push((self.id, node));
            ctx.selectables.push((self.id, node));
            if ctx.hot == Some(self.id) || ctx.active == Some(self.id) {
                ctx.cursor = CursorIcon::Text;
            }
        }
        // A link without text has nothing to point at or name.
        let links = (self.links.start as usize..self.links.end as usize).filter(|&i| {
            let (start, end) = ctx.runs[ctx.links[i].1 as usize].text;
            start < end
        });
        if !disabled {
            for i in links.clone() {
                let (id, _) = ctx.links[i];
                ctx.widgets.push((id, node));
                ctx.focusables.push((id, node));
            }
            if self.hovered {
                ctx.cursor = CursorIcon::Pointer;
            }
        }
        ui.describe(self.id, node, Role::Label).value = self.text;
        for i in self.links.start as usize..self.links.end as usize {
            let (id, run) = ui.ctx.links[i];
            let (start, end) = ui.ctx.runs[run as usize].text;
            if start == end {
                continue;
            }
            let access = ui.describe(id, node, Role::Link);
            (access.label, access.own_rect, access.disabled) = (start..end, true, disabled);
        }
        response.clicked = self.any_clicked && !disabled;
        response.middle_clicked = self.any_middle_clicked && !disabled;
        response.hovered |= self.hovered && !disabled;
        response
    }
}

/// Room on each side of inline code, in logical pixels.
pub(super) const CODE_PAD: f32 = 4.0;

/// Room on each side of a tag's text.
pub(super) const TAG_PAD: f32 = 6.0;

/// Returns how `run` is drawn in a paragraph of `size` in `color` whose containers give `inherited`,
/// from its settings, its kind and the theme.
pub(super) fn look(
    run: &Run,
    t: &Theme,
    size: f32,
    color: Color,
    inherited: InheritedFont,
) -> Look {
    let kind = match run.mono || run.kind == RunKind::Code {
        true => FontKind::Mono,
        false => inherited.kind.unwrap_or(FontKind::Ui),
    };
    let weight = run.weight.or(inherited.weight).unwrap_or_default();
    let mut font = Font::new(kind, size).weight(weight);
    font.italic = run.italic.or(inherited.italic).unwrap_or(false);
    let hover = run.hover;
    let (ink, background, pad, radius) = match run.kind {
        RunKind::Text => (color, None, 0.0, t.radius_sm),
        RunKind::Code => (color, Some(t.muted), CODE_PAD, t.radius_sm),
        // As a link button.
        RunKind::Link => (t.accent.mix(t.accent_hover, hover), None, 0.0, t.radius_sm),
        RunKind::Tag => {
            // A neutral badge, darker under the pointer and more when held.
            let (bg, fg) = Tone::Neutral.colors(t);
            let shade = if run.pressed { 0.1 } else { 0.06 * hover };
            (fg, Some(bg.mix(fg, shade)), TAG_PAD, f32::MAX)
        }
    };
    let underline = match run.kind {
        RunKind::Link => hover,
        _ => 0.0,
    };
    Look {
        font,
        color: run.color.unwrap_or(ink),
        background: run.background.or(background),
        pad,
        radius,
        underline: if run.underline { 1.0 } else { underline },
        line_through: run.line_through,
    }
}
