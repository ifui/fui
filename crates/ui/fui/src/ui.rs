//! Immediate-mode interface building.
//!
//! Widget positions come from the previous frame's layout, which is why interaction results are
//! known at declaration. A widget id derives from its parent, kind and index among that kind.
//! Lists that change need [`Ui::key`].

mod accordion;
mod avatar;
mod breadcrumb;
mod button;
mod calendar;
mod canvas;
mod checkbox;
mod clipboard_ops;
mod collapsible;
mod color_picker;
mod combobox;
mod container;
mod description_list;
mod diagnostics;
pub(crate) mod drag;
mod elements;
mod feedback;
mod floating_panel;
mod form;
mod icon;
mod image;
mod indicator;
mod keys;
mod layers;
pub(crate) mod list;
mod menu;
mod menu_bar;
mod motion_ops;
mod number;
mod pagination;
mod painter;
mod popup;
mod popup_button;
mod radio;
mod reorderable;
mod resizable;
mod rich_text;
mod scroll;
mod segmented;
mod select;
mod sidebar;
mod slider;
mod state;
mod steps;
mod switch;
mod table;
mod tabs;
mod text;
pub(crate) mod text_input;
mod text_menu;
mod theme_ops;
mod time_input;
pub(crate) mod toast;
mod toggle;
mod toggle_group;
mod touch_select;
pub(crate) mod tree;
mod widget;
mod window_ops;

pub use accordion::{Accordion, AccordionItem, AccordionUi};
pub use avatar::{Avatar, AvatarGroup};
pub use breadcrumb::{Breadcrumb, BreadcrumbItem, BreadcrumbUi};
pub use button::{Button, ButtonVariant};
pub use calendar::{Calendar, CalendarRange, DatePicker, DateRangePicker};
pub use canvas::{Canvas, CustomArea, Ime};
pub use checkbox::Checkbox;
pub use collapsible::Collapsible;
pub use color_picker::ColorPicker;
pub use combobox::Combobox;
pub use container::Container;
pub use description_list::{DescriptionItem, DescriptionList, DescriptionListUi};
pub use drag::DropTarget;
pub use feedback::{Alert, Badge, Empty, Kbd, Spinner, Tone};
pub use floating_panel::FloatingPanel;
pub use form::{Field, Form};
pub(crate) use icon::Shapes;
pub use icon::{Icon, IconCategory, IconName, IconSource};
pub use image::ImageError;
#[cfg(windows)]
pub(crate) use image::png_rgba;
pub use image::{Bitmap, Image};
pub use list::{KeyedList, List};
pub use menu::{MenuItem, Submenu};
pub use menu_bar::{Menu, MenuBar};
pub use number::{Num, NumberInput};
pub use pagination::Pagination;
pub use painter::Painter;
pub use popup::{
    AlertDialog, ContextMenu, Dialog, Drawer, DropdownMenu, HoverCard, Popover, Reveal, Sheet,
    Tooltip,
};
pub use radio::{Radio, RadioGroup, RadioGroupUi, RadioItem};
pub use reorderable::Reorderable;
pub use resizable::{Resizable, ResizableSecond};
pub use rich_text::{RichText, RichTextUi, TextRun};
use scroll::ScrollSetup;
pub use scroll::{ScrollMetrics, Scrollbar};
pub use segmented::{Segmented, SegmentedItem, SegmentedUi};
pub use select::Select;
pub use sidebar::SidebarItem;
pub use slider::{Progress, RangeSlider, Slider};
pub use steps::{StepItem, Steps, StepsUi};
pub use switch::Switch;
pub use table::{Sort, SortDirection, Table, TableColumn, TableResponse, TableRow};
pub use tabs::Tabs;
pub use text::Text;
pub use text_input::{TextInput, TextSelection};
pub(crate) use text_menu::TextMenu;
pub use time_input::TimeInput;
pub use toast::{Toast, ToastPosition};
pub use toggle::Toggle;
pub use toggle_group::{ToggleGroup, ToggleGroupUi, ToggleItem};
pub use tree::{Tree, TreeItem, TreeUi};
pub use widget::{Element, Response, Widget};

use std::fmt::{Display, Write as _};
use std::hash::Hash;
use std::ops::Range;
use std::time::Duration;

use fui_render::{Color, Font, FontSystem, Rect, Renderer, TextAntialias};

use accesskit::Role;

use crate::access::Access;
use crate::app::{Appearance, TextScale, Waker};
use crate::clipboard::ClipboardImage;
use crate::context::{Context, ThemeScope};
use crate::element::Content;
use crate::id::Id;
use crate::input::{CursorIcon, Key, KeyCode, KeySet, Shortcut};
use crate::layout::{NONE, Place, float_room};
use crate::motion::{Motion, Spring};
use crate::paint::Ink;
use crate::style::{Align, Sizing, Style};
use crate::theme::Theme;
use crate::wrap::LineBox;

/// Widget kinds, part of derived ids.
#[derive(Debug, Clone, Copy)]
enum Kind {
    Container,
    Text,
    Button,
    Check,
    Input,
    Canvas,
    Custom,
    Scroll,
    List,
    Spacer,
    Switch,
    Separator,
    Overlay,
    Select,
    Tabs,
    Image,
    Radio,
    Collapse,
    Number,
    Table,
    Row,
    Icon,
    Badge,
    Field,
    Widget,
    Accordion,
    Pagination,
}

