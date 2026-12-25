//! 上下文构造：创建第一帧所需的全部运行时状态。

use super::animate::Animations;
use super::damage::PaintCache;
use super::pointer::PointerTrack;
use super::profile::Inspector;
use super::scroll_state::RowScroll;
use super::*;

impl Context {
    /// Creates interface state with the theme `theme`.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{Context, Theme};
    ///
    /// let ctx = Context::new(Theme::dark());
    /// assert!(ctx.theme().is_dark());
    /// ```
    ///
    /// # 完整示例
    ///
    /// ```
    /// use fui::{App, Context, Offscreen, Theme, Ui};
    ///
    /// struct Counter(u32);
    ///
    /// impl App for Counter {
    ///     fn ui(&mut self, ui: &mut Ui<'_>) {
    ///         if ui.button("Add one").clicked() {
    ///             self.0 += 1;
    ///         }
    ///     }
    /// }
    ///
    /// # fn main() -> Result<(), fui::Error> {
    /// let mut target = Offscreen::new(200.0, 100.0, 1.0)?;
    /// let mut ctx = Context::new(Theme::light());
    /// let mut app = Counter(0);
    /// ctx.frame(&mut target, &mut app);
    ///
    /// // Press on the button, then release.
    /// ctx.input.pointer = Some((10.0, 10.0));
    /// ctx.input.pressed = true;
    /// ctx.frame(&mut target, &mut app);
    /// ctx.input.released = true;
    /// ctx.frame(&mut target, &mut app);
    /// assert_eq!(app.0, 1);
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(theme: Theme) -> Context {
        // The system's text size is 1 until set.
        let theme = theme.with_text_scale(1.0);
        Context {
            theme,
            locale: Locale::en(),
            zoom: 1.0,
            themes: [theme; 2],
            inspector: Inspector::default(),
            appearance: Appearance::System,
            system_dark: false,
            text_scale: TextScale::System,
            system_text_scale: 1.0,
            text_antialias: None,
            theme_fade: None,
            app_theme: None,
            app_ink: Ink::of(&theme),
            theme_scopes: Vec::new(),
            node_scopes: Vec::new(),
            input: Input::default(),
            tree: Tree::default(),
            elements: Vec::new(),
            strings: String::new(),
            clips: Vec::new(),
            clips_px: Vec::new(),
            layers: Vec::new(),
            top_layer: 0,
            layer_parents: Vec::new(),
            closers: Vec::new(),
            escape_target: None,
            hot_since: None,
            #[cfg(feature = "i18n")]
            translations_seen: 0,
            tooltip_pressed: false,
            tooltip_hidden: None,
            tooltip_at: None,
            wake: None,
            caret_blink: None,
            popups: IdMap::default(),
            measured: Vec::new(),
            culled: Vec::new(),
            row_scopes: Vec::new(),
            widths: IdMap::default(),
            dialogs: IdMap::default(),
            entry_focus: None,
            dismissed: Vec::new(),
            toggles: IdMap::default(),
            inside: IdMap::default(),
            forms: IdMap::default(),
            locals: IdMap::default(),
            pending_drag: None,
            drag: None,
            menus: IdMap::default(),
            cursor: CursorIcon::Default,
            secondary: None,
            middle_active: None,
            middle_clicked: None,
            clicks: 0,
            last_press: None,
            clipboard: None,
            clipboard_image: None,
            write_image: None,
            title: Shown::default(),
            quit: false,
            fullscreen: None,
            always_on_top: None,
            window_decorations: None,
            click_through: None,
            move_window: None,
            resize_window: None,
            minimize_window: false,
            maximize_window: None,
            window_position: None,
            window_maximized: false,
            window_focused: true,
            position_read: std::cell::Cell::new(false),
            native: None,
            monitors: std::cell::OnceCell::new(),
            focus_window: false,
            attention: None,
            badge: Shown::default(),
            drag_window: false,
            drag_out: None,
            drag_out_source: None,
            drag_out_over: false,
            moves_window: false,
            window_menu: None,
            title_bar_double_click: false,
            file_dialog: None,
            window: Window::MAIN,
            windows: vec![Window::MAIN],
            open_windows: Vec::new(),
            close_window: false,
            request_close: false,
            hide_window: false,
            waker: Waker::new(|| {}),
            widgets: Vec::new(),
            decorations: Vec::new(),
            tooltip_labels: Vec::new(),
            passive: IdSet::default(),
            pressed_through: IdMap::default(),
            node_widgets: Vec::new(),
            selectables: Vec::new(),
            text_selection: None,
            editables: Vec::new(),
            edit_command: None,
            text_menu: None,
            context_menu_targets: IdSet::default(),
            touch: touch::TouchSelection::default(),
            menu_items: Vec::new(),
            menu_items_before: Vec::new(),
            tree_lines: Vec::new(),
            last_tree_lines: Vec::new(),
            grabbers: Vec::new(),
            title_bar_widgets: IdSet::default(),
            maximize_button: None,
            scrollers: Vec::new(),
            followers: Vec::new(),
            snaps: Vec::new(),
            scroll_nodes: Vec::new(),
            sticky: Vec::new(),
            end_requests: Vec::new(),
            offset_requests: Vec::new(),
            focus_offsets: Vec::new(),
            reveal_offsets: Vec::new(),
            text_requests: Vec::new(),
            opaque: Vec::new(),
            cmds: Vec::new(),
            paths: fui_render::PathList::default(),
            replay_path: None,
            lines: Vec::new(),
            runs: Vec::new(),
            links: Vec::new(),
            pieces: Vec::new(),
            line_order: Vec::new(),
            keys: IdSet::default(),
            warned: IdSet::default(),
            hits: Vec::new(),
            rects: IdMap::default(),
            local_rects: IdMap::default(),
            overlay_anchors: Vec::new(),
            scroll_hits: Vec::new(),
            scroll_hits_x: Vec::new(),
            scroll: IdMap::default(),
            lists: IdMap::default(),
            inertia: Default::default(),
            scroll_gesture: [None; 2],
            scroll_flow: ScrollFlow::default(),
            pinchers: Vec::new(),
            pinched: None,
            carets: IdMap::default(),
            histories: IdMap::default(),
            wraps: IdMap::default(),
            labels: labels::Labels::default(),
            edits: IdMap::default(),
            input_lines: Vec::new(),
            input_highlights: Vec::new(),
            disabled_items: Vec::new(),
            disabled_days: Vec::new(),
            scratch_lines: Vec::new(),
            composed: String::new(),
            followed: Default::default(),
            hot: None,
            hot_decoration: None,
            hot_tooltip: None,
            keyboard_activation: None,
            hot_scroll: [None; 2],
            hot_edge: [None; 2],
            pointer_outside: false,
            pointer_tracked: false,
            active: None,
            touched: None,
            clicked: None,
            press_started: None,
            menu_held: None,
            released: None,
            focus_holders: Vec::new(),
            focus_held: Vec::new(),
            composite: false,
            focus: None,
            focus_claimed: false,
            reveal_focus: false,
            reveal: None,
            reveal_caret: None,
            rows: RowScroll::default(),
            focus_visible: false,
            tabbed: None,
            focusables: Vec::new(),
            focus_requests: Vec::new(),
            sought_focus: None,
            parts: Vec::new(),
            parts_before: Vec::new(),
            first_control: None,
            tab_skipped: IdSet::default(),
            reveal_on_focus: Vec::new(),
            modal: None,
            access: Vec::new(),
            scale: 1.0,
            images: images::Images::default(),
            access_requests: VecDeque::new(),
            assistive_focus: None,
            access_value: None,
            ime: None,
            repaint: false,
            settle: false,
            relayout: false,
            pointer: PointerTrack::default(),
            paint: PaintCache::default(),
            insets: crate::style::Edges::default(),
            title_bar_insets: crate::window::TitleBarInsets::default(),
            toasts: Vec::new(),
            toast_position: Default::default(),
            toast_insets: crate::style::Edges::default(),
            frames: 0,
            opacities: Vec::new(),
            motion: Animations::default(),
            handled: KeySet::default(),
            handling: KeySet::default(),
            keymap: Arc::default(),
            triggered: Vec::new(),
            triggering: Vec::new(),
            actions_off: Vec::new(),
            actions_set: Vec::new(),
            modal_before: false,
            modal_focus_restored: false,
            last_time: None,
            epoch: Instant::now(),
            dt: 0.0,
            frame_dt: 0.0,
        }
    }
}
