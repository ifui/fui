//! 文本组件：字体继承、排版测量与绘制。

mod typography;

use std::fmt::Display;

use accesskit::Role;
use fui_render::{Color, Font, FontKind, FontWeight};

use super::{Element, Kind, Response, TextSpec, Ui, Widget};
use crate::id::Id;
use crate::input::CursorIcon;
use crate::style::{Align, Length, Sizing};

/// The font settings a container gives the text inside, which a text sets over.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct InheritedFont {
    pub(crate) weight: Option<FontWeight>,
    pub(crate) italic: Option<bool>,
    pub(crate) kind: Option<FontKind>,
}

impl InheritedFont {
    /// What `self` sets, and what `outer` sets where it does not.
    pub(crate) fn over(self, outer: InheritedFont) -> InheritedFont {
        InheritedFont {
            weight: self.weight.or(outer.weight),
            italic: self.italic.or(outer.italic),
            kind: self.kind.or(outer.kind),
        }
    }
}

/// A piece of text, declared with [`Ui::text`], [`Ui::heading`] or [`Ui::title`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// let danger = ui.theme().danger;
/// ui.text("Insufficient balance").font_bold().text_color(danger);
/// ui.text("Order 20261118").mono().selectable();
/// ui.text("Shortened when it does not fit on one line").truncate().muted();
/// # });
/// ```
#[derive(Debug)]
pub struct Text {
    id: Id,
    spec: TextSpec,
    heading: bool,
    selectable: bool,
}

impl<'a> Ui<'a> {
    /// A piece of text, wrapping to its container's width in the inherited color and size.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Regular text");
    /// ui.text("Secondary note").muted().text_sm();
    /// ui.text(format_args!("{} items", 12));
    /// # });
    /// ```
    pub fn text(&mut self, text: impl Display) -> Element<'_, 'a, Text> {
        let line_height = self.line_height;
        self.widget_text(text).with(|t| t.spec.line_height = line_height)
    }

    /// Text in a widget's own style: without the line height of the containers around it.
    pub(crate) fn widget_text(&mut self, text: impl Display) -> Element<'_, 'a, Text> {
        let text = self.push_text(text);
        self.text_from(text)
    }

    pub(crate) fn text_from(&mut self, text: std::ops::Range<u32>) -> Element<'_, 'a, Text> {
        let id = self.next_id(Kind::Text);
        let theme = &self.ctx.theme;
        let mut font = Font::ui(self.text_size.unwrap_or(theme.font_size));
        font.tabular_nums = self.tabular_nums;
        let inherited = self.font;
        font.weight = inherited.weight.unwrap_or(font.weight);
        font.italic = inherited.italic.unwrap_or(false);
        font.kind = inherited.kind.unwrap_or(font.kind);
        let spec = TextSpec {
            text,
            font,
            color: self.text_color.unwrap_or(theme.foreground),
            wrap: !self.single_line,
            line_clamp: None,
            shrink: true,
            line_height: None,
            align: Align::Start,
            width: Sizing::Fit,
        };
        let text = Text {
            id,
            spec,
            heading: false,
            selectable: false,
        };
        Element::new(self, text)
    }

    /// A bold heading in the theme's heading size.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.heading("Account");
    /// ui.text("Manage sign-in methods and passwords.");
    /// # });
    /// ```
    pub fn heading(&mut self, text: impl Display) -> Element<'_, 'a, Text> {
        let text = self.push_text(text);
        self.heading_from(text)
    }

    pub(crate) fn heading_from(&mut self, text: std::ops::Range<u32>) -> Element<'_, 'a, Text> {
        let size = self.ctx.theme.font_size_heading;
        self.bold_heading(text, size)
    }

    fn bold_heading(&mut self, text: std::ops::Range<u32>, size: f32) -> Element<'_, 'a, Text> {
        let color = self.ctx.theme.foreground;
        self.text_from(text)
            .text_px(size)
            .text_color(color)
            .font(FontKind::Ui)
            .not_italic()
            .font_bold()
            .with(|t| t.heading = true)
    }

