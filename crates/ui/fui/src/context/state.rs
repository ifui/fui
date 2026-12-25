//! 上下文状态字段：界面主题、输入、布局、滚动、焦点、文本编辑与帧调度缓存。

use super::images;
use super::support::Shown;
use super::touch;
use super::*;

/// 界面跨帧保留的状态；不依赖窗口，测试可用 [`Offscreen`] 驱动，完整示例见 [`Context::new`]。
pub struct Context {
    pub(crate) theme: Theme,
    pub(crate) locale: Locale,
    pub(crate) zoom: f32,
    #[doc = "Light and dark."]
    pub(super) themes: [Theme; 2],
    pub(super) appearance: Appearance,
    pub(super) system_dark: bool,
    pub(super) text_scale: TextScale,
    #[doc = "The system's text size; see [`Context::set_system_text_scale`]."]
    pub(super) system_text_scale: f32,
    #[doc = "See [`Context::set_text_antialias`]; `None` keeps the renderer's."]
    pub(super) text_antialias: Option<TextAntialias>,
    #[doc = "Colors fading from one theme to another: from, to, and how far, 0–1."]
    pub(super) theme_fade: Option<(Theme, Theme, f32)>,
    #[doc = "The app's theme while a scoped theme is built with."]
    pub(crate) app_theme: Option<Theme>,
    #[doc = "What painting reads from the app's theme."]
    pub(super) app_ink: Ink,
    #[doc = "Scoped themes of the build, outermost first."]
    pub(crate) theme_scopes: Vec<ThemeScope>,
    #[doc = "One more than the index of each node's innermost scope, 0 for none; empty without scopes."]
    pub(super) node_scopes: Vec<u32>,
    #[doc = "Input for the next frame, written by the window layer."]
    pub input: Input,
    pub(crate) tree: Tree,
    pub(crate) elements: Vec<Content>,
    pub(crate) strings: String,
    pub(crate) clips: Vec<Rect>,
    #[doc = "Layer of each node: 0 is the base, each overlay subtree adds one in declaration order."]
    pub(crate) layers: Vec<u16>,
    #[doc = "`clips` in physical pixels, where scrolled content draws; see [`Tree::drawn`]."]
    pub(crate) clips_px: Vec<Pixels>,
    pub(crate) top_layer: u16,
    #[doc = "The layer each layer was declared in (the base maps to itself)."]
    pub(super) layer_parents: Vec<u16>,
    #[doc = "Open popups closable with Escape (panel or dialog backdrop), this pass, with the node of one the pointer passes through, which is not hit."]
    pub(super) closers: Vec<(Id, Option<u32>)>,
    #[doc = "Topmost closable popup of the previous pass, the only one that gets Escape."]
    pub(super) escape_target: Option<Id>,
    #[doc = "Since when the pointer has hovered the current widget."]
    pub(crate) hot_since: Option<Instant>,
    #[cfg(feature = "i18n")]
    #[doc = "The installed translations' revision this context last followed."]
    pub(super) translations_seen: u64,
    #[doc = "When a tooltip was last showing: the next one soon after needs no wait."]
    pub(crate) tooltip_at: Option<Instant>,
    #[doc = "Whether the hovered widget was pressed: its tooltip stays hidden until the pointer leaves it, so that it does not cover the popup the press opened."]
    pub(crate) tooltip_pressed: bool,
    #[doc = "Identity of the tooltip Escape or activation closed, until hover and focus leave."]
    pub(crate) tooltip_hidden: Option<Id>,
    #[doc = "Earliest timed redraw."]
    pub(crate) wake: Option<Instant>,
    #[doc = "The input whose caret blinks, if one has focus."]
    pub(super) caret_blink: Option<Blink>,
    #[doc = "Widgets with an open menu or panel, and the frame last seen."]
    pub(crate) popups: IdMap<Id, u64>,
    #[doc = "Containers whose available width was queried this frame."]
    pub(crate) measured: Vec<(Id, u32)>,
    #[doc = "Containers that build only the rows near their visible part: id, node, and the range of their height built. A pass whose visible part leaves that range is rebuilt."]
    pub(crate) culled: Vec<(Id, u32, f32, f32)>,
    #[doc = "The scopes of the rows of keyed lists, read before the rows are declared."]
    pub(crate) row_scopes: Vec<Id>,
    #[doc = "Their content width after the last layout, and the frame last queried."]
    pub(crate) widths: IdMap<Id, (f32, u64)>,
    #[doc = "Context menus: position and frame last seen."]
    pub(crate) menus: IdMap<Id, ((f32, f32), u64)>,
    #[doc = "Dialogs that are open, by application key."]
    pub(crate) dialogs: IdMap<Id, DialogState>,
    pub(crate) entry_focus: Option<DialogFocus>,
    #[doc = "Dialogs the user closed in this pass: Escape, the scrim, a drag or a cancel."]
    pub(crate) dismissed: Vec<Id>,
    pub(crate) toggles: IdMap<Id, (bool, u64)>,
    #[doc = "Of a tree's branch declared inside another: that other."]
    pub(crate) inside: IdMap<Id, Id>,
    pub(crate) forms: IdMap<Id, (f32, u64)>,
    #[doc = "State of `Ui::local`."]
    pub(crate) locals: IdMap<Id, (Box<dyn std::any::Any>, u64)>,
    #[doc = "A press on a drag source that becomes a drag once the pointer moves far enough."]
    pub(crate) pending_drag: Option<crate::ui::drag::PendingDrag>,
    #[doc = "The drag in progress."]
    pub(crate) drag: Option<crate::ui::drag::ActiveDrag>,
    pub(crate) cursor: CursorIcon,
    #[doc = "Widget clicked with the secondary button."]
    pub(crate) secondary: Option<Id>,
    #[doc = "Widget the middle button was pressed on."]
    pub(super) middle_active: Option<Id>,
    #[doc = "Widget clicked with the middle button."]
    pub(crate) middle_clicked: Option<Id>,
    #[doc = "Consecutive click count (2 for a double click)."]
    pub(crate) clicks: u32,
    pub(super) last_press: Option<(Instant, (f32, f32))>,
    #[doc = "Text or an image copied this frame; copying one drops the other."]
    pub(crate) clipboard: Option<String>,
    pub(crate) clipboard_image: Option<crate::ClipboardImage>,
    #[doc = "Writes an image to the system clipboard. Set once an image is copied, so that apps that copy none link none of it, nor the PNG decoder Windows needs."]
    pub(crate) write_image: Option<fn(&crate::ClipboardImage)>,
    pub(crate) title: Shown,
    pub(crate) quit: bool,
    pub(crate) fullscreen: Option<bool>,
    pub(crate) always_on_top: Option<bool>,
    pub(crate) window_decorations: Option<bool>,
    pub(crate) click_through: Option<bool>,
    #[doc = "Requested window position and content size."]
    pub(crate) move_window: Option<(f32, f32)>,
    pub(crate) resize_window: Option<(f32, f32)>,
    pub(crate) minimize_window: bool,
    pub(crate) maximize_window: Option<bool>,
    #[doc = "Where the window is on the screen; see [`Self::set_window_position`]."]
    pub(crate) window_position: Option<(f32, f32)>,
    #[doc = "See [`Self::set_window_maximized`] and [`Self::set_window_focused`]."]
    pub(crate) window_maximized: bool,
    pub(crate) window_focused: bool,
    #[doc = "Whether the last frame read the position, so that a move is worth a frame."]
    pub(crate) position_read: std::cell::Cell<bool>,
    #[doc = "The native window, while a frame of it is drawn."]
    pub(crate) native: Option<Arc<winit::window::Window>>,
    #[doc = "The screens and their bounds in physical pixels, read on first use; forgotten when they change."]
    pub(crate) monitors: std::cell::OnceCell<(Vec<crate::window::Monitor>, Vec<Rect>)>,
    pub(crate) focus_window: bool,
    pub(crate) attention: Option<Option<Attention>>,
    pub(crate) badge: Shown,
    pub(crate) drag_window: bool,
    pub(crate) drag_out: Option<crate::DragOut>,
    #[doc = "The widget a drag out of the window started from, until it reports how it ended."]
    pub(crate) drag_out_source: Option<Id>,
    #[doc = "A drag out ended before this frame, so the widget it started from has had its say."]
    pub(crate) drag_out_over: bool,
    #[doc = "The press that is held moves the window once the pointer goes further than a click moves."]
    pub(crate) moves_window: bool,
    pub(crate) window_menu: Option<(f32, f32)>,
    pub(crate) title_bar_double_click: bool,
    pub(crate) file_dialog: Option<(Id, FileDialog)>,
    pub(crate) window: Window,
    pub(crate) windows: Vec<Window>,
    pub(crate) open_windows: Vec<(Window, Options)>,
    pub(crate) close_window: bool,
    pub(crate) request_close: bool,
    pub(crate) hide_window: bool,
    pub(crate) waker: Waker,
    #[doc = "Interactive widgets of this frame."]
    pub(crate) widgets: Vec<(Id, u32)>,
    #[doc = "Those of them that only show something, such as images and icons, whose presses go to a widget they are in."]
    pub(crate) decorations: Vec<(Id, u32)>,
    #[doc = "Labels registered for tooltip hover only, not for pointer presses."]
    pub(crate) tooltip_labels: Vec<(Id, u32)>,
    #[doc = "Those of them the pointer passes through: laid out, but never hit."]
    pub(crate) passive: IdSet<Id>,
    #[doc = "By the last layout: the widget each decoration's presses go to."]
    pub(super) pressed_through: IdMap<Id, Id>,
    #[doc = "Scratch: the widget of each node."]
    pub(super) node_widgets: Vec<Option<Id>>,
    #[doc = "Labels with selectable text."]
    pub(crate) selectables: Vec<(Id, u32)>,
    #[doc = "Selection in a label, in byte positions."]
    pub(crate) text_selection: Option<(Id, Cursor)>,
    pub(crate) editables: Vec<Id>,
    #[doc = "Touch selection handles and edit menu."]
    pub(crate) touch: touch::TouchSelection,
    #[doc = "A command of an edit menu, this frame, and the text input or selectable text it is for."]
    pub(crate) edit_command: Option<(Id, text::EditCommand)>,
    #[doc = "The edit menu a right click opened on a text input or selectable text."]
    pub(crate) text_menu: Option<crate::ui::TextMenu>,
    #[doc = "Widgets the app gives a context menu of its own, this pass."]
    pub(crate) context_menu_targets: IdSet<Id>,
    #[doc = "In declaration order."]
    pub(crate) menu_items: Vec<(Id, u32)>,
    #[doc = "`menu_items` of the previous pass."]
    pub(crate) menu_items_before: Vec<(Id, u32)>,
    #[doc = "Tree rows in display order. Arrow keys use the previous pass's."]
    pub(crate) tree_lines: Vec<TreeLine>,
    pub(crate) last_tree_lines: Vec<TreeLine>,
    #[doc = "Widgets that handle drags themselves: dragging on them does not scroll."]
    pub(crate) grabbers: Vec<Id>,
    #[doc = "Widgets in a title bar, such as its window buttons, which keep the pointer over the edges that resize a window without decorations."]
    pub(crate) title_bar_widgets: IdSet<Id>,
    #[doc = "The widget marked as the window's maximize button, this frame."]
    pub(crate) maximize_button: Option<Id>,
    #[doc = "Scroll areas: the id of each state, its node, and whether it scrolls across. An area that scrolls both ways has a state for each."]
    pub(crate) scrollers: Vec<(Id, u32, bool)>,
    #[doc = "Nodes above a scroll area that scroll across with it, as a table's header does: the area's id and the node. Wheel and touch over one scroll the area too."]
    pub(crate) followers: Vec<(Id, u32)>,
    #[doc = "Scroll areas that come to rest on a child, and the part of it: start, center or end."]
    pub(crate) snaps: Vec<(Id, Align)>,
    /// The scroll area of each node, down and across, while more than one is declared.
    pub(super) scroll_nodes: Vec<[Option<Id>; 2]>,
    /// Scroll areas that keep to their end while there, this pass.
    pub(crate) sticky: Vec<Id>,
    /// Scroll areas to bring to their end this frame.
    pub(crate) end_requests: Vec<Id>,
    /// Offsets asked for through `Ui::set_scroll_offset` this frame.
    pub(crate) offset_requests: Vec<(Id, f32)>,
    /// Focus reveals can refine an app's offset for the rest of this frame.
    pub(super) focus_offsets: Vec<(Id, f32)>,
    pub(super) reveal_offsets: Vec<(Id, f32)>,
    /// Edits asked for through `Ui::replace_text` and `Ui::select_text` this frame, in order.
    pub(crate) text_requests: Vec<(Id, TextRequest)>,
    /// Canvas nodes declared to fill themselves with an opaque color.
    pub(crate) opaque: Vec<u32>,
    pub(crate) cmds: Vec<Cmd>,
    /// The paths of `Cmd::Path`.
    pub(crate) paths: fui_render::PathList,
    /// Set once a canvas paints a path.
    pub(crate) replay_path: Option<ReplayPath>,
    /// Byte ranges in `strings` of wrapped text lines.
    pub(crate) lines: Vec<(u32, u32)>,
    /// Runs of paragraphs of styled text, in declaration order.
    pub(crate) runs: Vec<crate::rich::Run>,
    /// Links and tags in such paragraphs: id and index in `runs`.
    pub(crate) links: Vec<(Id, u32)>,
    /// What the lines of such paragraphs draw, line by line.
    pub(crate) pieces: Vec<crate::rich::Piece>,
    /// Scratch: the parts of a line in one direction, in visual order.
    pub(crate) line_order: Vec<(u32, u32, bool)>,
    /// Keys used this frame, checked for duplicates in debug builds.
    pub(super) keys: IdSet<Id>,
    pub(super) warned: IdSet<Id>,
    /// Previous frame: visible rect and layer of each widget, in declaration order.
    pub(super) hits: Vec<(Id, Rect, u16)>,
    /// Previous frame: visible and full rects.
    pub(super) rects: IdMap<Id, (Rect, Rect)>,
    /// Previous frame: local full rect and transform for widgets inside transformed subtrees.
    pub(super) local_rects: IdMap<Id, (Rect, Transform)>,
    /// Previous-pass overlay anchors: by id, with or without a visibility requirement.
    pub(super) overlay_anchors: Vec<(Id, bool, Option<Rect>)>,
    /// Previous frame: vertical scroll areas.
    pub(super) scroll_hits: Vec<(Id, Rect, u16)>,
    /// Previous frame: horizontal scroll areas.
    pub(super) scroll_hits_x: Vec<(Id, Rect, u16)>,
    pub(crate) scroll: IdMap<Id, ScrollState>,
    /// Virtual lists whose rows differ in height or have keys.
    pub(crate) lists: IdMap<Id, ListRows>,
    /// Down and across.
    pub(super) inertia: [Inertia; 2],
    /// The area each wheel or trackpad gesture scrolls, down and across, and when it last did.
    pub(super) scroll_gesture: [Option<(Id, Instant)>; 2],
    /// An ongoing trackpad gesture with reported phases, kept to its area across siblings.
    pub(super) scroll_flow: ScrollFlow,
    /// Widgets that asked for pinches, and the one this frame's pinch zooms.
    pub(crate) pinchers: Vec<Id>,
    pub(crate) pinched: Option<Id>,
    /// Input selection, its rectangle, preferred column and frame last used.
    pub(crate) carets: IdMap<Id, Caret>,
    /// Input undo histories, made by the first edit, and frame last used.
    pub(crate) histories: IdMap<Id, (History, u64)>,
    /// Lines of multiline inputs, with the text they were wrapped from, and the frame last seen.
    pub(crate) wraps: IdMap<Id, KeptLines>,
    /// Wrapped labels measured and broken into lines in the last pass.
    pub(crate) labels: labels::Labels,
    /// Text being edited in number inputs.
    pub(crate) edits: IdMap<Id, (String, u64)>,
    /// Byte ranges of input lines in `strings`, see `Content::Input`.
    pub(crate) input_lines: Vec<(u32, u32)>,
    /// Byte ranges of inputs' values highlighted in a color, see `Content::Input`.
    pub(crate) input_highlights: Vec<(std::ops::Range<u32>, Color)>,
    /// The options and tabs disabled, by position, and the days of calendars, as noted while the
    /// widgets that name them are set up.
    pub(crate) disabled_items: Vec<u32>,
    pub(crate) disabled_days: Vec<crate::date::Date>,
    /// Scratch: byte ranges of lines in an input's text.
    pub(crate) scratch_lines: Vec<(usize, usize)>,
    /// The text of an input while an input method composes in it, kept to reuse its memory.
    pub(crate) composed: String,
    /// What the focused text input last brought its caret into view for.
    pub(crate) followed: Followed,
    pub(crate) hot: Option<Id>,
    /// The decoration the pointer hovers in `hot`, which takes its presses.
    pub(crate) hot_decoration: Option<Id>,
    pub(crate) hot_tooltip: Option<Id>,
    /// The focused widget that handled an activation key this pass.
    pub(crate) keyboard_activation: Option<Id>,
    /// Topmost vertical and horizontal scroll areas the mouse pointer hovers. A touch hovers none.
    pub(crate) hot_scroll: [Option<Id>; 2],
    /// Those of them at whose scrollbar's edge the pointer is.
    pub(crate) hot_edge: [Option<Id>; 2],
    /// Whether the pointer left the window while a press held it: its last point still tells a
    /// drag where the pointer is, but nothing is hovered past the edge.
    pub(crate) pointer_outside: bool,
    /// A canvas or custom area under the pointer that asks for a frame on every move in it.
    pub(crate) pointer_tracked: bool,
    pub(crate) active: Option<Id>,
    /// A finger rests on it, or tapped it a moment ago: it looks pressed.
    pub(crate) touched: Option<Id>,
    pub(crate) clicked: Option<Id>,
    /// The widget a mouse press began on, in the first pass of the frame; a touch sets none.
    pub(crate) press_started: Option<Id>,
    /// The trigger of a menu that the press of the primary button has just opened or closed,
    /// until the button is let go. Rows of the menu are chosen by letting go on them, and the
    /// release on the trigger is not a click that toggles the menu again.
    pub(crate) menu_held: Option<Id>,
    /// The widget whose press ended this pass.
    pub(crate) released: Option<Id>,
    /// The widgets that reported the keyboard in this pass, and those that did in the one
    /// before: one of those missing from these has lost it.
    pub(crate) focus_holders: Vec<Id>,
    pub(crate) focus_held: Vec<Id>,
    /// Whether the widget being placed is made of parts, as a combobox is.
    pub(crate) composite: bool,
    pub(crate) focus: Option<Id>,
    pub(crate) focus_claimed: bool,
    /// Focus did not come from the pointer, or the usable area changed: scroll it into view.
    pub(crate) reveal_focus: bool,
    /// A widget to scroll into view after layout, with `Ui::scroll_into_view`.
    pub(crate) reveal: Option<Id>,
    /// The caret of a growing text input to scroll into view after layout: the input and where.
    pub(crate) reveal_caret: Option<(Id, Rect)>,
    /// 帧耗时统计与焦点检查。
    pub(super) inspector: super::profile::Inspector,
    /// 列表行定位请求与滑行目标。
    pub(crate) rows: super::scroll_state::RowScroll,
    /// 指针位置历史与触摸滚动状态。
    pub(super) pointer: super::pointer::PointerTrack,
    /// 过渡与弹簧状态。
    pub(super) motion: super::animate::Animations,
    /// Focus came from the keyboard: show the focus ring.
    pub(crate) focus_visible: bool,
    /// Widget just focused with Tab; an input selects all.
    pub(crate) tabbed: Option<Id>,
    pub(crate) focusables: Vec<(Id, u32)>,
    /// Those of them that Tab passes over, focused only by the pointer or the app.
    pub(crate) tab_skipped: IdSet<Id>,
    /// Focusables that stay transparent until focused, paired with the enclosing node whose
    /// opacity still gates whether Tab can reach them.
    pub(crate) reveal_on_focus: Vec<(Id, u32)>,
    /// Programmatic requests, newest last. A valid request can wait behind a modal.
    pub(super) focus_requests: Vec<FocusRequest>,
    /// The deferred focus target last given another pass to be built.
    pub(crate) sought_focus: Option<Id>,
    /// The Tab stops of each widget made of parts, as (widget, stop), the one that stands for it
    /// first; and those of the pass before, for what is asked ahead of a widget.
    pub(crate) parts: Vec<(Id, Id)>,
    pub(crate) parts_before: Vec<(Id, Id)>,
    /// The first control declared since a field cleared this, enabled or not, for it to name.
    pub(crate) first_control: Option<Id>,
    /// Modal backdrop node. Focus stays in its layer and above.
    pub(crate) modal: Option<u32>,
    /// See [`Context::accessibility`].
    pub(crate) access: Vec<Access>,
    /// Physical per logical pixel, for accessibility coordinates and images.
    pub(crate) scale: f32,
    /// Bitmaps drawn smaller than they are, averaged once per size.
    pub(crate) images: images::Images,
    /// Requests from assistive technology, applied in order, one per pass.
    pub(crate) access_requests: VecDeque<(Id, AccessRequest)>,
    /// The assistive focus target to check against this pass's layout.
    pub(crate) assistive_focus: Option<Id>,
    /// Input text set by assistive technology for its target to take this pass.
    pub(crate) access_value: Option<(Id, String)>,
    pub(crate) ime: Option<ImeTarget>,
    pub(crate) repaint: bool,
    /// This pass handled input that may change app state: build again.
    pub(crate) settle: bool,
    /// This pass relied on unknown or stale layout: build again.
    pub(crate) relayout: bool,
    /// 绘制、滚动与损伤比较的前后帧缓存。
    pub(crate) paint: super::damage::PaintCache,
    /// Window edge insets (such as the iOS safe area), used as root padding.
    pub(crate) insets: crate::style::Edges,
    /// Integrated title-bar safe-area insets.
    pub(crate) title_bar_insets: crate::window::TitleBarInsets,
    pub(crate) toasts: Vec<crate::ui::toast::Entry>,
    pub(crate) toast_position: crate::ui::toast::ToastPosition,
    /// How far the app's own bars reach in from each edge; see [`Ui::set_toast_insets`].
    pub(crate) toast_insets: crate::style::Edges,
    /// Pass count. Also varies the hash of always-redrawn custom areas.
    pub(crate) frames: u64,
    /// Effective opacity of each node.
    pub(crate) opacities: Vec<f32>,
    /// Keys handled by the focused widget and open popups in the previous pass.
    pub(super) handled: KeySet,
    pub(super) handling: KeySet,
    pub(super) keymap: Arc<Keymap>,
    /// Actions true in this pass.
    pub(crate) triggered: Vec<ActionKey>,
    /// Actions true in the next pass.
    pub(crate) triggering: Vec<ActionKey>,
    /// Actions disabled in the previous pass.
    pub(super) actions_off: Vec<ActionKey>,
    pub(crate) actions_set: Vec<(ActionKey, bool)>,
    pub(crate) modal_before: bool,
    /// A dismissing dialog restored focus before the next pass removes its scrim.
    pub(crate) modal_focus_restored: bool,
    pub(super) last_time: Option<Instant>,
    /// Origin of continuous animations: the time of the first frame.
    pub(crate) epoch: Instant,
    /// Seconds since the previous frame, in the first pass; 0 in later passes.
    pub(super) dt: f32,
    /// Seconds since the previous frame, in every pass.
    pub(super) frame_dt: f32,
}
