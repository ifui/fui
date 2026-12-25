//! `Ui` 上的动作与键位接口：报告与触发动作、启停动作、查询按键，以及获取或替换键位映射。

use super::*;
use crate::input::Shortcut;
use crate::ui::Ui;

impl Ui<'_> {
    /// Returns whether `action` was triggered by a key, bound widget or [`Ui::trigger`].
    ///
    /// A trigger is reported once, even if the button is declared later. Disabled actions are never
    /// reported. Keys are ignored while a focused widget handles them, and while a modal dialog is
    /// open unless this call is inside it.
    ///
    /// # Examples
    ///
    /// ```
    /// fui::actions! {
    ///     enum Command {
    ///         Save = "save",
    ///     }
    /// }
    ///
    /// # let mut saved = 0;
    /// # fui::doctest::show(move |ui| {
    /// if ui.action(Command::Save) {
    ///     saved += 1;
    /// }
    /// ui.button("Save").action(Command::Save);
    /// # });
    /// ```
    pub fn action<A: Action>(&self, action: A) -> bool {
        let action = ActionKey::of(action);
        let ctx = &*self.ctx;
        if !ctx.action_enabled(action) {
            return false;
        }
        if ctx.triggered.contains(&action) {
            return true;
        }
        self.keyboard_in_scope()
            && ctx.input.shortcuts.iter().any(|&shortcut| {
                shortcut.available()
                    && ctx.keymap().action(shortcut) == Some(action)
                    && !ctx.shortcut_claimed(shortcut)
            })
    }

    /// Triggers `action`. [`Ui::action`] reports it in the next build pass, within the same frame.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Action;
    ///
    /// fui::actions! {
    ///     enum Command {
    ///         Save = "save",
    ///         Find = "find",
    ///     }
    /// }
    ///
    /// # fui::doctest::show(move |ui| {
    /// for &command in Command::all() {
    ///     if ui.menu_item(command.name()).clicked() {
    ///         ui.trigger(command);
    ///     }
    /// }
    /// # });
    /// ```
    pub fn trigger<A: Action>(&mut self, action: A) {
        self.ctx.trigger(ActionKey::of(action));
    }

    /// Enables or disables `action`, including its keys and bound widgets.
    ///
    /// Declare it every frame before those widgets; earlier ones use the previous frame's state.
    ///
    /// # Examples
    ///
    /// ```
    /// fui::actions! {
    ///     enum Command {
    ///         Rescan = "rescan",
    ///     }
    /// }
    ///
    /// # let scanning = true;
    /// # fui::doctest::show(move |ui| {
    /// ui.set_action_enabled(Command::Rescan, !scanning);
    /// ui.button("Rescan").action(Command::Rescan);
    /// # });
    /// ```
    pub fn set_action_enabled<A: Action>(&mut self, action: A, enabled: bool) {
        let action = ActionKey::of(action);
        let set = &mut self.ctx.actions_set;
        match set.iter_mut().find(|(a, _)| *a == action) {
            Some(entry) => entry.1 = enabled,
            None => set.push((action, enabled)),
        }
    }

    /// Returns the first key of `action` on this platform.
    ///
    /// # Examples
    ///
    /// ```
    /// fui::actions! {
    ///     enum Command {
    ///         Find = "find",
    ///     }
    /// }
    ///
    /// # fui::doctest::show(move |ui| {
    /// if let Some(key) = ui.key_for(Command::Find) {
    ///     ui.row().gap(6).children(|ui| {
    ///         ui.text("Search");
    ///         ui.kbd(key);
    ///     });
    /// }
    /// # });
    /// ```
    pub fn key_for<A: Action>(&self, action: A) -> Option<Shortcut> {
        self.ctx.keymap().first_key(ActionKey::of(action))
    }

    /// Returns the keymap.
    ///
    /// # Examples
    ///
    /// ```
    /// fui::actions! {
    ///     enum Command {
    ///         Save = "save",
    ///     }
    /// }
    ///
    /// # fui::doctest::show(move |ui| {
    /// let text = ui.keymap().to_text::<Command>();
    /// ui.text(text);
    /// # });
    /// ```
    pub fn keymap(&self) -> &Keymap {
        self.ctx.keymap()
    }

    /// Replaces the keymap in every window from the next frame.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Keymap;
    ///
    /// fui::actions! {
    ///     enum Command {
    ///         Find = "find",
    ///     }
    /// }
    ///
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Use Ctrl+K for search").clicked() {
    ///     ui.set_keymap(Keymap::new().bind("ctrl-k", Command::Find));
    /// }
    /// # });
    /// ```
    pub fn set_keymap(&mut self, keymap: Keymap) {
        self.ctx.set_keymap(keymap);
    }
}
