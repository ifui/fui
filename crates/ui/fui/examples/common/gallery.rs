//! Gallery shared by the `gallery` example, the documentation site and snapshot tests.

use fui::{
    Align, App, Color, Date, IconName, Locale, Rect, Shortcut, Sizing, Sort, SortDirection, Style,
    TableColumn, Ui,
};

fui::actions! {
    enum Command {
        Undo = "undo",
    }
}

/// The blocks, in the order they are placed.
const BLOCKS: usize = 16;
/// Narrowest column, and the space between columns and between blocks.
const COLUMN_MIN: f32 = 280.0;
const GAP_X: f32 = 40.0;
const GAP_Y: f32 = 48.0;

#[derive(Default)]
pub struct Gallery {
    /// Shown on a web page, which scrolls: no menu bar, only room for focus rings around, and no
    /// dialog or toasts, which would cover only the gallery's part of the page.
    pub in_page: bool,
    /// Height of everything below the menu bar in the last frame.
    pub height: f32,
    pub name: String,
    pub note: String,
    pub template: usize,
    pub git: bool,
    pub tried: bool,
    /// The name of the project last created.
    pub created: Option<String>,
    pub day: Option<Date>,
    pub notify: bool,
    pub motion: bool,
    pub volume: f64,
    pub density: usize,
    pub query: String,
    pub row: Option<usize>,
    pub sort: Option<Sort>,
    pub folder: Option<u32>,
    pub due: Option<Date>,
    pub color: Swatch,
    pub zone: usize,
    pub file_tab: usize,
    pub threads: f64,
    pub redraw: u8,
    pub deleted: u32,
    pub upload: u32,
    pub dialog_open: bool,
    pub fullscreen: bool,
    /// Seconds the wave has played, the clock when it last ran, and whether it is playing.
    pub wave_time: f32,
    pub wave_seen: f32,
    pub wave_playing: bool,
    /// Changes the pattern of the cells.
    pub cells: u64,
    /// Where the name input, the template select and the popover button were last drawn.
    pub input: Rect,
    pub select: Rect,
    pub more: Rect,
    pub masonry: Masonry,
}

/// The color picker's color, blue to begin with.
pub struct Swatch(pub Color);

impl Default for Swatch {
    fn default() -> Swatch {
        Swatch(Color::hex(0x2563eb))
    }
}

/// Which column each block is in. Placed once from the blocks' heights, then kept, so that a
/// block that grows does not move to another column.
#[derive(Default)]
pub struct Masonry {
    columns: Vec<Vec<usize>>,
    heights: [f32; BLOCKS],
    placed: bool,
}

impl Masonry {
    /// Starts over with `count` columns, the blocks dealt in turn until their heights are known.
    fn reset(&mut self, count: usize) {
        self.columns = vec![Vec::new(); count];
        for block in 0..BLOCKS {
            self.columns[block % count].push(block);
        }
        self.placed = false;
    }

    /// Puts each block in the shortest column so far. Returns `false` until every height is known.
    fn place(&mut self) -> bool {
        if self.heights.contains(&0.0) {
            return false;
        }
        let count = self.columns.len();
        let mut columns = vec![Vec::new(); count];
        let mut tops = vec![0.0; count];
        for (block, height) in self.heights.iter().enumerate() {
            let shortest = (0..count).fold(0, |a, b| if tops[b] < tops[a] { b } else { a });
            columns[shortest].push(block);
            tops[shortest] += height + GAP_Y;
        }
        self.columns = columns;
        self.placed = true;
        true
    }
}

impl Gallery {
    /// Whether the blocks have found their columns; until then they may still move.
    #[allow(dead_code)] // read by the site
    pub fn settled(&self) -> bool {
        self.masonry.placed
    }

    pub fn new() -> Gallery {
        Gallery {
            git: true,
            notify: true,
            volume: 64.0,
            density: 1,
            threads: 4.0,
            upload: 40,
            ..Gallery::default()
        }
    }
}

