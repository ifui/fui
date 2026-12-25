//! The icon browser: every built-in icon, grouped by category and searchable. Clicking an icon copies its
//! `IconName` path. Shared by the `icons` example and the site's icons page.

use fui::{App, CursorIcon, IconCategory, IconName, Ui};

/// Icon sizes to preview, in logical pixels.
const SIZES: [f32; 4] = [16.0, 20.0, 24.0, 32.0];
/// How long a cell shows that its name was copied, in seconds.
const COPIED_FOR: f32 = 1.2;

#[path = "icons/names.rs"]
mod names;
use names::{CHINESE, category_zh};

pub struct Icons {
    /// Inside a web page: no outer padding beyond room for focus rings.
    pub in_page: bool,
    /// Interface text in Chinese.
    pub chinese: bool,
    query: String,
    size: Option<usize>,
    /// The category shown, or every category.
    category: Option<IconCategory>,
    /// The only category to show, without navigation: a page per category.
    pub only: Option<IconCategory>,
    /// With `only`, the height of the content, for a page that sizes its canvas to it.
    pub height: f32,
    /// The icon whose name was last copied, and when.
    copied: Option<(IconName, f32)>,
}

impl Icons {
    pub fn new() -> Icons {
        Icons {
            in_page: false,
            chinese: false,
            query: String::new(),
            size: Some(2),
            category: None,
            only: None,
            height: 0.0,
            copied: None,
        }
    }

    /// Whether `icon` matches the search query.
    fn matches(&self, icon: IconName) -> bool {
        let query = self.query.trim().to_lowercase();
        if query.is_empty() {
            return true;
        }
        let name = icon.name().to_lowercase();
        let chinese = CHINESE.iter().find(|(i, _)| *i == icon).map_or("", |(_, words)| words);
        let category = icon.category();
        let group = category.name().to_lowercase();
        query.split_whitespace().all(|term| {
            name.contains(term)
                || icon.keywords().iter().any(|word| word.contains(term))
                || chinese.contains(term)
                || group.contains(term)
                || category_zh(category).contains(term)
        })
    }

    fn cell(&mut self, ui: &mut Ui<'_>, icon: IconName, size: f32) {
        let t = ui.theme();
        let name = icon.name();
        let now = ui.elapsed().as_secs_f32();
        let copied = matches!(self.copied, Some((i, at)) if i == icon && now - at < COPIED_FOR);
        let cell = ui
            .column()
            .w_fill()
            .items_center()
            .gap(10)
            .px(8)
            .py(16)
            .rounded_md()
            .hover(|s| s.bg(t.muted));
        let (_, response) = cell.children_with_response(|ui| {
            ui.row().h(32).items_center().children(|ui| {
                if copied {
                    ui.icon(IconName::Check).size(size).text_color(t.success);
                } else {
                    ui.icon(icon).size(size);
                }
            });
            let label = if copied {
                if self.chinese { "已复制" } else { "Copied" }.to_string()
            } else {
                name.to_string()
            };
            ui.text(label).text_sm().muted().truncate();
        });
        if response.hovered() {
            ui.set_cursor(CursorIcon::Pointer);
        }
        if response.clicked() {
            ui.copy_text(format_args!("IconName::{name}"));
            self.copied = Some((icon, now));
        }
        if copied {
            ui.request_repaint();
        }
    }
}

impl App for Icons {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let size = SIZES[self.size.unwrap_or(2).min(SIZES.len() - 1)];
        if let Some(category) = self.only {
            // One category on its own page: no navigation, and as tall as its icons.
            self.category = Some(category);
            let shown = self.shown();
            let page = ui.column().w_fill().p(6).gap(16);
            let (_, page) = page.children_with_response(|ui| {
                self.toolbar(ui, false, false);
                self.results(ui, &shown, size);
            });
            self.height = page.rect().h;
            return;
        }
        // The desktop example has its own category navigation; on the site, the page has it.
        let nav = !self.in_page;
        let wide = ui.window_size().0 >= 720.0;
        let pad = if self.in_page { 6.0 } else { 24.0 };
        ui.row().fill().p(pad).gap(24).children(|ui| {
            if nav && wide {
                self.categories(ui);
            }
            ui.column().w_fill().h_fill().gap(16).children(|ui| {
                self.toolbar(ui, nav, wide);
                let shown = self.shown();
                ui.scroll().fill().children(|ui| self.results(ui, &shown, size));
            });
        });
    }
}

