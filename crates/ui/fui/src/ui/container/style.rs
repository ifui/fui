//! 容器基础样式转发：尺寸、圆角、边框等 `Style` 构建器方法。

use super::*;

impl<'u, 'a> Container<'u, 'a> {
    styled! {
        w(width: impl Into<Sizing>) => ".w(240)";
        h(height: impl Into<Sizing>) => ".h(48)";
        size(width: impl Into<Sizing>, height: impl Into<Sizing>) => ".size(240, 48)";
        w_fill() => ".w_fill()";
        h_fill() => ".h_fill()";
        fill() => ".fill()";
        min_w(size: impl Length) => ".min_w(200)";
        max_w(size: impl Length) => ".max_w(320)";
        min_h(size: impl Length) => ".min_h(48)";
        max_h(size: impl Length) => ".max_h(240)";
        p(padding: impl Length) => ".p(16)";
        px(padding: impl Length) => ".px(16)";
        py(padding: impl Length) => ".py(8)";
        pt(padding: impl Length) => ".pt(8)";
        pr(padding: impl Length) => ".pr(8)";
        pb(padding: impl Length) => ".pb(8)";
        pl(padding: impl Length) => ".pl(8)";
        padding(padding: Edges) => ".padding(fui::Edges::xy(16, 8))";
        gap(gap: impl Length) => ".gap(8)";
        justify_start() => ".justify_start()";
        justify_center() => ".w_fill().justify_center()";
        justify_end() => ".w_fill().justify_end()";
        justify_between() => ".w_fill().justify_between()";
        justify_around() => ".w_fill().justify_around()";
        justify_evenly() => ".w_fill().justify_evenly()";
        items_baseline() => ".items_baseline()";
        self_start() => ".self_start()";
        self_center() => ".self_center()";
        self_end() => ".self_end()";
        self_stretch() => ".self_stretch()";
        justify_self_start() => ".justify_self_start()";
        justify_self_center() => ".justify_self_center()";
        justify_self_end() => ".justify_self_end()";
        aspect_ratio(ratio: f32) => ".w(160).aspect_ratio(16.0 / 9.0)";
        gap_x(gap: impl Length) => ".flex_wrap().gap_x(6)";
        gap_y(gap: impl Length) => ".flex_wrap().gap_y(12)";
        layout_priority(priority: f32) => ".layout_priority(1.0)";
        col_span(columns: u32) => ".col_span(2)";
        offset(x: impl Length, y: impl Length) => ".offset(4, -4)";
        m(margin: impl Length) => ".m(8)";
        mx(margin: impl Length) => ".mx(8)";
        my(margin: impl Length) => ".my(8)";
        mt(margin: impl Length) => ".mt(8)";
        mr(margin: impl Length) => ".mr(8)";
        mb(margin: impl Length) => ".mb(8)";
        ml(margin: impl Length) => ".ml(8)";
        margin(margin: Edges) => ".margin(fui::Edges::xy(16, 8))";
        absolute() => ".absolute().top(0).right(0)";
        top(distance: impl Length) => ".absolute().top(8)";
        right(distance: impl Length) => ".absolute().right(8)";
        bottom(distance: impl Length) => ".absolute().bottom(8)";
        left(distance: impl Length) => ".absolute().left(8)";
        inset(distance: impl Length) => ".absolute().inset(0)";
        inset_x(distance: impl Length) => ".absolute().inset_x(0).bottom(0)";
        inset_y(distance: impl Length) => ".absolute().inset_y(0).left(0)";
        items_start() => ".items_start()";
        items_center() => ".items_center()";
        items_end() => ".items_end()";
        items_stretch() => ".items_stretch()";
        center() => ".size(200, 80).center()";
        flex_row() => ".flex_row()";
        flex_col() => ".flex_col()";
        flex_wrap() => ".flex_wrap().gap(4)";
        bg(color: Color) => ".bg(fui::Color::hex(0xf4f4f5))";
        bg_gradient(gradient: Gradient) => ".bg_gradient(fui::Gradient::linear(90.0, fui::Color::hex(0xf4f4f5), fui::Color::hex(0xe4e4e7)))";
        rounded(radius: impl Length) => ".rounded(6)";
        rounded_t(radius: impl Length) => ".rounded(6).rounded_t(0)";
        rounded_r(radius: impl Length) => ".rounded(6).rounded_r(0)";
        rounded_b(radius: impl Length) => ".rounded(6).rounded_b(0)";
        rounded_l(radius: impl Length) => ".rounded(6).rounded_l(0)";
        rounded_tl(radius: impl Length) => ".rounded(6).rounded_tl(0)";
        rounded_tr(radius: impl Length) => ".rounded(6).rounded_tr(0)";
        rounded_br(radius: impl Length) => ".rounded(6).rounded_br(0)";
        rounded_bl(radius: impl Length) => ".rounded(6).rounded_bl(0)";
        border(width: impl Length, color: Color) => ".border(1, fui::Color::hex(0xe4e4e7))";
        border_dashed() => ".border(1, fui::Color::hex(0xa1a1aa)).border_dashed()";
        border_dotted() => ".border(2, fui::Color::hex(0xa1a1aa)).border_dotted()";
        border_solid() => ".border(1, fui::Color::hex(0xe4e4e7)).border_dashed().border_solid()";
        overflow_hidden() => ".w(80).overflow_hidden()";
        shadow(blur: impl Length, offset: impl Length, color: Color) => ".shadow(12, 2, fui::Color::hex(0x000000).alpha(0.1))";
        box_shadow(shadow: BoxShadow) => ".box_shadow(fui::BoxShadow::new(8, fui::Color::hex(0x000000).alpha(0.1)).offset(4, 2))";
        ring(width: impl Length, color: Color) => ".ring(3, fui::Color::hex(0x2563eb).alpha(0.3))";
        opacity(opacity: f32) => ".opacity(0.5)";
    }

