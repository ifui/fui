//! 标签栏：标签布局、溢出滚动、选中与切换交互。

mod render;

use render::tab;

use std::fmt::Display;
use std::ops::Range;

use super::collapsible::REVEAL;
use super::{Element, IconName, Kind, Response, Ui, Widget};
use crate::context::scroll_px;
use crate::element::Content;
use crate::id::Id;
use crate::input::{Key, KeySet, Shortcut};
use crate::style::Style;
use crate::theme::Theme;

/// A tab bar, declared with [`Ui::tabs`].
///
/// # Examples
///
/// ```
/// # let mut page = 0;
/// # fui::doctest::show(move |ui| {
/// ui.tabs(&mut page, &[(0, "General"), (1, "Advanced")]).disabled(true);
/// # });
/// ```
#[derive(Debug)]
pub struct Tabs<'v, V, T> {
    value: &'v mut V,
    tabs: &'v [(V, T)],
    line: bool,
    off: (u32, u32),
    closed: Option<&'v mut Option<V>>,
}

impl<'a> Ui<'a> {
    /// A tab bar choosing one of `tabs`.
    ///
    /// The tab matching `value` is selected; clicking another sets `value`. While focused, Left and
    /// Right switch tabs, and Home and End go to the first and the last. Declare the page content
    /// after it.
    ///
    /// # Examples
    ///
    /// ```
    /// #[derive(PartialEq, Clone, Copy)]
    /// enum Page {
    ///     General,
    ///     Privacy,
    /// }
    /// # let mut page = Page::General;
    /// # fui::doctest::show(move |ui| {
    /// ui.tabs(&mut page, &[(Page::General, "General"), (Page::Privacy, "Privacy")]);
    /// match page {
    ///     Page::General => ui.text("General settings"),
    ///     Page::Privacy => ui.text("Privacy settings"),
    /// };
    /// # });
    /// ```
    pub fn tabs<'u, V: PartialEq + Clone, T: Display>(
        &'u mut self,
        value: &'u mut V,
        tabs: &'u [(V, T)],
    ) -> Element<'u, 'a, Tabs<'u, V, T>> {
        let tabs = Tabs {
            value,
            tabs,
            line: false,
            off: (0, 0),
            closed: None,
        };
        Element::new(self, tabs)
    }
}

impl<'v, V: PartialEq + Clone, T: Display> Element<'_, '_, Tabs<'v, V, T>> {
    /// Gives each tab a button that closes it, as the tabs of open files have. A click there, a
    /// middle click on the tab, or Delete while the tab bar has the keyboard (Backspace too on
    /// Apple platforms) writes the tab's value to `closed`. It stays until the app removes it,
    /// which it may do later, as after asking to save. Once the selected tab is gone, the one
    /// in its place is selected, in the next pass: look the value up without assuming it is
    /// there. A [disabled](Self::disabled_tabs) tab has no button.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut file = 1;
    /// # fui::doctest::show(move |ui| {
    /// let mut open = vec![(1, "notes.txt"), (2, "todo.txt")];
    /// let mut closed = None;
    /// ui.tabs(&mut file, &open).closable(&mut closed);
    /// if let Some(closed) = closed {
    ///     open.retain(|&(id, _)| id != closed);
    /// }
    /// # });
    /// ```
    pub fn closable(self, closed: &'v mut Option<V>) -> Self {
        self.with(|t| t.closed = Some(closed))
    }

    /// Disables the tabs of these values: they are dimmed, cannot be pressed, and the arrow
    /// keys pass over them. The app may still show one of them.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut page = 0;
    /// # let signed_out = true;
    /// # fui::doctest::show(move |ui| {
    /// let tabs = [(0, "General"), (1, "Sync")];
    /// let locked: &[i32] = if signed_out { &[1] } else { &[] };
    /// ui.tabs(&mut page, &tabs).disabled_tabs(locked);
    /// # });
    /// ```
    pub fn disabled_tabs(mut self, values: &[V]) -> Self {
        let mut tabs: &[(V, T)] = &[];
        self = self.with(|t| tabs = t.tabs);
        let off = self.ui.note_off(tabs, values);
        self.with(|t| t.off = off)
    }

