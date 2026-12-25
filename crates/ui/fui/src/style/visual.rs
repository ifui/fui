//! 背景、圆角、边框、阴影与透明度。

use super::*;

impl Style {
    /// Sets the background color.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// use fui::Color;
    ///
    /// let style = Style::row().bg(Color::hex(0xf4f4f5));
    /// assert!(style.background.is_some());
    /// ```
    pub fn bg(mut self, color: Color) -> Style {
        self.background = Some(color);
        self
    }

    /// Paints `gradient` over the background color, inside a solid border and under a dashed or
    /// dotted one.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Color, Gradient, Style};
    ///
    /// let blue = Color::hex(0x2563eb);
    /// let header = Style::row().bg_gradient(Gradient::linear(90.0, blue, blue.alpha(0.0)));
    /// assert!(header.gradient.is_some());
    /// ```
    pub fn bg_gradient(mut self, gradient: Gradient) -> Style {
        self.gradient = Some(gradient);
        self
    }

    /// Sets the radius of every corner. Above half the height, the ends are fully round.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Corners, Style};
    ///
    /// assert_eq!(Style::row().rounded(6).radius, Corners::all(6.0));
    /// ```
    pub fn rounded(mut self, radius: impl Length) -> Style {
        self.radius = Corners::all(radius.px());
        self
    }

    /// Sets the radius of the top corners.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().rounded(6).rounded_t(0).radius.top_left, 0.0);
    /// ```
    pub fn rounded_t(mut self, radius: impl Length) -> Style {
        let r = radius.px();
        self.radius.top_left = r;
        self.radius.top_right = r;
        self
    }

    /// Sets the radius of the right corners.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().rounded(6).rounded_r(0).radius.top_right, 0.0);
    /// ```
    pub fn rounded_r(mut self, radius: impl Length) -> Style {
        let r = radius.px();
        self.radius.top_right = r;
        self.radius.bottom_right = r;
        self
    }

    /// Sets the radius of the bottom corners.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().rounded(6).rounded_b(0).radius.bottom_right, 0.0);
    /// ```
    pub fn rounded_b(mut self, radius: impl Length) -> Style {
        let r = radius.px();
        self.radius.bottom_right = r;
        self.radius.bottom_left = r;
        self
    }

    /// Sets the radius of the left corners.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().rounded(6).rounded_l(0).radius.top_left, 0.0);
    /// ```
    pub fn rounded_l(mut self, radius: impl Length) -> Style {
        let r = radius.px();
        self.radius.top_left = r;
        self.radius.bottom_left = r;
        self
    }

    /// Sets the radius of the top left corner.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().rounded(6).rounded_tl(0).radius.top_left, 0.0);
    /// ```
    pub fn rounded_tl(mut self, radius: impl Length) -> Style {
        let r = radius.px();
        self.radius.top_left = r;
        self
    }

    /// Sets the radius of the top right corner.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().rounded(6).rounded_tr(0).radius.top_right, 0.0);
    /// ```
    pub fn rounded_tr(mut self, radius: impl Length) -> Style {
        let r = radius.px();
        self.radius.top_right = r;
        self
    }

    /// Sets the radius of the bottom right corner.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().rounded(6).rounded_br(0).radius.bottom_right, 0.0);
    /// ```
    pub fn rounded_br(mut self, radius: impl Length) -> Style {
        let r = radius.px();
        self.radius.bottom_right = r;
        self
    }

    /// Sets the radius of the bottom left corner.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::row().rounded(6).rounded_bl(0).radius.bottom_left, 0.0);
    /// ```
    pub fn rounded_bl(mut self, radius: impl Length) -> Style {
        let r = radius.px();
        self.radius.bottom_left = r;
        self
    }

