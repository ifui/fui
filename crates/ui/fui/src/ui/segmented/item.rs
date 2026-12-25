//! 分段项的构建器与绘制交互：图标、徽标、隐藏及选中态。

use super::*;

impl<V: PartialEq> Element<'_, '_, SegmentedItem<'_, '_, V>> {
    /// The icon before the text.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # let mut theme = 0;
    /// # fui::doctest::show(move |ui| {
    /// ui.segmented(&mut theme).children(|group| {
    ///     group.item(0, "Light").icon(IconName::Sun);
    ///     group.item(1, "Dark").icon(IconName::Moon);
    /// });
    /// # });
    /// ```
    pub fn icon(self, icon: impl Into<IconSource>) -> Self {
        self.with(|segment| segment.icon = Some(icon.into()))
    }

    /// Shows only the icon, in a square. The text still names the segment to screen readers; add
    /// a [tooltip](Element::tooltip) for everyone else.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # let mut align = 0;
    /// # fui::doctest::show(move |ui| {
    /// ui.segmented(&mut align).children(|group| {
    ///     group.item(0, "Left").icon(IconName::AlignLeft).icon_only().tooltip("Left");
    ///     group.item(1, "Right").icon(IconName::AlignRight).icon_only().tooltip("Right");
    /// });
    /// # });
    /// ```
    pub fn icon_only(self) -> Self {
        self.with(|segment| segment.icon_only = true)
    }

    /// Text after the segment's own, such as a count of changes.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # let (mut view, changes) = (0, 3);
    /// # fui::doctest::show(move |ui| {
    /// ui.segmented(&mut view).children(|group| {
    ///     group.item(0, "Files").icon(IconName::File).icon_only().tooltip("Files");
    ///     group.item(1, "Changes").icon(IconName::GitBranch).icon_only().tooltip("Changes").badge(changes);
    /// });
    /// # });
    /// ```
    pub fn badge(self, text: impl Display) -> Self {
        let text = self.ui.push_text(text);
        self.with(|segment| segment.badge = text)
    }

    /// Hides the segment, which narrows away as its content fades, and widens back when shown
    /// again. Keep declaring it, so that it can. Hidden, it cannot be chosen or take focus, and
    /// screen readers skip it; choose another value when hiding the chosen one.
    ///
    /// # Examples
    ///
    /// ```
    /// # let (mut view, in_repository) = (0, false);
    /// # fui::doctest::show(move |ui| {
    /// ui.segmented(&mut view).children(|group| {
    ///     group.item(0, "Files");
    ///     group.item(1, "Search");
    ///     group.item(2, "Commit").hidden(!in_repository);
    /// });
    /// # });
    /// ```
    pub fn hidden(self, hidden: bool) -> Self {
        self.with(|segment| segment.hidden = hidden)
    }
}

impl<V: PartialEq> Widget for SegmentedItem<'_, '_, V> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let SegmentedItem {
            value,
            changed,
            before,
            segments,
            choice,
            text,
            icon,
            icon_only,
            badge,
            hidden,
            size,
            fill,
            slides,
            dimmed,
        } = self;
        let id = ui.next_id(Kind::Button);
        let mut response = ui.respond(id);
        // How much of the segment shows, as it hides or shows again.
        let shown = ui.ctx.animate_slower(id, 2, f32::from(!hidden), REVEAL);
        if shown <= 0.0 {
            return response;
        }
        let disabled = ui.disabled || hidden;
        let (focused, ring) = match hidden {
            true => (false, 0.0),
            false => ui.take_focus(id, KeySet::ACTIVATE),
        };
        let mut selected = **value == choice;
        let chosen = response.clicked || ui.activated(focused) || segments.target == Some(id);
        if chosen && !selected && !disabled {
            **value = choice;
            (selected, response.changed) = (true, true);
            *changed = true;
        }
        let t = ui.ctx.theme;
        let on = ui.ctx.animate(id, 0, f32::from(selected));
        let hover = ui.ctx.animate(id, 1, f32::from(response.hovered));
        let (height, font) = (size.height(&t), size.font(&t));
        let icon_only = icon_only && icon.is_some();
        debug_assert!(
            !icon_only || ui.tooltip_pending,
            "an icon-only segment needs a tooltip"
        );
        let (px, gap) = (size.padding(&t) * 10.0 / 14.0, t.spacing * 0.75);
        let faded = if ui.disabled && !dimmed {
            t.disabled_opacity
        } else {
            1.0
        };
        let mut style = Style::row()
            .px(px)
            .gap(gap)
            .center()
            .rounded(t.radius_sm)
            .focus_ring(&t, ring)
            .opacity(faded * shown);
        let space = INSET * shown.min(*before);
        if space > 0.0 {
            ui.leaf(Style::default().w(space), (0.0, 0.0), Content::Box);
        }
        *before = before.max(shown);
        // A square, unless a badge follows the icon.
        let (square, side) = (icon_only && badge.is_empty(), height - 2.0 * INSET);
        if square {
            style = style.w(side).p(0);
        }
        if fill {
            style = style.w(crate::style::Sizing::Grow(shown));
        }
        if shown < 1.0 {
            // Narrowed from its full width, which its content gives.
            if !fill {
                let full = if square {
                    side
                } else {
                    let icon = icon.as_ref().map_or(0.0, |_| font + 2.0);
                    let label = if icon_only {
                        0.0
                    } else {
                        ui.measure(text.clone(), font)
                    };
                    let mark = if badge.is_empty() {
                        0.0
                    } else {
                        ui.measure(badge.clone(), t.font_size_sm)
                    };
                    let parts = [icon, label, mark].iter().filter(|&&w| w > 0.0).count();
                    2.0 * px + icon + label + mark + gap * parts.saturating_sub(1) as f32
                };
                style = style.w(full * shown);
            }
            style = style.overflow_hidden();
        }
        // Until the card slides, before the first layout, the chosen segment draws it itself.
        if !slides && on > 0.0 {
            style = style.bg(t.surface.alpha(on)).shadow(4, 1, t.shadow.alpha(t.shadow.a * on));
        }
        let node = ui.open(style, Content::Box);
        if selected {
            segments.selected = Some(id);
        }
        if !disabled {
            ui.ctx.widgets.push((id, node));
            // One Tab stop: the chosen segment, else the first, of those that can take focus.
            let kept = segments.was_selected.filter(|id| segments.last.contains(id));
            let stop = kept.or(segments.last.first().copied());
            let first = stop.is_none() && segments.items.is_empty();
            ui.focus_item(id, node, focused || stop == Some(id) || first);
            segments.items.push(id);
        } else if !hidden {
            ui.focus_order(id, node);
        }
        let color = t.muted_foreground.mix(t.foreground, hover.max(on));
        if let Some(icon) = icon {
            ui.icon_slot(&icon, font + 2.0, color);
        }
        if !icon_only {
            ui.text_leaf_range(text.clone(), font, color, false);
        }
        if !badge.is_empty() {
            ui.text_leaf_range(badge.clone(), t.font_size_sm, t.muted_foreground, false);
        }
        ui.ctx.tree.close();
        if hidden {
            return response;
        }
        let access = ui.describe(id, node, accesskit::Role::RadioButton);
        (access.label, access.toggled) = (text, Some(selected));
        access.description = badge;
        access.disabled = disabled;
        response
    }
}
