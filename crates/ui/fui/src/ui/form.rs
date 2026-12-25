//! Forms and fields.

mod field;

use std::fmt::Display;
use std::ops::Range;

use fui_render::{Color, Font, FontWeight};

use super::{Kind, TextSpec, Ui};
use crate::access::Access;
use crate::element::Content;
use crate::id::Id;
use crate::style::{Align, Sizing, Style};

/// Gap between a label and the required asterisk, in logical pixels.
const STAR_GAP: f32 = 2.0;

/// A form field made by [`Ui::field`].
///
/// # Examples
///
/// ```
/// # let mut email = String::new();
/// # fui::doctest::show(move |ui| {
/// ui.field("Email").description("For receipts.").children(|ui| {
///     ui.text_input(&mut email);
/// });
/// # });
/// ```
#[must_use = "a field is placed by `children`"]
pub struct Field<'u, 'a> {
    ui: &'u mut Ui<'a>,
    label: Range<u32>,
    description: Option<Range<u32>>,
    error: Option<Range<u32>>,
    /// An error also frames the control in the danger color.
    error_frame: bool,
    required: bool,
}

/// Whether two controls are choices of one set.
fn alike(a: &Access, b: &Access) -> bool {
    match a.owner {
        Some(owner) => b.owner == Some(owner),
        None => a.role == accesskit::Role::RadioButton && b.role == a.role,
    }
}

impl<'a> Ui<'a> {
    /// A labelled field for the control declared by its `children`. The label names the control
    /// for assistive technology and focuses it on click. It sits above the control, or beside it
    /// in a [`form`](Ui::form).
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut name = String::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.field("Name").children(|ui| {
    ///     ui.text_input(&mut name).placeholder("Ada Lovelace");
    /// });
    /// # });
    /// ```
    pub fn field(&mut self, label: impl Display) -> Field<'_, 'a> {
        let label = self.push_text(label);
        Field {
            ui: self,
            label,
            description: None,
            error: None,
            error_frame: true,
            required: false,
        }
    }

    /// A form whose [`field`](Ui::field) labels form a right-aligned column, as wide as the
    /// widest, beside the controls.
    ///
    /// # Examples
    ///
    /// ```
    /// # let (mut name, mut sound) = (String::new(), true);
    /// # fui::doctest::show(move |ui| {
    /// ui.form().children(|ui| {
    ///     ui.field("Name").children(|ui| {
    ///         ui.text_input(&mut name);
    ///     });
    ///     ui.field("Sound").children(|ui| {
    ///         ui.switch(&mut sound, "Play sounds");
    ///     });
    /// });
    /// # });
    /// ```
    pub fn form(&mut self) -> Form<'_, 'a> {
        Form { ui: self }
    }
}

impl Ui<'_> {
    fn label_width(&self, text: &str, size: f32) -> f32 {
        self.renderer.font_system().measure(label_font(size), text).ceil()
    }

    /// A required label gets a danger-colored asterisk. Returns the text node.
    fn field_label(&mut self, text: Range<u32>, size: f32, required: bool) -> u32 {
        if !required {
            return self.label_leaf(text, size);
        }
        let danger = self.ctx.theme.danger;
        self.open(Style::row().gap(STAR_GAP), Content::Box);
        let node = self.label_leaf(text, size);
        let star = self.push_text("*");
        self.label_text(star, size, danger, false);
        self.ctx.tree.close();
        node
    }

    fn label_leaf(&mut self, text: Range<u32>, size: f32) -> u32 {
        let color = self.text_color.unwrap_or(self.ctx.theme.foreground);
        self.label_text(text, size, color, false)
    }

    pub(super) fn label_text(
        &mut self,
        text: Range<u32>,
        size: f32,
        color: Color,
        wrap: bool,
    ) -> u32 {
        self.text_node(TextSpec {
            text,
            font: label_font(size),
            color,
            wrap,
            line_clamp: None,
            shrink: false,
            line_height: None,
            align: Align::Start,
            width: Sizing::Fit,
        })
    }
}

/// A label is a little heavier than the text around it, not bold.
fn label_font(size: f32) -> Font {
    Font::ui(size).weight(FontWeight::MEDIUM)
}

/// A form made by [`Ui::form`].
///
/// # Examples
///
/// ```
/// # let mut city = String::new();
/// # fui::doctest::show(move |ui| {
/// ui.form().children(|ui| {
///     ui.field("City").children(|ui| {
///         ui.text_input(&mut city);
///     });
/// });
/// # });
/// ```
#[must_use = "a form is placed by `children`"]
pub struct Form<'u, 'a> {
    ui: &'u mut Ui<'a>,
}

impl<'a> Form<'_, 'a> {
    /// Places the form with the fields declared by `f`, and returns the result of `f`.
    ///
    /// # Examples
    ///
    /// ```
    /// # let (mut user, mut password) = (String::new(), String::new());
    /// # fui::doctest::show(move |ui| {
    /// ui.form().children(|ui| {
    ///     ui.field("User").children(|ui| {
    ///         ui.text_input(&mut user);
    ///     });
    ///     ui.field("Password").children(|ui| {
    ///         ui.text_input(&mut password);
    ///     });
    /// });
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let ui = self.ui;
        let gap = ui.ctx.theme.spacing * 1.5;
        let id = ui.next_id(Kind::Container);
        let frame = ui.ctx.frames;
        let width = ui.ctx.forms.get(&id).map_or(0.0, |&(w, _)| w);
        ui.open(Style::column().w_fill().gap(gap), Content::Box);
        let outer = ui.form.replace((width, 0.0));
        let result = ui.nested(id, f);
        // Build again if the label column width changed.
        let widest = ui.form.map_or(0.0, |(_, widest)| widest);
        ui.form = outer;
        if widest != width {
            ui.ctx.relayout = true;
        }
        ui.ctx.forms.insert(id, (widest, frame));
        ui.ctx.tree.close();
        result
    }
}
