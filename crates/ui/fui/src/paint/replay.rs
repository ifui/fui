//! 重放绘图指令（`Cmd`）：矩形、线条、圆、文本、图标和自定义路径。

use super::*;

pub(super) fn replay(
    frame: &mut Frame<'_>,
    cmd: &Cmd,
    strings: &str,
    (paths, replay_path): (&PathList, Option<ReplayPath>),
    (ox, oy): (f32, f32),
    clip: Rect,
) {
    match *cmd {
        Cmd::Rect {
            rect,
            color,
            radius,
        } => {
            frame.rect_clipped(
                Rect::new(rect.x + ox, rect.y + oy, rect.w, rect.h),
                radius,
                color,
                clip,
            );
        }
        Cmd::Line {
            from,
            to,
            width,
            color,
        } => {
            frame.stroke(
                &[Stroke::Line(from.0 + ox, from.1 + oy, to.0 + ox, to.1 + oy)],
                width,
                color,
                clip,
            );
        }
        Cmd::Circle {
            center,
            radius,
            width,
            color,
        } => {
            frame.stroke(
                &[Stroke::Circle(center.0 + ox, center.1 + oy, radius)],
                width,
                color,
                clip,
            );
        }
        Cmd::Text {
            at,
            text,
            font,
            color,
        } => {
            let m = frame.metrics(font);
            let s = &strings[text.0 as usize..text.1 as usize];
            let baseline = baseline_of(frame, at.1 + oy, &m, m.ascent + m.descent);
            frame.text(font, (at.0 + ox, baseline), s, color, clip);
        }
        Cmd::Icon { name, rect, color } => {
            // Snap to physical pixels: sharper lines and one shared mask per icon.
            let scale = frame.scale();
            let snap = |v: f32| round_half_up(v * scale) / scale;
            let rect = Rect::new(snap(rect.x + ox), snap(rect.y + oy), rect.w, rect.h);
            let shapes = Shapes::of(name, rect, scale);
            frame.stroke(shapes.as_slice(), shapes.width(), color, clip);
        }
        Cmd::Path { index, .. } => {
            if let Some(draw) = replay_path {
                draw(paths, index, frame, (ox, oy), clip);
            }
        }
    }
}
