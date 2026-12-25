//! 布局、分隔、定位与尺寸区块。

use super::support::*;
use super::*;

impl Catalog {
    pub(super) fn layout(&mut self, ui: &mut Ui<'_>) {
        group(ui, "Layout");
        row(ui, "ui.row", "Horizontal", |ui| {
            ui.row().gap(8).children(|ui| {
                ui.button("Cancel");
                ui.button("Save").primary();
            });
        });
        row(ui, "ui.row", "Cross-axis alignment", |ui| {
            // Rows center their children; `items_start` and `items_end` move them.
            ui.row().gap(8).items_end().children(|ui| {
                ui.button("Large").large();
                ui.button("Default");
                ui.button("Small").small();
            });
        });
        row(ui, "ui.row", "Space between", |ui| {
            ui.row().w_fill().justify_between().children(|ui| {
                ui.text("3 files selected").muted();
                ui.button("Clear").small();
            });
        });
        row(ui, "ui.row", "Centered and at the end", |ui| {
            ui.column().w_fill().p(8).gap(8).bordered().rounded_md().children(|ui| {
                ui.row().w_fill().justify_center().children(|ui| {
                    ui.button("Centered").outline();
                });
                ui.row().w_fill().gap(8).justify_end().children(|ui| {
                    ui.button("Cancel");
                    ui.button("Save").primary();
                });
            });
        });
        row(ui, "ui.column", "Vertical", |ui| {
            ui.column().gap(4).children(|ui| {
                ui.text("Documents").font_bold();
                ui.text("128 items").text_sm().muted();
            });
        });
        row(ui, "ui.column", "Centered children", |ui| {
            ui.column().w_fill().gap(4).items_center().children(|ui| {
                ui.icon(IconName::Folder).size(24);
                ui.text("Documents").font_bold();
                ui.text("128 items").text_sm().muted();
            });
        });
        row(ui, "ui.flow", "Wraps when a line is full", |ui| {
            ui.flow().gap(6).children(|ui| {
                for i in 1..=14 {
                    ui.badge(format_args!("Tag {i}"));
                }
            });
        });
        row(ui, "ui.flow", "Separate gaps", |ui| {
            ui.flow().gap_x(6).gap_y(12).children(|ui| {
                for i in 1..=14 {
                    ui.badge(format_args!("Tag {i}"));
                }
            });
        });
        row(ui, "ui.grid", "Columns from a minimum column width", |ui| {
            ui.grid(100).gap(8).children(|ui| {
                for name in [
                    "Network", "Display", "Sound", "Battery", "Keyboard", "Mouse",
                ] {
                    ui.button(name).outline().w_fill();
                }
            });
        });
        row(
            ui,
            "ui.stack",
            "Stack: each child aligns on its own",
            |ui| {
                let t = ui.theme();
                ui.stack().children(|ui| {
                    ui.row().size(40, 40).center().bg_muted().rounded_full().children(|ui| {
                        ui.icon(IconName::User).size(18);
                    });
                    // The status dot sits in the bottom right corner.
                    ui.row()
                        .size(12, 12)
                        .bg(t.foreground)
                        .border(2, t.background)
                        .rounded_full()
                        .self_end()
                        .justify_self_end();
                });
            },
        );
        row(
            ui,
            "absolute (any widget)",
            "Absolute: out of the flow, placed by its distances from the edges",
            |ui| {
                let t = ui.theme();
                ui.row().size(40, 40).center().bg_muted().rounded_full().children(|ui| {
                    ui.icon(IconName::User).size(18);
                    ui.row()
                        .size(12, 12)
                        .bg(t.foreground)
                        .border(2, t.background)
                        .rounded_full()
                        .absolute()
                        .right(-2)
                        .bottom(-2);
                });
            },
        );
        row(
            ui,
            "ui.row",
            "Text of different sizes on one baseline",
            |ui| {
                ui.row().gap(6).items_baseline().children(|ui| {
                    ui.title("1,284");
                    ui.text("files").muted();
                });
            },
        );
        row(ui, "ui.row", "Self alignment, even spacing", |ui| {
            ui.column().w_fill().p(12).gap(12).bordered().rounded_md().children(|ui| {
                ui.row().w_fill().justify_evenly().muted().children(|ui| {
                    ui.text("Overview");
                    ui.text("Files");
                    ui.text("Settings");
                });
                ui.separator();
                ui.button("Done").outline().small().self_end();
            });
        });
        row(
            ui,
            "ui.grid_cols · .col_span",
            "Fixed-column grid and column spans",
            |ui| {
                ui.grid_cols(4).gap(8).children(|ui| {
                    ui.button("Span 2").outline().w_fill().col_span(2);
                    ui.button("One").outline().w_fill();
                    ui.button("One").outline().w_fill();
                    ui.button("One").outline().w_fill();
                    ui.button("Span 3").outline().w_fill().col_span(3);
                });
            },
        );
        row(ui, "ui.row", "Who gives way when space runs out", |ui| {
            ui.row().w(260).px(12).py(8).gap(8).bordered().rounded_md().children(|ui| {
                ui.icon(IconName::File);
                // The file name stays whole; the path truncates first.
                ui.text("notes-2026.md").truncate().layout_priority(1.0);
                ui.text("~/Documents/work/archive/2026").text_sm().truncate().muted();
            });
        });
        row(
            ui,
            "ui.available_width",
            "Layout chosen by the container's width",
            |ui| {
                // Side by side when there is room, otherwise one above the other.
                let wide = ui.available_width() >= 300.0;
                let panel = if wide { ui.row() } else { ui.column() };
                panel.w_fill().gap(8).children(|ui| {
                    ui.text_input(&mut self.query).icon(IconName::Search);
                    ui.button("Search").primary();
                });
            },
        );
        row(ui, "ui.container", "A box with any style", |ui| {
            let t = ui.theme();
            let style = Style::column()
                .w_fill()
                .p(14)
                .gap(2)
                .rounded(12)
                .border(1, t.accent)
                .bg(t.surface)
                .box_shadow(BoxShadow::new(12, t.shadow).offset(6, 2).spread(-2));
            ui.container(style).children(|ui| {
                ui.text("Custom styled container").font_bold();
                ui.text("p(14) · rounded(12) · border · box_shadow").text_sm().muted();
            });
        });
        row(
            ui,
            "ui.container",
            "Gradients, some corners and dashed borders",
            |ui| {
                let t = ui.theme();
                let padded = Style::row().p(12);
                ui.row().gap(16).children(|ui| {
                    let fade = Gradient::linear(90.0, t.accent, t.accent.alpha(0.0));
                    ui.container(padded).rounded_md().bg_gradient(fade).children(|ui| {
                        ui.text("Gradient").text_color(t.accent_foreground);
                    });
                    ui.container(padded).bg_muted().rounded_t_lg().children(|ui| {
                        ui.text("Top corners");
                    });
                    ui.container(padded)
                        .rounded_md()
                        .border(1, t.border_strong)
                        .border_dashed()
                        .children(|ui| {
                            ui.text("Dashed");
                        });
                });
            },
        );
        row(ui, "ui.container", "Theme shorthands", |ui| {
            let padded = Style::row().p(12);
            ui.row().p(16).gap(16).children(|ui| {
                ui.container(padded).bordered().rounded_md().children(|ui| {
                    ui.text("Bordered");
                });
                ui.container(padded).bg_muted().rounded_md().children(|ui| {
                    ui.text("Muted");
                });
                ui.container(padded).bg_surface().rounded_md().shadow_md().children(|ui| {
                    ui.text("Shadow");
                });
            });
        });
        row(
            ui,
            "ui.container",
            "Aspect ratio: height follows width",
            |ui| {
                // The same width at three ratios: only the height differs.
                let muted = ui.theme().muted;
                ui.row().gap(16).items_end().children(|ui| {
                    for (label, ratio) in
                        [("16 : 9", 16.0 / 9.0), ("4 : 3", 4.0 / 3.0), ("1 : 1", 1.0)]
                    {
                        ui.column().gap(6).items_center().children(|ui| {
                            ui.row()
                                .w(112)
                                .aspect_ratio(ratio)
                                .rounded_md()
                                .bg(muted)
                                .children(|_| {});
                            ui.text(label).text_sm().muted();
                        });
                    }
                });
            },
        );
        row(ui, "ui.card", "Card", |ui| {
            ui.card().children(|ui| {
                ui.heading("Card");
                ui.text("A group with a border and padding.").text_sm().muted();
            });
        });
        row(ui, "ui.resizable", "Split panes: drag the divider", |ui| {
            ui.column().h(96).bordered().rounded_md().children(|ui| {
                ui.resizable(&mut self.sidebar)
                    .min(80)
                    .max(280)
                    .first(|ui| {
                        ui.column().p(10).children(|ui| {
                            ui.text("Folders");
                        });
                    })
                    .second(|ui| {
                        ui.column().p(10).children(|ui| {
                            ui.text("The second pane takes the remaining width.");
                        });
                    });
            });
        });
        row(ui, "ui.resizable", "Vertical", |ui| {
            ui.column().w_fill().h(120).bordered().rounded_md().children(|ui| {
                ui.resizable(&mut self.split)
                    .vertical()
                    .min(32)
                    .first(|ui| {
                        ui.column().p(10).children(|ui| {
                            ui.text("Editor");
                        });
                    })
                    .second(|ui| {
                        ui.column().p(10).children(|ui| {
                            ui.text("Output");
                        });
                    });
            });
        });
        row(ui, "ui.scroll", "Scroll area (horizontal here)", |ui| {
            ui.scroll().flex_row().w_fill().gap(8).py(4).children(|ui| {
                for i in 0..20 {
                    ui.button(format_args!("Item {i}")).small();
                }
            });
        });
        row(ui, "ui.scroll", "Vertical", |ui| {
            ui.scroll().w_fill().h(96).p(8).gap(4).bordered().rounded_md().children(|ui| {
                for i in 1..=20 {
                    ui.text(format_args!("Line {i}")).text_sm();
                }
            });
        });
        row(ui, "ui.overlay", "A layer above other content", |ui| {
            let toggle = ui.button("Show overlay").outline().response();
            if toggle.clicked() {
                self.overlay = !self.overlay;
            }
            // Fades in and out: the layer is declared for as long as any of it shows.
            let shown = ui.animate("overlay", if self.overlay { 1.0 } else { 0.0 });
            if shown > 0.0 {
                ui.overlay(Place::Below(toggle.rect()))
                    .p(10)
                    .bg_surface()
                    .bordered()
                    .rounded_md()
                    .opacity(shown)
                    .offset(0, (shown - 1.0) * 4.0)
                    .children(|ui| {
                        ui.text("Overlay: takes no space, is not clipped").text_sm();
                    });
            }
        });
        row(
            ui,
            "ui.floating_panel",
            "Moved by its title bar, resized by its edges",
            |ui| {
                if ui.button("Show panel").outline().clicked() {
                    self.panel.get_or_insert(((48.0, 96.0), (280.0, 160.0)));
                }
                if let Some((at, size)) = &mut self.panel {
                    let panel = ui.floating_panel(at).title("Layers").closable().resizable(size);
                    let ((), response) = panel.children_with_response(|ui| {
                        for layer in ["Background", "Outline", "Guides"] {
                            ui.text(layer).text_sm();
                        }
                    });
                    if response.closed() {
                        self.panel = None;
                    }
                }
            },
        );
        row(ui, "ui.separator", "Separator", |ui| {
            ui.column().w_fill().gap(6).children(|ui| {
                ui.text("Above").text_sm();
                ui.separator();
                ui.text("Below").text_sm();
            });
        });
        row(
            ui,
            "ui.vertical_separator",
            "Between groups of buttons",
            |ui| {
                ui.row().h(32).gap(8).children(|ui| {
                    ui.button("Undo");
                    ui.button("Redo");
                    ui.vertical_separator();
                    ui.button("Find");
                });
            },
        );
        row(ui, "ui.spacer", "Fills the remaining space", |ui| {
            ui.row().w_fill().children(|ui| {
                ui.text("3 files selected").muted();
                ui.spacer();
                ui.button("Clear").small();
            });
        });
    }
}