/// How many kinds there are: one past the last.
const KINDS: usize = Kind::Pagination as usize + 1;

/// The animation slot of the focus ring, apart from those widgets use for themselves.
const RING_SLOT: u8 = u8::MAX;

/// Control sizes, mapped to the theme's control heights.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

impl Size {
    pub(crate) fn height(self, t: &Theme) -> f32 {
        match self {
            Size::Small => t.control_height_sm,
            Size::Medium => t.control_height,
            Size::Large => t.control_height_lg,
        }
    }

    pub(crate) fn font(self, t: &Theme) -> f32 {
        match self {
            Size::Small => t.font_size_sm,
            Size::Medium => t.font_size,
            Size::Large => t.font_size + 1.0,
        }
    }

    /// Horizontal padding, derived from the theme spacing.
    pub(crate) fn padding(self, t: &Theme) -> f32 {
        match self {
            Size::Small => t.spacing * 1.25,
            Size::Medium => t.spacing * 1.75,
            Size::Large => t.spacing * 2.25,
        }
    }
}

/// Geometry, the widget it came from when known, and whether it is a point such as the pointer.
#[derive(Debug, Clone, Copy)]
pub(crate) struct OverlayPlace(Place, Option<Id>, bool);

impl From<Place> for OverlayPlace {
    fn from(place: Place) -> Self {
        Self(place, None, false)
    }
}

impl Place {
    pub(crate) fn following(self, widget: Id) -> OverlayPlace {
        OverlayPlace(self, Some(widget), false)
    }

    /// A [`Place::At`] that is a point such as the pointer, which a float opens away from when
    /// down or right runs short.
    pub(crate) fn at_pointer(self) -> OverlayPlace {
        OverlayPlace(self, None, true)
    }
}

/// Content and typography of a text node.
#[derive(Debug, Clone)]
pub(crate) struct TextSpec {
    text: Range<u32>,
    font: Font,
    color: Color,
    wrap: bool,
    /// Wraps to at most this many lines.
    line_clamp: Option<u32>,
    /// Unwrapped text may shrink and be truncated.
    shrink: bool,
    /// Height of each line; `None` for the font's own.
    line_height: Option<f32>,
    align: Align,
    width: Sizing,
}

/// The handle used to build an interface.
///
/// # Examples
///
/// ```
/// use fui::{App, Ui};
///
/// struct Greeting {
///     name: String,
/// }
///
/// impl App for Greeting {
///     fn ui(&mut self, ui: &mut Ui<'_>) {
///         ui.text_input(&mut self.name).placeholder("Name");
///         ui.text(format_args!("Hello, {}", self.name));
///     }
/// }
/// # fui::doctest::run(Greeting { name: String::new() });
/// ```
pub struct Ui<'a> {
    pub(crate) ctx: &'a mut Context,
    pub(crate) renderer: &'a Renderer,
    parent: Id,
    counts: [u32; KINDS],
    /// In a fixed-height row, where text does not wrap by default.
    single_line: bool,
    /// In a disabled scope.
    disabled: bool,
    /// The element being placed was disabled by an enclosing scope.
    disabled_by_parent: bool,
    /// In a field with an error: controls show it in their frame.
    invalid: bool,
    text_color: Option<Color>,
    text_size: Option<f32>,
    line_height: Option<f32>,
    /// Digits of one width in text inside.
    tabular_nums: bool,
    /// Weight, slant and family that containers give text inside.
    font: text::InheritedFont,
    /// Form label column: last frame's width and this frame's widest so far.
    form: Option<(f32, f32)>,
    /// The popover being built, by trigger id.
    popover: Option<Id>,
    /// The element being placed has a tooltip.
    tooltip_pending: bool,
    /// A menu item was chosen, closing its popover.
    chosen: bool,
    /// The group the avatars being declared are in.
    avatars: Option<avatar::Grouped>,
    /// In a menu: whether its items keep room for an icon, and whether one has had an icon.
    menu_icons: (bool, bool),
    pub(crate) in_modal: bool,
    /// Inside a closing panel, including any layers declared by its content.
    inert: bool,
    /// The target nominated by a dialog body on its first build of an opening.
    entry_target: Option<Option<Id>>,
    menu_bar: Option<menu_bar::BarScope>,
    menu: Option<menu::MenuScope>,
    /// Accumulated scale factor of enclosing transformed containers (1 outside any).
    subtree_scale: f32,
}

impl<'a> Ui<'a> {
    pub(crate) fn new(ctx: &'a mut Context, renderer: &'a Renderer) -> Ui<'a> {
        Ui {
            ctx,
            renderer,
            parent: Id::ROOT,
            counts: [0; KINDS],
            single_line: false,
            disabled: false,
            disabled_by_parent: false,
            invalid: false,
            text_color: None,
            text_size: None,
            line_height: None,
            tabular_nums: false,
            font: text::InheritedFont::default(),
            form: None,
            popover: None,
            tooltip_pending: false,
            chosen: false,
            avatars: None,
            menu_icons: (false, false),
            in_modal: false,
            inert: false,
            entry_target: None,
            menu_bar: None,
            menu: None,
            subtree_scale: 1.0,
        }
    }

    /// Physical pixels per local logical pixel at this point in the tree.
    pub(crate) fn effective_scale(&self) -> f32 {
        self.ctx.scale * self.subtree_scale
    }
}