impl Icons {
    /// The icons that match the search, in the chosen category.
    fn shown(&self) -> Vec<IconName> {
        IconName::ALL
            .iter()
            .copied()
            .filter(|&icon| self.matches(icon))
            .filter(|icon| self.category.is_none_or(|c| icon.category() == c))
            .collect()
    }

    /// Every category with the number of icons that match the search.
    fn categories(&mut self, ui: &mut Ui<'_>) {
        let matching: Vec<IconName> =
            IconName::ALL.iter().copied().filter(|&icon| self.matches(icon)).collect();
        let all = if self.chinese { "全部" } else { "All" };
        ui.scroll().w(200).h_fill().children(|ui| {
            ui.column().w_fill().gap(2).children(|ui| {
                ui.sidebar_item(&mut self.category, None, all).badge(matching.len());
                for &category in IconCategory::ALL {
                    let count = matching.iter().filter(|i| i.category() == category).count();
                    let name = self.category_name(category);
                    ui.sidebar_item(&mut self.category, Some(category), name).badge(count);
                }
            });
        });
    }

    /// Search and sizes; on a narrow window with navigation, a category select as well.
    fn toolbar(&mut self, ui: &mut Ui<'_>, nav: bool, wide: bool) {
        let placeholder = if self.chinese {
            "搜索图标"
        } else {
            "Search icons"
        };
        if nav && !wide {
            let all = if self.chinese { "全部" } else { "All" };
            let mut options = vec![(None, all.to_string())];
            options.extend(
                IconCategory::ALL.iter().map(|&c| (Some(c), self.category_name(c).to_string())),
            );
            self.search(ui, placeholder);
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.select(&mut self.category, &options);
                ui.spacer();
                self.sizes(ui);
            });
            return;
        }
        ui.row().w_fill().gap(12).items_center().children(|ui| {
            self.search(ui, placeholder);
            self.sizes(ui);
        });
    }

    /// The icons, grouped by category unless one category is chosen.
    fn results(&mut self, ui: &mut Ui<'_>, shown: &[IconName], size: f32) {
        if shown.is_empty() {
            let title = if self.chinese {
                "没有匹配的图标"
            } else {
                "No matching icons"
            };
            ui.column().w_fill().h(240).children(|ui| {
                ui.empty(title).icon(IconName::Search);
            });
            return;
        }
        ui.column().w_fill().gap(28).pb(8).children(|ui| match self.category {
            Some(category) => ui.key(category, |ui| self.grid(ui, shown, size)),
            None => {
                for &category in IconCategory::ALL {
                    let icons: Vec<IconName> =
                        shown.iter().copied().filter(|icon| icon.category() == category).collect();
                    if !icons.is_empty() {
                        ui.key(category, |ui| self.section(ui, category, &icons, size));
                    }
                }
            }
        });
    }
}

impl Icons {
    fn search(&mut self, ui: &mut Ui<'_>, placeholder: &str) {
        ui.text_input(&mut self.query)
            .placeholder(placeholder)
            .icon(IconName::Search)
            .clearable()
            .w_fill();
    }

    fn sizes(&mut self, ui: &mut Ui<'_>) {
        ui.toggle_group(&mut self.size).children(|group| {
            for (i, size) in SIZES.iter().enumerate() {
                group.item(i, format_args!("{size}"));
            }
        });
    }

    fn category_name(&self, category: IconCategory) -> &'static str {
        if self.chinese {
            category_zh(category)
        } else {
            category.name()
        }
    }

    /// A category's heading above its icons.
    fn section(&mut self, ui: &mut Ui<'_>, category: IconCategory, icons: &[IconName], size: f32) {
        ui.column().w_fill().gap(8).children(|ui| {
            ui.text(self.category_name(category)).text_sm().font_medium().muted();
            self.grid(ui, icons, size);
        });
    }

    fn grid(&mut self, ui: &mut Ui<'_>, icons: &[IconName], size: f32) {
        ui.grid(112).w_fill().gap(4).children(|ui| {
            for &icon in icons {
                ui.key(icon, |ui| self.cell(ui, icon, size));
            }
        });
    }
}
