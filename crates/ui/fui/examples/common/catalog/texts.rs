//! 文本与显示区块的全部目录行。

use super::support::*;
use super::*;

impl Catalog {
    pub(super) fn texts(&mut self, ui: &mut Ui<'_>) {
        group(ui, "Text and display");
        row(
            ui,
            "ui.text",
            "Body text: selectable, wraps, truncates",
            |ui| {
                ui.text("Body text, composited on the CPU; only what changed is repainted.")
                    .selectable();
            },
        );
        row(ui, "ui.text", "Sizes", |ui| {
            ui.column().gap(4).children(|ui| {
                ui.text("Small text").text_sm();
                ui.text("Body text");
                ui.text("Large text").text_size(20);
            });
        });
        row(ui, "ui.text", "Weight and style", |ui| {
            ui.row().gap(16).children(|ui| {
                ui.text("Bold").font_bold();
                ui.text("Italic").italic();
                ui.text("Monospace").mono();
            });
        });
        row(ui, "ui.text", "Color", |ui| {
            let t = ui.theme();
            ui.row().gap(16).children(|ui| {
                ui.text("Muted").muted();
                ui.text("Accent").text_color(t.accent);
                ui.text("Danger").text_color(t.danger);
            });
        });
        row(ui, "ui.text", "Wrap", |ui| {
            ui.column().w(240).p(8).bordered().rounded_md().children(|ui| {
                ui.text("Text wraps at the width of its container unless it is truncated.");
            });
        });
        row(ui, "ui.text", "Truncate", |ui| {
            ui.column().w(240).p(8).bordered().rounded_md().children(|ui| {
                ui.text("One line that ends with an ellipsis when it does not fit.").truncate();
            });
        });
        row(ui, "ui.text", "Alignment", |ui| {
            ui.column().w(240).p(8).gap(4).bordered().rounded_md().children(|ui| {
                ui.text("Start").w_fill();
                ui.text("Center").w_fill().text_align(Align::Center);
                ui.text("End").w_fill().text_align(Align::End);
            });
        });
        row(ui, "ui.text", "CJK text", |ui| {
            ui.column().gap(4).children(|ui| {
                ui.text("正文文字，CPU 合成，只重绘改变的部分。");
                ui.text("中文与 English 混排，标点「挤压」、（括号）与折行；一行放不下时自动换到下一行。");
            });
        });
        row(
            ui,
            "ui.rich_text",
            "Styled runs, links and tags in one paragraph",
            |ui| {
                ui.rich_text(|t| {
                    t.text("Runs in ");
                    t.bold("bold");
                    t.text(", ");
                    t.italic("italic");
                    t.text(" and ");
                    t.code("code");
                    t.text(", with a ");
                    t.link("link", 0);
                    t.text(" and a ");
                    t.tag("#tag", 1);
                    t.text(", wrap and select as one paragraph.");
                })
                .selectable();
            },
        );
        row(ui, "ui.heading", "Section heading", |ui| {
            ui.heading("Heading");
        });
        row(ui, "ui.heading", "Letter spacing", |ui| {
            ui.heading("PROJECT STATUS").letter_spacing(1);
        });
        row(ui, "ui.title", "Page title", |ui| {
            ui.title("Title");
        });
        row(ui, "ui.icon", "Built-in icons, in the text color", |ui| {
            ui.row().gap(12).children(|ui| {
                ui.icon(IconName::Folder);
                ui.icon(IconName::File);
                ui.icon(IconName::Check);
                ui.icon(IconName::Warning);
                ui.icon(IconName::Trash);
            });
        });
        row(ui, "ui.icon", "Sizes", |ui| {
            ui.row().gap(12).children(|ui| {
                ui.icon(IconName::Star).size(12);
                ui.icon(IconName::Star);
                ui.icon(IconName::Star).size(20);
                ui.icon(IconName::Star).size(24);
            });
        });
        row(ui, "ui.icon", "Color", |ui| {
            let t = ui.theme();
            ui.row().gap(12).children(|ui| {
                ui.icon(IconName::Success).text_color(t.success);
                ui.icon(IconName::Warning).text_color(t.warning);
                ui.icon(IconName::Error).text_color(t.danger);
                // Icons take the text color of their container.
                ui.row().gap(12).muted().children(|ui| {
                    ui.icon(IconName::Clock);
                    ui.icon(IconName::Lock);
                });
            });
        });
        row(ui, "ui.image", "Bitmap (RGBA or PNG)", |ui| {
            // Decode or build the bitmap once and keep it.
            let picture = self.picture.get_or_insert_with(picture::landscape);
            ui.image(picture).size(240, 160).alt("Hills at sunrise");
        });
        row(ui, "ui.image", "Sizes", |ui| {
            let picture = self.picture.get_or_insert_with(picture::landscape);
            ui.row().gap(12).items_end().children(|ui| {
                // The picture fills the size it is given: keep its proportions.
                ui.image(picture).size(150, 100);
                ui.image(picture).size(90, 60);
                ui.image(picture).size(48, 32);
            });
        });
        row(
            ui,
            "ui.avatar",
            "Avatar: a picture, or the initials of the name",
            |ui| {
                let picture = self.picture.get_or_insert_with(picture::landscape);
                ui.row().gap(12).children(|ui| {
                    ui.avatar("Ada Lovelace").image(picture);
                    ui.avatar("Grace Hopper");
                    let theme = ui.theme();
                    ui.avatar("Linus Torvalds")
                        .bg(theme.accent)
                        .text_color(theme.accent_foreground);
                    let blue = Color::hex(0x1d4ed8);
                    let violet = Color::hex(0x6d28d9);
                    ui.avatar("Alan Turing")
                        .bg_gradient(Gradient::linear(135.0, blue, violet))
                        .text_color(Color::hex(0xffffff));
                });
            },
        );
        row(ui, "ui.avatar", "Sizes", |ui| {
            ui.row().gap(12).children(|ui| {
                ui.avatar("Ada Lovelace").small();
                ui.avatar("Ada Lovelace");
                ui.avatar("Ada Lovelace").large();
                ui.avatar("Ada Lovelace").size(56);
            });
        });
        row(ui, "ui.avatar", "With a name", |ui| {
            ui.row().gap(10).children(|ui| {
                ui.avatar("Grace Hopper");
                ui.column().children(|ui| {
                    ui.text("Grace Hopper").font_medium();
                    ui.text("grace@example.com").text_sm().muted();
                });
            });
        });
        row(
            ui,
            "ui.avatar_group",
            "Avatar group: overlapping avatars",
            |ui| {
                let picture = self.picture.get_or_insert_with(picture::landscape);
                ui.avatar_group().children(|ui| {
                    ui.avatar("Ada Lovelace").image(picture);
                    ui.avatar("Grace Hopper");
                    ui.avatar("Alan Turing");
                });
            },
        );
        row(ui, "ui.avatar_group", "Counting the rest", |ui| {
            let people = [
                "Ada Lovelace",
                "Grace Hopper",
                "Alan Turing",
                "Edsger Dijkstra",
                "Barbara Liskov",
            ];
            // Three are shown; the other two become "+2".
            ui.avatar_group().max(3).children(|ui| {
                for name in people {
                    ui.avatar(name);
                }
            });
        });
        row(ui, "ui.badge", "Badge, five tones", |ui| {
            ui.row().gap(6).children(|ui| {
                ui.badge("Default");
                ui.badge("Primary").primary();
                ui.badge("Success").success();
                ui.badge("Warning").warning();
                ui.badge("Danger").danger();
            });
        });
        row(ui, "ui.badge", "With an icon", |ui| {
            ui.row().gap(6).children(|ui| {
                ui.badge("Starred").icon(IconName::Star);
                ui.badge("Passed").success().icon(IconName::Check);
                ui.badge("Conflict").danger().icon(IconName::Warning);
            });
        });
        row(ui, "ui.badge", "Closable", |ui| {
            ui.row().gap(6).children(|ui| {
                self.tags.retain(|tag| !ui.badge(tag).closable().closed());
                if self.tags.is_empty() && ui.button("Show again").clicked() {
                    self.tags = TAGS.to_vec();
                }
            });
        });
        row(ui, "ui.alert", "Alert", |ui| {
            ui.alert("Renamed 12 files. You can undo this.").success();
        });
        row(ui, "ui.alert", "Closable", |ui| {
            if self.alert_open {
                self.alert_open = !ui.alert("The upload finished.").success().closable().closed();
            } else {
                self.alert_open = ui.button("Show again").clicked();
            }
        });
        row(ui, "ui.alert", "Tones", |ui| {
            ui.column().w_fill().gap(8).children(|ui| {
                ui.alert("Indexing runs in the background.");
                ui.alert("A new version is ready to install.").primary();
                ui.alert("All changes are saved.").success();
                ui.alert("The disk is almost full.").warning();
                ui.alert("The file could not be saved.").danger();
            });
        });
        row(ui, "ui.alert", "With a title", |ui| {
            ui.alert("Check your connection and try again.").title("Upload failed").danger();
        });
        row(ui, "ui.alert", "Custom icon", |ui| {
            ui.alert("Starred files stay at the top of the list.").icon(IconName::Star);
        });
        row(ui, "ui.kbd", "Keyboard shortcut", |ui| {
            ui.row().gap(6).children(|ui| {
                ui.kbd(Shortcut::command('k'));
                ui.kbd(Shortcut::command('s'));
            });
        });
        row(ui, "ui.kbd", "Modifiers", |ui| {
            ui.row().gap(6).children(|ui| {
                ui.kbd(Shortcut::command('z').shift());
                ui.kbd(Shortcut::command('n').alt());
            });
        });
        row(ui, "ui.kbd", "Any text", |ui| {
            ui.row().gap(6).children(|ui| {
                ui.kbd("Esc");
                ui.kbd("Tab");
                ui.kbd("?");
            });
        });
        row(ui, "ui.kbd", "In a sentence", |ui| {
            ui.row().gap(6).text_sm().muted().children(|ui| {
                ui.text("Search with");
                ui.kbd(Shortcut::command('k'));
            });
        });
        row(
            ui,
            "ui.skeleton",
            "Skeleton: stands in for content still loading",
            |ui| {
                ui.column().w(260).gap(8).children(|ui| {
                    ui.skeleton();
                    ui.skeleton().w(200);
                });
            },
        );
        row(ui, "ui.skeleton", "Shapes", |ui| {
            // A picture, a name and a line under it.
            ui.row().gap(12).children(|ui| {
                ui.skeleton().w(40).h(40).rounded_full();
                ui.column().gap(8).children(|ui| {
                    ui.skeleton().w(180);
                    ui.skeleton().w(120).h(12);
                });
            });
        });
        row(ui, "ui.skeleton", "A card", |ui| {
            ui.card().w(260).children(|ui| {
                ui.skeleton().h(96);
                ui.skeleton().w(160);
                ui.skeleton().w(100).h(12);
            });
        });
        row(ui, "ui.spinner", "Loading", |ui| {
            ui.row().gap(8).children(|ui| {
                ui.spinner();
                ui.text("Loading…").muted();
            });
        });
        row(ui, "ui.spinner", "Sizes", |ui| {
            ui.row().gap(12).children(|ui| {
                ui.spinner().size(12);
                ui.spinner();
                ui.spinner().size(24);
            });
        });
        row(ui, "ui.progress", "Progress bar", |ui| {
            ui.progress(0.62);
        });
        row(ui, "ui.progress", "Fixed width", |ui| {
            ui.progress(0.3).w(160);
        });
        row(ui, "ui.progress", "Of unknown length", |ui| {
            ui.progress(None);
        });
        row(ui, "ui.progress", "With a label", |ui| {
            ui.row().w_fill().gap(12).children(|ui| {
                ui.progress(0.62);
                ui.text("62%").text_sm().muted();
            });
        });
        row(ui, "ui.empty", "Empty state", |ui| {
            ui.empty("No files yet")
                .icon(IconName::Folder)
                .description("Drop files on the window.");
        });
        row(ui, "ui.empty", "Title only", |ui| {
            ui.empty("No results");
        });
        row(ui, "ui.empty", "With an action", |ui| {
            ui.empty("No projects")
                .description("Create one to get started.")
                .children(|ui| {
                    ui.button("New project").primary();
                });
        });
    }
}
