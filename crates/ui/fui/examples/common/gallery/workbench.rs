//! 图库中的工作台、项目、日历、文件、文本、单元格与资源管理器区块。

use super::*;

impl Gallery {
    pub(super) fn menus(&mut self, ui: &mut Ui<'_>) {
        ui.menu_bar().children(|ui| {
            ui.menu("File").children(|ui| {
                ui.menu_item("New").icon(IconName::Plus);
                ui.menu_item("Open…");
                ui.menu_separator();
                if ui.menu_item("Quit").clicked() {
                    ui.quit();
                }
            });
            ui.menu("Edit").children(|ui| {
                ui.menu_item("Undo").action(Command::Undo);
            });
            ui.menu("View").children(|ui| {
                let full = if self.fullscreen {
                    "Exit full screen"
                } else {
                    "Full screen"
                };
                if ui.menu_item(full).clicked() {
                    self.fullscreen = !self.fullscreen;
                    ui.set_fullscreen(self.fullscreen);
                }
                ui.menu_separator();
                ui.menu_label("Framework text");
                if ui.menu_item("中文").clicked() {
                    ui.set_locale(Locale::zh_cn());
                }
                if ui.menu_item("English").clicked() {
                    ui.set_locale(Locale::en());
                }
            });
        });
    }

    pub(super) fn wave(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Waveform", "ui.canvas", |ui| {
            let time = self.wave_time;
            ui.canvas(Sizing::FILL, 96).paint(|p| {
                let (w, h) = p.size();
                let ink = p.theme().foreground;
                // Bars two pixels apart, as tall as two sines multiplied, one moving with time.
                let bars = (w / 2.0) as usize;
                for i in 0..bars {
                    let x = i as f32 / bars as f32;
                    let moving = (x * 9.0 - time * 2.0).sin() * (x * 53.0).sin();
                    let level = moving * (1.0 - (2.0 * x - 1.0).abs());
                    let bh = (level.abs() * h).max(1.0);
                    p.rect(Rect::new(i as f32 * 2.0, (h - bh) / 2.0, 1.0, bh), ink);
                }
            });
            let now = ui.elapsed().as_secs_f32();
            if self.wave_playing {
                // Asks for the next frame only while playing.
                self.wave_time += now - self.wave_seen;
                ui.request_repaint();
            }
            self.wave_seen = now;
            ui.row().gap(12).items_center().children(|ui| {
                let (label, icon) = if self.wave_playing {
                    ("Pause", IconName::Pause)
                } else {
                    ("Play", IconName::Play)
                };
                if ui.button(label).icon(icon).outline().small().clicked() {
                    self.wave_playing = !self.wave_playing;
                }
                ui.text("Drawn straight into the frame.").text_sm().muted();
            });
        });
    }

    pub(super) fn project(&mut self, ui: &mut Ui<'_>) {
        block(ui, "New project", "ui.field", |ui| {
            self.input = ui
                .field("Name")
                .required()
                .children(|ui| ui.text_input(&mut self.name).placeholder("my-app").response())
                .rect();
            ui.field("Template").children(|ui| {
                let select = ui.select(&mut self.template, &TEMPLATES).aria_label("Template");
                self.select = select.response().rect();
            });
            ui.field("Description").children(|ui| {
                ui.textarea(&mut self.note).placeholder("Optional");
            });
            ui.checkbox(&mut self.git, "Create a Git repository");
            ui.row().w_fill().gap(8).children(|ui| {
                if ui.button("Cancel").outline().w_fill().clicked() {
                    self.name.clear();
                    self.note.clear();
                    self.tried = false;
                    self.created = None;
                }
                if ui.button("Create").primary().w_fill().clicked() {
                    self.tried = true;
                    let name = self.name.trim();
                    self.created = (!name.is_empty()).then(|| name.to_owned());
                }
            });
            // Always one line high, so that the block keeps its height.
            let t = ui.theme();
            ui.row().h(20).gap(6).items_center().children(|ui| {
                if self.tried && self.created.is_none() {
                    ui.text("Enter a name first.").text_sm().text_color(t.danger);
                } else if let Some(name) = &self.created {
                    ui.icon(IconName::Check).size(14).text_color(t.muted_foreground);
                    ui.text(format_args!("Created {name}")).text_sm().muted();
                }
            });
        });
    }

    pub(super) fn calendar(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Calendar", "ui.calendar", |ui| {
            ui.calendar(&mut self.day);
        });
    }

    pub(super) fn preferences(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Preferences", "ui.switch", |ui| {
            ui.switch(&mut self.notify, "Notify when a build finishes");
            ui.switch(&mut self.motion, "Reduce motion");
            ui.column().w_fill().gap(10).children(|ui| {
                labelled(ui, "Volume", |ui| {
                    ui.text(format_args!("{:.0}", self.volume)).text_sm().muted();
                });
                ui.slider(&mut self.volume, 0.0..=100.0).step(1.0).aria_label("Volume");
            });
            ui.segmented(&mut self.density).small().aria_label("Density").children(|group| {
                group.item(0, "Compact");
                group.item(1, "Default");
                group.item(2, "Roomy");
            });
        });
    }

    pub(super) fn files(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Files", "ui.table", |ui| {
            ui.text_input(&mut self.query).placeholder("Filter").icon(IconName::Search);
            let query = self.query.trim().to_lowercase();
            let mut shown: Vec<usize> = (0..FILES)
                .filter(|&i| query.is_empty() || file_name(i).contains(&query))
                .collect();
            if let Some(sort) = self.sort {
                match sort.column {
                    1 => shown.sort_by_key(|&i| file_size(i)),
                    _ => shown.sort_by_key(|&i| file_name(i)),
                }
                if sort.direction == SortDirection::Descending {
                    shown.reverse();
                }
            }
            let columns = [
                TableColumn::new("Name").sortable(),
                TableColumn::new("Size").w(88).align(Align::End).sortable(),
            ];
            let table = ui.table(&columns, shown.len()).h(204).selected(&mut self.row);
            let table = table.sort(&mut self.sort).show(|row, i| {
                let file = shown[i];
                row.text(file_name(file));
                row.text(size_text(file_size(file))).muted();
            });
            if table.sort_changed() {
                self.row = None;
            }
        });
    }

    pub(super) fn text(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Any script", "ui.text", |ui| {
            for (script, line) in [
                ("中文", "只重绘改变的部分。"),
                ("日本語", "変わった部分だけを描き直す。"),
                ("العربية", "يُكتب من اليمين إلى اليسار."),
                ("עברית", "נכתב מימין לשמאל."),
            ] {
                ui.row().w_fill().gap(16).children(|ui| {
                    ui.text(script).text_sm().muted().w(52);
                    ui.text(line).text_sm().w_fill().selectable();
                });
            }
        });
    }

    pub(super) fn cells(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Cells", "ui.canvas", |ui| {
            let version = self.cells;
            ui.canvas(Sizing::FILL, 96).paint(|p| {
                let (w, h) = p.size();
                let ink = p.theme().foreground;
                let (size, gap) = (12.0, 2.0);
                let columns = ((w + gap) / (size + gap)) as u64;
                let rows = ((h + gap) / (size + gap)) as u64;
                for row in 0..rows {
                    for column in 0..columns {
                        // Each cell as strong as a number made from its place and the version.
                        let seed = (row * columns + column + 1) * (version * 2 + 1);
                        let mixed = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
                        let mixed = (mixed ^ (mixed >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
                        let level = (mixed >> 61) as f32 / 7.0;
                        let (x, y) = (column as f32 * (size + gap), row as f32 * (size + gap));
                        let cell = Rect::new(x, y, size, size);
                        p.rounded(cell, 2.0, ink.alpha(0.05 + 0.7 * level));
                    }
                }
            });
            if ui.button("Shuffle").icon(IconName::Refresh).outline().small().clicked() {
                self.cells += 1;
            }
        });
    }

    pub(super) fn explorer(&mut self, ui: &mut Ui<'_>) {
        block(ui, "Explorer", "ui.tree", |ui| {
            // A fixed height, which opening a folder does not change: it scrolls instead.
            ui.scroll().w_fill().h(196).children(|ui| {
                ui.tree(&mut self.folder).children(|tree| {
                    let src = tree.item(1, "src").icon(IconName::Folder).default_open(true);
                    src.children(|tree| {
                        tree.item(2, "main.rs").icon(IconName::File).show();
                        tree.item(3, "ui").icon(IconName::Folder).children(|tree| {
                            tree.item(4, "button.rs").icon(IconName::File).show();
                            tree.item(5, "table.rs").icon(IconName::File).show();
                        });
                    });
                    tree.item(6, "docs").icon(IconName::Folder).children(|tree| {
                        tree.item(7, "guide.md").icon(IconName::File).show();
                    });
                    tree.item(8, "Cargo.toml").icon(IconName::File).show();
                });
            });
        });
    }
}
