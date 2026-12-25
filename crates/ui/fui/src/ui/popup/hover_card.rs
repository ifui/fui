//! 悬停卡片（HoverCard）的打开/关闭延时状态与构建器。

use super::*;

/// How long the pointer rests on the trigger of a hover card before the card opens: longer than
/// for a tooltip, so that passing over the trigger does not open it.
const HOVER_CARD_OPEN: Duration = Duration::from_millis(500);

/// How long a hover card stays open once the pointer has left it and its trigger, so that the
/// pointer can cross the gap between them.
const HOVER_CARD_CLOSE: Duration = Duration::from_millis(300);

impl<'a> Ui<'a> {
    /// A card below `trigger` that opens while the pointer rests on it, for rich content such
    /// as a person's details on their name or the preview of a link. [`side`](HoverCard::side)
    /// and [`align`](HoverCard::align) place it elsewhere around the trigger.
    ///
    /// It stays open while the pointer moves from the trigger into the card and rests there, and
    /// closes a moment after the pointer leaves both, or on Escape. Focusing the trigger with the
    /// keyboard opens it too. A touch screen does not hover: a tap does what the trigger does, so
    /// the card shows a preview of what is reached otherwise, not the only way to it.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let name = ui.button("@ada").link().response();
    /// ui.hover_card(&name).children(|ui| {
    ///     ui.avatar("Ada Lovelace");
    ///     ui.text("Ada Lovelace").font_bold();
    /// });
    /// # });
    /// ```
    pub fn hover_card(&mut self, trigger: &Response) -> HoverCard<'_, 'a> {
        HoverCard {
            ui: self,
            trigger: *trigger,
            side: Side::Bottom,
            align: Align::Start,
            width: None,
        }
    }
}

/// A hover card being declared, created by [`Ui::hover_card`].
///
/// # Examples
///
/// ```
/// # fui::doctest::show(move |ui| {
/// let link = ui.button("FUI").link().response();
/// ui.hover_card(&link).w(280).children(|ui| {
///     ui.text("FUI").font_bold();
///     ui.text("Native interfaces drawn on the CPU.").text_sm().muted();
/// });
/// # });
/// ```
#[must_use = "a hover card is declared by `children`"]
pub struct HoverCard<'u, 'a> {
    ui: &'u mut Ui<'a>,
    trigger: Response,
    side: Side,
    align: Align,
    width: Option<Sizing>,
}

/// What a hover card keeps between frames.
#[derive(Clone, Copy, Default)]
struct HoverCardState {
    /// When the pointer and keyboard focus left the trigger and the card, while it is open.
    left: Option<Instant>,
    /// Closed by Escape or a press outside: it opens again once the pointer and keyboard focus
    /// have left the trigger.
    dismissed: bool,
    /// Keyboard focus is in the card.
    focused: bool,
}