    /// A bold title in the theme's title size.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.title("Settings");
    /// # });
    /// ```
    pub fn title(&mut self, text: impl Display) -> Element<'_, 'a, Text> {
        let text = self.push_text(text);
        let size = self.ctx.theme.font_size_title;
        self.bold_heading(text, size)
    }
}

impl Element<'_, '_, Text> {
    /// The horizontal alignment of each line: start (default), center or end.
    ///
    /// It matters only when the widget is wider than its text.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Align;
    /// # fui::doctest::show(move |ui| {
    /// ui.column().w(240).children(|ui| {
    ///     ui.text("A long paragraph, centered line by line").text_align(Align::Center);
    /// });
    /// # });
    /// ```
    pub fn text_align(self, align: Align) -> Self {
        self.with(|t| t.spec.align = align)
    }

    /// Lets the user select and copy the text.
    ///
    /// Dragging selects, a double click selects a word and a triple click everything. A right click
    /// opens a menu with copy and select all, unless the app gives the text a
    /// [context menu](Ui::context_menu) of its own.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Order 20261118-0042").selectable();
    /// # });
    /// ```
    pub fn selectable(self) -> Self {
        self.with(|t| t.selectable = true)
    }

    /// One line, shortened with an ellipsis when it does not fit.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().w(120).children(|ui| {
    ///     ui.text("Ends with an ellipsis when it does not fit").truncate();
    /// });
    /// # });
    /// ```
    pub fn truncate(self) -> Self {
        self.with(|t| t.spec.wrap = false)
    }

    /// Wraps to at most `lines` lines, the last ending with an ellipsis when the text goes on. The
    /// text still narrows only to its longest word; for one line that may shrink to its ellipsis,
    /// use [`truncate`](Self::truncate).
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.column().w(200).children(|ui| {
    ///     let body = "The build finished in 4 minutes. Two tests were skipped, and the report \
    ///         is ready to download from the artifacts page.";
    ///     ui.text(body).line_clamp(2);
    /// });
    /// # });
    /// ```
    pub fn line_clamp(self, lines: u32) -> Self {
        self.with(|t| (t.spec.wrap, t.spec.line_clamp) = (true, Some(lines.max(1))))
    }

    /// The width; a plain length is a fixed width.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.text("Name").w(80);
    /// # });
    /// ```
    pub fn w(self, width: impl Into<Sizing>) -> Self {
        let width = width.into();
        self.with(|t| t.spec.width = width)
    }

    /// Takes the remaining width.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// ui.row().w_fill().gap(8).children(|ui| {
    ///     ui.text("/Users/me/Documents/Projects").truncate().w_fill();
    ///     ui.button("Open");
    /// });
    /// # });
    /// ```
    pub fn w_fill(self) -> Self {
        self.w(Sizing::FILL)
    }

    pub(super) fn node(self) -> u32 {
        let node = self.ui.ctx.tree.nodes.len() as u32;
        self.response();
        node
    }
}

impl Widget for Text {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let text = self.spec.text.clone();
        let response = ui.respond(self.id);
        let node = ui.text_node(self.spec);
        if self.selectable {
            let ctx = &mut *ui.ctx;
            ctx.widgets.push((self.id, node));
            ctx.selectables.push((self.id, node));
            if ctx.secondary == Some(self.id) {
                ctx.text_menu = Some(super::TextMenu::label(self.id, ctx.theme));
            }
            if ctx.hot == Some(self.id) || ctx.active == Some(self.id) {
                ctx.cursor = CursorIcon::Text;
            }
        }
        let role = if self.heading {
            Role::Heading
        } else {
            Role::Label
        };
        let access = ui.describe(self.id, node, role);
        if self.heading {
            access.label = text;
        } else {
            access.value = text;
        }
        response
    }
}