    /// Replaces the whole style. Later methods adjust it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{Style, Theme};
    /// fn panel(t: &Theme) -> Style {
    ///     Style::column().w(280).p(16).gap(12).bg(t.muted)
    /// }
    /// # fui::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// ui.column().style(panel(&t)).h_fill().children(|ui| {
    ///     ui.heading("Rules");
    /// });
    /// # });
    /// ```
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// The theme's [`radius_sm`](crate::Theme::radius_sm).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().px(6).bg_muted().rounded_sm().children(|ui| {
    ///     ui.text("Tag").text_sm();
    /// });
    /// # });
    /// ```
    pub fn rounded_sm(self) -> Self {
        let r = self.ui.ctx.theme.radius_sm;
        self.rounded(r)
    }

    /// The theme's control [`radius`](crate::Theme::radius).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().p(8).bordered().rounded_md().children(|ui| {
    ///     ui.text("Framed");
    /// });
    /// # });
    /// ```
    pub fn rounded_md(self) -> Self {
        let r = self.ui.ctx.theme.radius;
        self.rounded(r)
    }

    /// The theme's [`radius_lg`](crate::Theme::radius_lg).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().p(16).bg_muted().rounded_lg().children(|ui| {
    ///     ui.text("A panel");
    /// });
    /// # });
    /// ```
    pub fn rounded_lg(self) -> Self {
        let r = self.ui.ctx.theme.radius_lg;
        self.rounded(r)
    }

    /// Fully rounded ends.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().px(10).py(2).bg_muted().rounded_full().children(|ui| {
    ///     ui.text("12").text_sm();
    /// });
    /// # });
    /// ```
    pub fn rounded_full(self) -> Self {
        self.rounded(9999)
    }

    themed_corners! {
        rounded_t_sm => rounded_t(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the top corners";
        rounded_t_md => rounded_t(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the top corners";
        rounded_t_lg => rounded_t(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the top corners";
        rounded_t_full => rounded_t(|_| 9999.0), "a radius large enough to round them fully", "the top corners";
        rounded_r_sm => rounded_r(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the right corners";
        rounded_r_md => rounded_r(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the right corners";
        rounded_r_lg => rounded_r(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the right corners";
        rounded_r_full => rounded_r(|_| 9999.0), "a radius large enough to round them fully", "the right corners";
        rounded_b_sm => rounded_b(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the bottom corners";
        rounded_b_md => rounded_b(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the bottom corners";
        rounded_b_lg => rounded_b(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the bottom corners";
        rounded_b_full => rounded_b(|_| 9999.0), "a radius large enough to round them fully", "the bottom corners";
        rounded_l_sm => rounded_l(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the left corners";
        rounded_l_md => rounded_l(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the left corners";
        rounded_l_lg => rounded_l(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the left corners";
        rounded_l_full => rounded_l(|_| 9999.0), "a radius large enough to round them fully", "the left corners";
        rounded_tl_sm => rounded_tl(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the top left corner";
        rounded_tl_md => rounded_tl(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the top left corner";
        rounded_tl_lg => rounded_tl(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the top left corner";
        rounded_tl_full => rounded_tl(|_| 9999.0), "a radius large enough to round them fully", "the top left corner";
        rounded_tr_sm => rounded_tr(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the top right corner";
        rounded_tr_md => rounded_tr(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the top right corner";
        rounded_tr_lg => rounded_tr(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the top right corner";
        rounded_tr_full => rounded_tr(|_| 9999.0), "a radius large enough to round them fully", "the top right corner";
        rounded_br_sm => rounded_br(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the bottom right corner";
        rounded_br_md => rounded_br(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the bottom right corner";
        rounded_br_lg => rounded_br(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the bottom right corner";
        rounded_br_full => rounded_br(|_| 9999.0), "a radius large enough to round them fully", "the bottom right corner";
        rounded_bl_sm => rounded_bl(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the bottom left corner";
        rounded_bl_md => rounded_bl(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the bottom left corner";
        rounded_bl_lg => rounded_bl(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the bottom left corner";
        rounded_bl_full => rounded_bl(|_| 9999.0), "a radius large enough to round them fully", "the bottom left corner";
    }

    /// A 1 logical pixel border in the theme's [`border`](crate::Theme::border) color.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().p(8).bordered().rounded_md().children(|ui| {
    ///     ui.text("Outlined");
    /// });
    /// # });
    /// ```
    pub fn bordered(self) -> Self {
        let c = self.ui.ctx.theme.border;
        self.border(1, c)
    }
}
