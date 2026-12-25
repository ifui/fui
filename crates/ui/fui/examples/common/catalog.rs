//! Widget catalog shared by the `catalog` example and snapshot tests.

#[path = "picture.rs"]
mod picture;

use fui::{
    Align, App, Bitmap, BoxShadow, Color, Date, Font, Frame, Gradient, IconName, Place, Rect,
    Shortcut, Side, Sort, SortDirection, Style, TableColumn, Time, ToastPosition, Ui,
};

fui::actions! {
    enum Command {
        Undo = "catalog.undo",
    }
}

pub struct Catalog {
    /// The color the custom areas draw with, from the theme.
    ink: fui::Color,
    /// Seconds the wave has played, the clock when it last ran, and whether it is playing.
    wave_time: f32,
    wave_seen: f32,
    wave_playing: bool,
    /// Which parts the dropdown menu's checked items show.
    menu_shown: [bool; 3],
    /// Changes when the cells of the custom area do.
    cells_version: u64,
    pub name: String,
    pub note: String,
    pub secret: String,
    pub query: String,
    pub sidebar: f32,
    pub agree: bool,
    pub notify: bool,
    pub plan: u8,
    pub volume: f64,
    pub seats: i32,
    pub fruit: usize,
    pub tab: usize,
    pub row: Option<usize>,
    pub rows: std::collections::BTreeSet<usize>,
    pub tasks: Vec<&'static str>,
    pub sort: Option<Sort>,
    pub folder: Option<u32>,
    pub overlay: bool,
    pub panel: Option<((f32, f32), (f32, f32))>,
    pub picture: Option<Bitmap>,
    pub layers: [bool; 3],
    pub price: (u32, u32),
    pub city: &'static str,
    pub day: Option<Date>,
    pub due: Option<Date>,
    pub page: u8,
    pub pager: usize,
    pub pager_many: usize,
    pub pager_simple: usize,
    pub pager_off: usize,
    pub view: usize,
    // One value per row that edits something, so rows do not share state.
    pub project: String,
    pub search: String,
    pub link: String,
    pub filter: String,
    pub fixed: String,
    pub code: String,
    pub sized: String,
    pub locked: String,
    pub short: String,
    pub email: String,
    pub color: Color,
    pub shade: Color,
    pub tag: Color,
    pub long_note: String,
    pub message: String,
    pub full_name: String,
    pub about: String,
    pub project_name: String,
    pub project_about: String,
    pub username: String,
    pub owner: String,
    pub updates: bool,
    pub beta: bool,
    pub theme: u8,
    pub tier: u8,
    pub density: u8,
    pub alignment: u8,
    pub sync: bool,
    pub offline: bool,
    pub backups: bool,
    pub rating: i32,
    pub opacity: f64,
    pub zoom: f64,
    pub level: f64,
    pub hours: (u32, u32),
    pub band: (u32, u32),
    pub span: (u32, u32),
    pub percent: u32,
    pub rate: f64,
    pub count: i32,
    pub limit: i32,
    pub unit: usize,
    pub format: usize,
    pub mode: usize,
    pub role: usize,
    pub origin: &'static str,
    pub town: &'static str,
    pub toasts: u32,
    pub goal: i32,
    pub pressed: [bool; 10],
    pub align: Option<u8>,
    pub layout: Option<u8>,
    pub marks: Vec<u8>,
    pub scale: Option<u8>,
    pub group_span: Option<u8>,
    pub appearance: u8,
    pub browse: u8,
    pub stops: Vec<&'static str>,
    pub labels: Vec<(String, String)>,
    pub label_values: Vec<String>,
    pub new_label: Option<String>,
    pub width: String,
    pub height: String,
    pub region: &'static str,
    pub start: Option<Date>,
    pub end: Option<Date>,
    pub expiry: Option<Date>,
    pub alarm: Option<Time>,
    pub shift: Option<Time>,
    pub frozen: Option<Time>,
    pub visit: Option<Date>,
    pub stay: Option<(Date, Date)>,
    pub period: Option<(Date, Date)>,
    pub pane: usize,
    pub step: usize,
    pub section: u8,
    pub area: u8,
    pub widths: Vec<f32>,
    pub split: f32,
    pub alert_open: bool,
    pub tags: Vec<&'static str>,
}

#[path = "catalog/controls.rs"]
mod controls;
#[path = "catalog/custom.rs"]
mod custom;
#[path = "catalog/data.rs"]
mod data;
#[path = "catalog/fields.rs"]
mod fields;
#[path = "catalog/forms.rs"]
mod forms;
#[path = "catalog/inputs.rs"]
mod inputs;
#[path = "catalog/layout.rs"]
mod layout;
#[path = "catalog/menus.rs"]
mod menus;
#[path = "catalog/paint.rs"]
mod paint;
#[path = "catalog/popups.rs"]
mod popups;
#[path = "catalog/state.rs"]
mod state;
#[path = "catalog/support.rs"]
mod support;
#[path = "catalog/texts.rs"]
mod texts;
#[path = "catalog/windows.rs"]
mod windows;
use support::ALONE;
pub use support::Alone;

/// A catalog row, as laid out in the last frame.
#[allow(dead_code)] // read by the snapshot tests
pub struct Shown {
    pub group: String,
    pub api: String,
    pub what: String,
    /// The widget's area in logical pixels.
    pub rect: Rect,
}

thread_local! {
    /// The rows of the last frame, in order.
    pub static SHOWN: std::cell::RefCell<Vec<Shown>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl Catalog {
    /// Shows one row instead of the catalog.
    #[allow(dead_code)] // used by the site's live examples
    pub fn show_alone(&mut self, ui: &mut Ui<'_>, alone: Alone) {
        ALONE.set(Some((alone, 0)));
        self.rows(ui);
        ALONE.set(None);
    }

    fn rows(&mut self, ui: &mut Ui<'_>) {
        self.texts(ui);
        self.inputs(ui);
        self.forms(ui);
        self.data(ui);
        self.popups(ui);
        self.layout(ui);
        self.custom(ui);
    }
}