const TEMPLATES: [(usize, &str); 3] = [(0, "Empty window"), (1, "Counter"), (2, "Form")];
const ZONES: [(usize, &str); 5] = [
    (0, "UTC"),
    (1, "Central European Time"),
    (2, "China Standard Time"),
    (3, "Japan Standard Time"),
    (4, "Pacific Time"),
];

/// The files in the table, by stem and extension.
const KINDS: [(&str, &str); 6] = [
    ("notes", "md"),
    ("photo", "png"),
    ("draft", "txt"),
    ("scan", "pdf"),
    ("backup", "zip"),
    ("sketch", "svg"),
];
const FILES: usize = 120;

fn file_name(i: usize) -> String {
    let (stem, ext) = KINDS[i % KINDS.len()];
    format!("{stem}-{:03}.{ext}", i + 1)
}

/// Sizes in KB, varying with the index but the same every frame.
fn file_size(i: usize) -> usize {
    (i * 7919 + 1301) % 9000 + 40
}

fn size_text(kb: usize) -> String {
    if kb < 1000 {
        format!("{kb} KB")
    } else {
        format!("{:.1} MB", kb as f64 / 1000.0)
    }
}

/// A block of the page: a hairline, a title with the API that draws it, then `body`.
fn block(ui: &mut Ui<'_>, title: &str, api: &str, body: impl FnOnce(&mut Ui<'_>)) {
    let t = ui.theme();
    ui.column().w_fill().gap(16).children(|ui| {
        ui.container(Style::default().w_fill().h(1).bg(t.border));
        ui.row().w_fill().justify_between().items_center().children(|ui| {
            ui.text(title).font_medium();
            ui.text(api).text_sm().mono().muted();
        });
        body(ui);
    });
}

/// A label on the left and `control` on the right.
fn labelled(ui: &mut Ui<'_>, label: &str, control: impl FnOnce(&mut Ui<'_>)) {
    ui.row().w_fill().gap(12).items_center().justify_between().children(|ui| {
        ui.text(label).text_sm().muted();
        control(ui);
    });
}

impl App for Gallery {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if !self.in_page {
            self.menus(ui);
        }
        // A page keeps a little room for the focus rings at the edges.
        let pad = if self.in_page { 6.0 } else { 40.0 };
        let (width, _) = ui.window_size();
        let room = width - 2.0 * pad;
        let count = (((room + GAP_X) / (COLUMN_MIN + GAP_X)) as usize).clamp(1, 4);
        if self.masonry.columns.len() != count {
            self.masonry.reset(count);
        }
        ui.scroll().fill().children(|ui| {
            let page = ui.column().w_fill().px(pad).py(if self.in_page { pad } else { 36.0 });
            let (_, page) = page.children_with_response(|ui| {
                ui.row().w_fill().gap(GAP_X).items_start().children(|ui| {
                    for column in self.masonry.columns.clone() {
                        ui.column().w_fill().gap(GAP_Y).children(|ui| {
                            for block in column {
                                let (_, shown) =
                                    ui.column().w_fill().children_with_response(|ui| {
                                        ui.key(block, |ui| self.block(ui, block))
                                    });
                                self.masonry.heights[block] = shown.rect().h;
                            }
                        });
                    }
                });
            });
            self.height = page.rect().h;
        });
        if !self.masonry.placed && !self.masonry.place() {
            ui.request_repaint();
        }
    }
}

impl Gallery {
    fn block(&mut self, ui: &mut Ui<'_>, block: usize) {
        match block {
            0 => self.wave(ui),
            1 => self.project(ui),
            2 => self.calendar(ui),
            3 => self.preferences(ui),
            4 => self.files(ui),
            5 => self.text(ui),
            6 => self.cells(ui),
            7 => self.explorer(ui),
            8 => self.questions(ui),
            9 => self.buttons(ui),
            10 => self.pickers(ui),
            11 => self.overlays(ui),
            12 => self.shortcuts(ui),
            13 => self.code(ui),
            14 => self.rendering(ui),
            _ => self.feedback(ui),
        }
    }
}

#[path = "gallery/forms.rs"]
mod forms;
#[path = "gallery/workbench.rs"]
mod workbench;
