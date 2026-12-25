//! 头像的绘制：圆形裁剪、首字母占位与按尺寸适配。

use super::*;

impl Widget for Avatar<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.next_id(Kind::Image);
        let response = ui.respond(id);
        let size = self.size;
        // In a group: counted, shown only up to the group's limit, and ringed.
        let grouped = ui.avatars.as_mut().map(|group| {
            group.count += 1;
            group.size = size;
            group.first.get_or_insert(size);
            group.count <= group.max
        });
        if grouped == Some(false) {
            return response;
        }
        let outer = match grouped {
            Some(_) => disc(size + 2.0 * RING).bg(ui.ctx.theme.background),
            None => disc(size),
        };
        let node = ui.open(outer, Content::Box);
        ui.decoration(id, node);
        let picture = self.image.and_then(|source| {
            let side = (size * ui.renderer.scale()).round().max(1.0) as u32;
            // Made once for this picture at this size.
            type Kept = Option<(u64, u32, Bitmap)>;
            ui.local_mut(
                (id, "avatar"),
                || None,
                |kept: &mut Kept| {
                    let stale =
                        |&(of, at, _): &(u64, u32, Bitmap)| of != source.key() || at != side;
                    if kept.as_ref().is_none_or(stale) {
                        *kept = circle(source, side).map(|round| (source.key(), side, round));
                    }
                    kept.as_ref().map(|(_, _, round)| round.clone())
                },
            )
        });
        let inner = disc(size);
        match picture {
            Some(round) => {
                ui.leaf(inner, (size, size), Content::Image(round));
            }
            None => {
                let style = Style {
                    gradient: self.gradient,
                    ..inner.bg(self.background)
                };
                ui.open(style, Content::Box);
                let name = &ui.ctx.strings[self.name.start as usize..self.name.end as usize];
                let letters = Initials(initials(name));
                ui.widget_text(letters)
                    .text_px(size * 0.4)
                    .font_medium()
                    .text_color(self.text_color);
                ui.ctx.tree.close();
            }
        }
        ui.ctx.tree.close();
        ui.describe(id, node, accesskit::Role::Image).label = self.name;
        response
    }
}