    /// The line variant, suited to page headers: no background, a line under the selected tab.
    ///
    /// The default is a raised card.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut page = 0;
    /// # fui::doctest::show(move |ui| {
    /// ui.tabs(&mut page, &[(0, "Overview"), (1, "Activity"), (2, "Settings")]).line();
    /// # });
    /// ```
    pub fn line(self) -> Self {
        self.with(|t| t.line = true)
    }
}

impl<V: PartialEq + Clone, T: Display> Widget for Tabs<'_, V, T> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        let Tabs {
            value,
            tabs,
            line,
            off,
            closed,
        } = self;
        let id = ui.next_id(Kind::Tabs);
        let disabled = ui.disabled;
        let mut response = ui.respond(id);
        let mut keys = KeySet::of(&[Key::Left, Key::Right, Key::Home, Key::End]);
        let closes = closed.is_some();
        if closes {
            keys = keys.union(KeySet::of(CLOSE_KEYS));
        }
        let (focused, ring) = ui.take_focus(id, keys);
        let t = ui.ctx.theme;
        let mut current = tabs.iter().position(|(v, _)| v == value);
        // The selected tab of a closable bar is gone: the one in its place takes over.
        if closes
            && current.is_none()
            && let Some(at) = ui.local((id, "at"), || None::<usize>)
        {
            let on = |&n: &usize| !ui.is_off(off, n);
            let at = at.min(tabs.len());
            current = (at..tabs.len()).find(on).or_else(|| (0..at).rfind(on));
            response.changed |= current.is_some();
        }
        if focused && !tabs.is_empty() {
            let changed;
            let ends = Some((Key::Home, Key::End));
            let keys = (Key::Left, Key::Right);
            (current, changed) = ui.arrow_choice(keys, ends, current, tabs.len(), off);
            response.changed |= changed;
        }
        let mut closing = None;
        if focused && closes && ui.ctx.input.widget_keys().iter().any(|k| CLOSE_KEYS.contains(k)) {
            closing = current;
        }
        // The tabs lie over one mark, which slides to the selected tab.
        let pad = if line { 0.0 } else { 3.0 };
        let style = Style::stack().h(t.control_height);
        let style = if line {
            style.rounded(t.radius_sm)
        } else {
            style.bg(t.muted).rounded(t.radius)
        };
        let style = style.focus_ring(&t, ring).dimmed(&t, disabled);
        let strip = id.with("strip");
        let selected =
            current.map(|i| ui.nested(id.with(("key", i)), |ui| ui.peek_id(Kind::Button)));
        ui.show_tab(strip, id, selected, pad);
        let state = ui.scroll_state(strip, false);
        let node = ui.open(style, Content::Box);
        ui.interactive(id, node);
        // The tabs scroll across inside the bar where they do not fit, and are clipped only
        // then, so that the selected one's shadow is otherwise whole. A column, so that clipping
        // it does not keep the tabs from sizing it.
        let view = Style::column().w_fill().h_fill().p(pad).items_start();
        let view = Style {
            clip: state.overflows(),
            ..view.rounded(if line { t.radius_sm } else { t.radius })
        };
        let view = ui.open(view, Content::Box);
        let scale = ui.effective_scale();
        ui.ctx.tree.nodes[view as usize].scroll = (scroll_px(state.offset, scale), 0);
        ui.ctx.scrollers.push((strip, view, true));
        ui.pan(view);
        let mut chosen = None;
        ui.nested(id, |ui| {
            let inset = if line { t.spacing * 1.5 } else { 0.0 };
            // The mark and the tabs, which scroll together.
            let row = ui.open(Style::stack().h_fill(), Content::Box);
            ui.widget(strip, row, true);
            // A disabled tab draws its own mark, dimmed with it.
            let on = !disabled && current.is_some_and(|i| !ui.is_off(off, i));
            let at = (selected.filter(|_| on)).and_then(|item| slide(ui, strip, item, 0.0, inset));
            let slides = at.is_some();
            if let Some((x, w, h)) = at {
                let mark = Style::default().w(w);
                let mark = if line {
                    let mark = mark.h(LINE).offset(x, h - LINE);
                    mark.bg(t.foreground).rounded(LINE / 2.0)
                } else {
                    card(&t).w(w).h(h).offset(x, 0)
                };
                let element = if line { Content::Rule } else { Content::Box };
                ui.leaf(mark, (0.0, 0.0), element);
            }
            ui.open(Style::row().h_fill().gap(4).items_stretch(), Content::Box);
            for (i, (_, label)) in tabs.iter().enumerate() {
                let text = ui.push_text(label);
                let look = (Some(i) == current, line, slides);
                let (outer, locked) = (ui.disabled, ui.is_off(off, i));
                ui.disabled |= locked;
                // Dimmed on its own only where the whole list is not.
                let closable = closes && !locked;
                let (tab, close) =
                    ui.key(i, |ui| tab(ui, text, look, (locked && !outer, closable)));
                if tab.clicked {
                    chosen = Some(i);
                }
                if closable && (close || tab.middle_clicked) {
                    closing = Some(i);
                }
                ui.disabled = outer;
            }
            ui.ctx.tree.close();
            ui.ctx.tree.close();
        });
        ui.ctx.tree.close();
        ui.ctx.tree.close();
        if let Some(i) = chosen {
            response.changed |= Some(i) != current;
            current = Some(i);
        }
        if let (Some(i), Some(closed)) = (closing.filter(|&i| !ui.is_off(off, i)), closed) {
            *closed = Some(tabs[i].0.clone());
            // The tabs may be declared again without it.
            ui.ctx.relayout = true;
        }
        if closes && current.is_some() {
            ui.local_mut((id, "at"), || None, |at| *at = current);
        }
        if response.changed
            && let Some(i) = current
        {
            *value = tabs[i].0.clone();
        }
        ui.describe(id, node, accesskit::Role::TabList);
        response
    }
}