    /// Sets a border drawn inside the edges.
    ///
    /// It is drawn whole physical pixels wide, the same on every side: at least one, and else
    /// the width at the display scale rounded down, so a 1 px border is one pixel below 200%.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// use fui::Color;
    ///
    /// let style = Style::column().border(1, Color::hex(0xe4e4e7));
    /// assert_eq!(style.border.map(|(w, _)| w), Some(1.0));
    /// ```
    pub fn border(mut self, width: impl Length, color: Color) -> Style {
        self.border = Some((width.px(), color));
        self
    }

    /// Draws the border in dashes, spaced evenly around the edges.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{BorderStyle, Color, Style};
    ///
    /// // A drop zone.
    /// let zone = Style::column().border(1, Color::hex(0xa1a1aa)).border_dashed();
    /// assert_eq!(zone.border_style, BorderStyle::Dashed);
    /// ```
    pub fn border_dashed(mut self) -> Style {
        self.border_style = BorderStyle::Dashed;
        self
    }

    /// Draws the border in round dots, spaced evenly around the edges.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{BorderStyle, Color, Style};
    ///
    /// let style = Style::column().border(2, Color::hex(0xa1a1aa)).border_dotted();
    /// assert_eq!(style.border_style, BorderStyle::Dotted);
    /// ```
    pub fn border_dotted(mut self) -> Style {
        self.border_style = BorderStyle::Dotted;
        self
    }

    /// Draws the border as one line, the default.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{BorderStyle, Color, Style};
    ///
    /// let style = Style::column().border(1, Color::hex(0xe4e4e7)).border_dashed().border_solid();
    /// assert_eq!(style.border_style, BorderStyle::Solid);
    /// ```
    pub fn border_solid(mut self) -> Style {
        self.border_style = BorderStyle::Solid;
        self
    }

    /// Clips children beyond the node's bounds, following its corner radius when rounded.
    ///
    /// Along its layout direction the node then no longer grows with its content. Give it a size,
    /// let it grow, or set a maximum size, up to which it fits its content. With none of these it
    /// shrinks to its padding there.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert!(Style::row().overflow_hidden().clip);
    /// ```
    pub fn overflow_hidden(mut self) -> Style {
        self.clip = true;
        self
    }

    /// Sets an outer shadow with a vertical `offset`, no horizontal offset and no spread.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// use fui::Color;
    ///
    /// let style = Style::column().shadow(12, 2, Color::hex(0x000000).alpha(0.1));
    /// assert!(style.shadow.is_some());
    /// ```
    pub fn shadow(self, blur: impl Length, offset: impl Length, color: Color) -> Style {
        self.box_shadow(BoxShadow::new(blur, color).offset(0, offset))
    }

    /// Sets a single outer `shadow`, replacing any shadow already set.
    /// The shadow does not affect the box's layout or hit area.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::{BoxShadow, Style};
    /// # fui::doctest::show(move |ui| {
    /// let shadow = BoxShadow::new(8, ui.theme().shadow).offset(4, 2);
    /// ui.container(Style::column().size(160, 80).box_shadow(shadow));
    /// # });
    /// ```
    pub fn box_shadow(mut self, shadow: BoxShadow) -> Style {
        self.shadow = Some(Shadow {
            blur: shadow.blur,
            offset: shadow.offset.1,
            color: shadow.color,
        });
        self.shadow_offset_x = shadow.offset.0;
        self.shadow_spread = shadow.spread;
        self
    }

    /// Sets the focus ring outside the border.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// use fui::Color;
    ///
    /// let style = Style::row().ring(3, Color::hex(0x2563eb).alpha(0.3));
    /// assert!(style.ring.is_some());
    /// ```
    pub fn ring(mut self, width: impl Length, color: Color) -> Style {
        self.ring = Some((width.px(), color));
        self
    }

    /// Sets the subtree opacity (0–1).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Style;
    ///
    /// assert_eq!(Style::column().opacity(0.5).opacity, 0.5);
    /// ```
    pub fn opacity(mut self, opacity: f32) -> Style {
        self.opacity = opacity.clamp(0.0, 1.0);
        self
    }
}
