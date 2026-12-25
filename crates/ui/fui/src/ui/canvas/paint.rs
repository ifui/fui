//! 画布（Canvas）的放置：录制绘制命令、注册绘制内容与无障碍描述、跟踪输入法光标。

use super::*;

impl Canvas<'_, '_> {
    /// Places the canvas and returns its interaction result. `draw` runs immediately and records
    /// drawing commands with a [`Painter`], which are drawn at the canvas's position after
    /// layout.
    ///
    /// The canvas is not redrawn while the recorded commands match the previous frame's.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Rect;
    /// # fui::doctest::show(move |ui| {
    /// let dot = ui.canvas(12, 12).paint(|p| {
    ///     let color = if p.response().hovered() {
    ///         p.theme().accent
    ///     } else {
    ///         p.theme().border_strong
    ///     };
    ///     p.rounded(Rect::new(0.0, 0.0, 12.0, 12.0), 6.0, color);
    /// });
    /// if dot.clicked() {
    ///     // Toggle something.
    /// }
    /// # });
    /// ```
    pub fn paint(self, draw: impl FnOnce(&mut Painter<'_>)) -> Response {
        let ui = self.ui;
        let id = ui.next_id(Kind::Canvas);
        let mut response = ui.respond(id);
        if self.track_pointer && response.hovered {
            ui.ctx.pointer_tracked = true;
        }
        if self.focusable {
            (response.focused, response.ring) = ui.take_focus(id, self.keys);
        }
        let size = ui.ctx.local_rect_of(id).map_or((0.0, 0.0), |r| (r.w, r.h));
        let start = ui.ctx.cmds.len() as u32;
        let ctx = &mut *ui.ctx;
        let (cmds, strings, paths, replay_path, theme) = (
            &mut ctx.cmds,
            &mut ctx.strings,
            &mut ctx.paths,
            &mut ctx.replay_path,
            &ctx.theme,
        );
        let ime = self.ime && response.focused;
        let mut painter = Painter {
            cmds,
            strings,
            paths,
            replay_path,
            renderer: ui.renderer,
            theme,
            size,
            response,
            opaque: false,
            ime: ime.then_some(&ctx.input),
            caret: None,
        };
        draw(&mut painter);
        let (opaque, caret) = (painter.opaque, painter.caret);
        let cmds = start..ui.ctx.cmds.len() as u32;
        let theme = ui.ctx.theme;
        let style = Style::default().w(self.width).h(self.height).rounded(self.radius);
        let style = style.focus_ring(&theme, response.ring);
        let node = ui.leaf(style, (0.0, 0.0), Content::Drawing { cmds, size });
        match self.decoration {
            true => ui.decoration(id, node),
            false => ui.widget(id, node, self.passive),
        }
        if self.focusable {
            ui.focus_order(id, node);
        }
        if ime {
            // Without a caret, candidates open at the canvas.
            let caret = caret.unwrap_or(Rect::new(0.0, 0.0, size.0, size.1));
            ui.ctx.ime = Some(ImeTarget { id, node, caret });
        }
        let described = self.role.is_some()
            || self.label.is_some()
            || self.aria_description.is_some()
            || self.value.is_some()
            || self.range.is_some();
        if described {
            let role = self.role.unwrap_or(accesskit::Role::Image);
            let disabled = ui.disabled;
            let access = ui.describe(id, node, role);
            access.label = self.label.unwrap_or(0..0);
            access.description = self.aria_description.unwrap_or(0..0);
            access.value = self.value.unwrap_or(0..0);
            access.numeric = self.range.map(|(value, min, max)| (value, min, max, None));
            access.disabled = disabled;
        }
        if opaque {
            ui.ctx.opaque.push(node);
        }
        response
    }
}