const LINE: f32 = 2.0;
/// The button closing a tab, and the space between the tab's name and it.
const CLOSE: f32 = 18.0;
const CLOSE_GAP: f32 = 3.0;
/// The keys closing the selected tab: the key that deletes is Backspace on Apple keyboards.
const CLOSE_KEYS: &[Key] = if cfg!(any(target_os = "macos", target_os = "ios")) {
    &[Key::Delete, Key::Backspace]
} else {
    &[Key::Delete]
};

/// Where the mark under `item`, the selected item of `list`, goes: its offset from the inside of
/// the list's `pad`, narrowed by `inset` on each side, its width and its height, as laid out last
/// pass, sliding there. `None` before both were laid out.
pub(super) fn slide(
    ui: &mut Ui<'_>,
    list: Id,
    item: Id,
    pad: f32,
    inset: f32,
) -> Option<(f32, f32, f32)> {
    let (outer, rect) = (ui.ctx.local_rect_of(list)?, ui.ctx.local_rect_of(item)?);
    if rect.w <= 0.0 {
        return None;
    }
    let x = ui.ctx.animate_length(list, 2, rect.x - outer.x - pad + inset, REVEAL);
    let w = ui.ctx.animate_length(list, 3, rect.w - 2.0 * inset, REVEAL);
    Some((x, w, rect.h))
}

/// The raised card that marks the selected item on a muted track.
pub(super) fn card(t: &Theme) -> Style {
    Style::default().bg(t.surface).rounded(t.radius_sm).shadow(4, 1, t.shadow)
}