impl<'a> HoverCard<'_, 'a> {
    /// The side of the trigger to appear on, below it by default. Without room there, it
    /// appears on the opposite side.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Side;
    /// # fui::doctest::show(move |ui| {
    /// let name = ui.button("@ada").link().response();
    /// ui.hover_card(&name).side(Side::Top).children(|ui| {
    ///     ui.text("Shown above the name");
    /// });
    /// # });
    /// ```
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Where along that side: [`Align::Start`] lines it up with the start of the trigger, the
    /// default, [`Align::Center`] centers it on the trigger and [`Align::End`] lines up the ends.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Align;
    /// # fui::doctest::show(move |ui| {
    /// let name = ui.button("@ada").link().response();
    /// ui.hover_card(&name).align(Align::Center).children(|ui| {
    ///     ui.text("Centered under the name");
    /// });
    /// # });
    /// ```
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The width; a plain length is a fixed width. By default it is as wide as its content, so
    /// set one for text that wraps.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let name = ui.button("@ada").link().response();
    /// ui.hover_card(&name).w(280).children(|ui| {
    ///     ui.text("Wrote the first program, for a machine that was never built.");
    /// });
    /// # });
    /// ```
    pub fn w(mut self, width: impl Into<Sizing>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Declares the content with `f` and passes it the clipped scroll viewport.
    ///
    /// Uses the same window coordinates and layout timing as [`Dialog::children_with_viewport`].
    /// The viewport is `None` before it is measured and during fade-out.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let trigger = ui.button("Details").response();
    /// ui.hover_card(&trigger).children_with_viewport(|ui, viewport| {
    ///     ui.text("More information");
    ///     let _height = viewport.map(|view| view.h);
    /// });
    /// # });
    /// ```
    pub fn children_with_viewport<R>(
        self,
        f: impl FnOnce(&mut Ui<'a>, Option<Rect>) -> R,
    ) -> Option<R> {
        let owner = self.trigger.id.with("hover card");
        self.children(with_body_viewport(owner, f))
    }

    /// Declares the content with `f` while open.
    ///
    /// Returns the result of `f`, or `None` when closed. Once closed, it fades out: `f` still
    /// runs for those frames to draw it, but nothing in it takes input.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// let name = ui.button("@ada").link().response();
    /// ui.hover_card(&name).children(|ui| {
    ///     ui.text("Ada Lovelace").font_bold();
    ///     ui.text("Joined December 1842").text_sm().muted();
    /// });
    /// # });
    /// ```
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
        let ui = self.ui;
        let trigger = self.trigger;
        let id = trigger.id.with("hover card");
        let panel = ui.peek_id(Kind::Overlay);
        let mut state = ui.local(id, HoverCardState::default);
        let mut open = ui.ctx.popups.contains_key(&id);
        if open && ui.dismissed(panel, trigger.last_rect) {
            (open, state.dismissed) = (false, true);
            // Escape from the card returns focus to the trigger.
            if state.focused {
                ui.ctx.focus = Some(trigger.id);
            }
        }
        let ctx = &mut *ui.ctx;
        let now = ctx.now();
        let on_trigger = trigger.hovered;
        let on_card = open && !ctx.input.touch && ctx.pointer_inside(panel);
        let keyboard = ctx.has_focus(trigger.id) && ctx.focus_visible;
        if !on_trigger && !on_card && !keyboard {
            state.dismissed = false;
        }
        open = if open {
            if on_trigger || on_card || keyboard || state.focused {
                state.left = None;
                true
            } else {
                let at = *state.left.get_or_insert(now) + HOVER_CARD_CLOSE;
                if now < at {
                    ctx.wake_at(at);
                }
                now < at
            }
        } else if state.dismissed {
            false
        } else if keyboard {
            true
        } else if on_trigger
            && !ctx.input.down
            && let Some(since) = ctx.hot_since
        {
            let at = since + HOVER_CARD_OPEN;
            if now < at {
                ctx.wake_at(at);
            }
            now >= at
        } else {
            false
        };
        if open {
            ctx.popups.insert(id, ctx.frames);
        } else {
            ctx.popups.remove(&id);
            state = HoverCardState {
                dismissed: state.dismissed,
                ..Default::default()
            };
        }
        let shown = ui.float_shown(id, open);
        if shown <= 0.0 {
            ui.local_mut(id, HoverCardState::default, |kept| *kept = state);
            return None;
        }
        let spacing = ui.ctx.theme.spacing;
        let mut style = ui.panel_style(spacing * 2.0).gap(spacing).opacity(shown);
        if let Some(width) = self.width {
            style = style.w(width);
        }
        let place = Place::Anchored {
            anchor: trigger.last_rect,
            side: self.side,
            align: self.align,
        }
        .following(trigger.id);
        let widgets = ui.ctx.widgets.len();
        let (result, panel, node) =
            ui.inert_unless(open, |ui| ui.panel_layer(place, style, FLOAT_GAP, f));
        if open {
            state.focused = ui.within(panel, widgets, ui.ctx.focus) && ui.ctx.focus_visible;
        }
        ui.local_mut(id, HoverCardState::default, |kept| *kept = state);
        if !open {
            return None;
        }
        ui.describe(panel, node, accesskit::Role::Group);
        Some(result)
    }
}
