//! Buttons.

mod builder;

use std::fmt::Display;
use std::ops::Range;

use super::{Element, IconSource, Kind, Response, Size, Ui, Widget};
use crate::action::{Action, ActionKey};
use crate::element::Content;
use crate::input::{KeySet, Shortcut};
use crate::style::{Sizing, Style};

/// The look of a button.
///
/// # Examples
///
/// ```
/// # use fui::ButtonVariant;
/// # let destructive = true;
/// # fui::doctest::show(move |ui| {
/// let variant = if destructive {
///     ButtonVariant::Danger
/// } else {
///     ButtonVariant::Primary
/// };
/// ui.button("Apply").variant(variant);
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    /// The main action: accent background.
    Primary,
    /// An ordinary action: [`Theme::secondary`](crate::Theme::secondary) background.
    #[default]
    Secondary,
    /// A transparent button with a border.
    Outline,
    /// No background until hovered.
    Ghost,
    /// A destructive action: red background.
    Danger,
    /// Accent text without a background.
    Link,
}

/// A button made by [`Ui::button`], set up through [`Element`].
///
/// # Examples
///
/// ```
/// # use fui::IconName;
/// # fui::doctest::show(move |ui| {
/// ui.button("Save").primary().w_fill();
/// ui.button("Cancel").outline().small();
/// ui.button("Delete").icon(IconName::Trash).danger().disabled(true);
/// # });
/// ```
#[derive(Debug, Clone)]
pub struct Button {
    text: Range<u32>,
    width: Sizing,
    variant: ButtonVariant,
    size: Size,
    icon: Option<IconSource>,
    icon_end: Option<IconSource>,
    icon_only: bool,
    loading: bool,
    focusable_when_disabled: bool,
    /// The action triggered on click and its first key.
    action: Option<(ActionKey, Option<Shortcut>)>,
}

impl<'a> Ui<'a> {
    /// A button showing `text`. It is neutral unless a variant such as
    /// [`primary`](Element::primary) is set.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut count = 0;
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Add one").clicked() {
    ///     count += 1;
    /// }
    /// ui.text(format_args!("Clicked {count} times"));
    /// # });
    /// ```
    pub fn button(&mut self, text: impl Display) -> Element<'_, 'a, Button> {
        let text = self.push_text(text);
        self.button_from(text)
    }

    pub(crate) fn button_from(&mut self, text: Range<u32>) -> Element<'_, 'a, Button> {
        let button = Button {
            text,
            width: Sizing::Fit,
            variant: ButtonVariant::default(),
            size: Size::Medium,
            icon: None,
            icon_end: None,
            icon_only: false,
            loading: false,
            focusable_when_disabled: false,
            action: None,
        };
        Element::new(self, button)
    }
}

impl Widget for Button {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.next_id(Kind::Button);
        let disabled = ui.disabled;
        let focus_only = disabled && !ui.disabled_by_parent && self.focusable_when_disabled;
        let mut response = ui.respond_with_focus(id, !disabled || focus_only);
        let (focused, ring) = if focus_only {
            ui.focus_state(id, KeySet::ACTIVATE)
        } else {
            ui.take_focus(id, KeySet::ACTIVATE)
        };
        if !disabled && ui.activated(focused) {
            response.activate();
        }
        if response.clicked
            && let Some((action, _)) = self.action
        {
            ui.ctx.trigger(action);
        }
        let t = ui.ctx.theme;
        let hover = ui.ctx.animate(id, 0, if response.hovered { 1.0 } else { 0.0 });
        let clear = t.muted.alpha(0.0);
        // (background, hover, pressed, text, border).
        let (bg, over, down, text, border) = match self.variant {
            ButtonVariant::Primary => (
                t.accent,
                t.accent_hover,
                t.accent_active,
                t.accent_foreground,
                None,
            ),
            ButtonVariant::Danger => (
                t.danger,
                t.danger_hover,
                t.danger_active,
                t.danger_foreground,
                None,
            ),
            ButtonVariant::Secondary => (
                t.secondary,
                t.secondary.mix(t.secondary_foreground, 0.05),
                t.secondary.mix(t.secondary_foreground, 0.1),
                t.secondary_foreground,
                None,
            ),
            ButtonVariant::Outline => (
                t.surface,
                t.muted,
                t.muted.mix(t.foreground, 0.06),
                t.foreground,
                Some(t.border_strong),
            ),
            ButtonVariant::Ghost => (
                clear,
                t.muted,
                t.muted.mix(t.foreground, 0.06),
                t.foreground,
                None,
            ),
            ButtonVariant::Link => (
                clear,
                clear,
                clear,
                t.accent.mix(t.accent_hover, hover),
                None,
            ),
        };
        let background = if response.pressed {
            down
        } else {
            bg.mix(over, hover)
        };
        let (height, px, size) = (
            self.size.height(&t),
            self.size.padding(&t),
            self.size.font(&t),
        );
        let px = if self.variant == ButtonVariant::Link {
            2.0
        } else {
            px
        };
        let mut style = Style::row()
            .w(self.width)
            .h(height)
            .px(px)
            .rounded(t.radius_sm)
            .bg(background)
            .center();
        if let Some(border) = border {
            style = style.border(1, border);
        }
        style = style.dimmed(&t, disabled && !self.loading);
        style = style.focus_ring(&t, ring);
        let icon_size = size + 2.0;
        let icon = if self.loading { None } else { self.icon };
        let has_icon = self.loading || icon.is_some();
        let icon_only = self.icon_only && has_icon;
        debug_assert!(
            !icon_only || ui.tooltip_pending,
            "an icon-only button needs a tooltip"
        );
        if icon_only {
            style = style.w(height).p(0);
        } else if has_icon || self.icon_end.is_some() {
            style = style.gap(t.spacing * 0.75);
        }
        let node = ui.open(style, Content::Box);
        ui.interactive(id, node);
        if focus_only {
            ui.widget(id, node, true);
            ui.ctx.focusables.push((id, node));
        }
        if self.loading {
            ui.spinner_leaf(icon_size, text);
        } else if let Some(icon) = icon {
            ui.icon_slot(&icon, icon_size, text);
        }
        if !icon_only {
            ui.text_leaf_range(self.text.clone(), size, text, false);
            if let Some(icon) = self.icon_end {
                ui.icon_slot(&icon, icon_size, text);
            }
        }
        ui.ctx.tree.close();
        let access = ui.describe(id, node, accesskit::Role::Button);
        (access.label, access.disabled) = (self.text, disabled);
        access.focus_only = focus_only;
        access.shortcut = self.action.and_then(|(_, key)| key);
        response
    }
}
