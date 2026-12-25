//! 数字输入、文本输入、开关、选择与折叠等字段控件区块。

use super::support::*;
use super::*;

impl Catalog {
    pub(super) fn fields(&mut self, ui: &mut Ui<'_>) {
        row(
            ui,
            "ui.number_input",
            "Number input, steps by its type",
            |ui| {
                ui.number_input(&mut self.seats, 1..=99).w(120);
            },
        );
        row(ui, "ui.number_input", "Step", |ui| {
            ui.number_input(&mut self.percent, 10..=400).step(10).w(120);
        });
        row(ui, "ui.number_input", "Decimals", |ui| {
            ui.number_input(&mut self.rate, 0.0..=10.0).step(0.25).decimals(2).w(120);
        });
        row(ui, "ui.number_input", "Where the buttons sit", |ui| {
            ui.column().gap(8).children(|ui| {
                ui.number_input(&mut self.count, 1..=9).w(64);
                ui.number_input(&mut self.count, 1..=9).w(64).steppers_start();
                ui.number_input(&mut self.count, 1..=9).w(64).steppers_around();
            });
        });
        row(ui, "ui.number_input", "Sizes", |ui| {
            ui.column().gap(8).children(|ui| {
                ui.number_input(&mut self.count, 1..=9).small().w(48);
                ui.number_input(&mut self.count, 1..=9).w(48);
                ui.number_input(&mut self.count, 1..=9).large().w(48);
            });
        });
        row(ui, "ui.number_input", "Disabled", |ui| {
            ui.number_input(&mut self.limit, 1..=99).w(120).disabled(true);
        });
        row(
            ui,
            "ui.text_input",
            "Single line, with icon, password and multiline",
            |ui| {
                ui.text_input(&mut self.name);
            },
        );
        row(ui, "ui.text_input", "Placeholder", |ui| {
            ui.text_input(&mut self.project).placeholder("Project name");
        });
        row(ui, "ui.text_input", "With an icon", |ui| {
            ui.column().w_fill().gap(8).children(|ui| {
                ui.text_input(&mut self.search).placeholder("Search").icon(IconName::Search);
                ui.text_input(&mut self.link)
                    .placeholder("example.com")
                    .icon_end(IconName::ExternalLink);
            });
        });
        row(ui, "ui.text_input", "Clearable", |ui| {
            // The clear button shows while there is text.
            ui.text_input(&mut self.filter).placeholder("Filter").clearable();
        });
        row(ui, "ui.text_input", "Password", |ui| {
            ui.column().w_fill().gap(8).children(|ui| {
                ui.text_input(&mut self.secret).placeholder("Password").password();
                // With a button that shows what was typed.
                ui.text_input(&mut self.secret).placeholder("Password").password().revealable();
            });
        });
        row(ui, "ui.text_input", "Multiline", |ui| {
            ui.text_input(&mut self.note).placeholder("Enter adds a line").multiline(3);
        });
        row(ui, "ui.text_input", "Read-only", |ui| {
            // The text can be selected and copied, not edited.
            ui.text_input(&mut self.fixed).read_only();
        });
        row(ui, "ui.text_input", "Maximum length", |ui| {
            ui.text_input(&mut self.code).placeholder("Up to 6 characters").max_length(6);
        });
        row(ui, "ui.text_input", "Sizes", |ui| {
            ui.column().w_fill().gap(8).children(|ui| {
                ui.text_input(&mut self.sized).placeholder("Small").small();
                ui.text_input(&mut self.sized).placeholder("Default");
                ui.text_input(&mut self.sized).placeholder("Large").large();
            });
        });
        row(ui, "ui.text_input", "Fixed width", |ui| {
            ui.text_input(&mut self.short).placeholder("160 wide").w(160);
        });
        row(ui, "ui.text_input", "Disabled", |ui| {
            ui.text_input(&mut self.locked).disabled(true);
        });
        row(
            ui,
            "ui.textarea",
            "Text area: several lines of text",
            |ui| {
                ui.textarea(&mut self.note).placeholder("Enter adds a line");
            },
        );
        row(ui, "ui.textarea", "Rows", |ui| {
            ui.textarea(&mut self.long_note).placeholder("Six rows").multiline(6);
        });
        row(ui, "ui.textarea", "In a field", |ui| {
            ui.field("Message").description("Up to 200 characters.").children(|ui| {
                ui.textarea(&mut self.message).max_length(200);
            });
        });
        row(ui, "ui.select", "Select", |ui| {
            let fruits = [(0, "Apple"), (1, "Banana"), (2, "Orange")];
            ui.select(&mut self.fruit, &fruits).w(160);
        });
        row(ui, "ui.select", "Sizes", |ui| {
            let units = [(0, "Pixels"), (1, "Points"), (2, "Percent")];
            ui.row().gap(8).children(|ui| {
                ui.select(&mut self.unit, &units).small();
                ui.select(&mut self.unit, &units);
                ui.select(&mut self.unit, &units).large();
            });
        });
        row(ui, "ui.select", "Full width", |ui| {
            // Without a width, a select is as wide as its longest option.
            let formats = [(0, "PNG"), (1, "JPEG"), (2, "PDF")];
            ui.select(&mut self.format, &formats).w_fill();
        });
        row(ui, "ui.select", "Disabled", |ui| {
            let modes = [(0, "Automatic"), (1, "Manual")];
            ui.select(&mut self.mode, &modes).disabled(true);
        });
        row(ui, "ui.combobox", "Type to filter", |ui| {
            let cities = [
                ("bj", "Beijing"),
                ("sh", "Shanghai"),
                ("gz", "Guangzhou"),
                ("sz", "Shenzhen"),
                ("hz", "Hangzhou"),
            ];
            ui.combobox(&mut self.city, &cities).placeholder("Select a city").w(200);
        });
        row(ui, "ui.multi_combobox", "Several options", |ui| {
            let cities = [
                ("bj", "Beijing"),
                ("sh", "Shanghai"),
                ("gz", "Guangzhou"),
                ("sz", "Shenzhen"),
                ("hz", "Hangzhou"),
            ];
            ui.multi_combobox(&mut self.stops, &cities).placeholder("Add cities").w(280);
        });
        row(ui, "ui.multi_combobox", "Creating options", |ui| {
            ui.multi_combobox(&mut self.label_values, &self.labels)
                .placeholder("Add labels")
                .creatable(&mut self.new_label)
                .w(280);
            if let Some(label) = self.new_label.take() {
                self.labels.push((label.to_lowercase(), label.clone()));
                self.label_values.push(label.to_lowercase());
            }
        });
        row(ui, "ui.combobox", "Sizes", |ui| {
            let cities = [("bj", "Beijing"), ("sh", "Shanghai"), ("gz", "Guangzhou")];
            ui.row().gap(8).children(|ui| {
                ui.combobox(&mut self.origin, &cities).placeholder("Small").small();
                ui.combobox(&mut self.origin, &cities).placeholder("Default");
                ui.combobox(&mut self.origin, &cities).placeholder("Large").large();
            });
        });
        row(ui, "ui.combobox", "Full width", |ui| {
            let cities = [("bj", "Beijing"), ("sh", "Shanghai"), ("gz", "Guangzhou")];
            ui.combobox(&mut self.town, &cities).w_fill();
        });
        row(ui, "ui.combobox", "Disabled", |ui| {
            let cities = [("bj", "Beijing"), ("sh", "Shanghai"), ("gz", "Guangzhou")];
            ui.combobox(&mut self.region, &cities).disabled(true);
        });
        row(ui, "ui.date_picker", "Date picker", |ui| {
            ui.date_picker(&mut self.due).placeholder("Pick a date");
        });
        row(ui, "ui.date_picker", "Earliest and latest day", |ui| {
            let today = Date::new(2026, 3, 9).expect("a real date");
            // Days outside the next two weeks cannot be chosen.
            ui.date_picker(&mut self.start).min(today).max(today.add_days(14));
        });
        row(ui, "ui.date_picker", "Full width", |ui| {
            ui.date_picker(&mut self.end).w_fill();
        });
        row(ui, "ui.date_picker", "Disabled", |ui| {
            ui.date_picker(&mut self.expiry).disabled(true);
        });
        row(ui, "ui.calendar", "Calendar", |ui| {
            ui.calendar(&mut self.day);
        });
        row(ui, "ui.calendar", "Earliest and latest day", |ui| {
            let today = Date::new(2026, 3, 9).expect("a real date");
            // Days outside the next two weeks are dimmed and cannot be chosen.
            ui.calendar(&mut self.visit).min(today).max(today.add_days(14));
        });
        row(ui, "ui.calendar_range", "Range of days", |ui| {
            // The first click chooses one end, the second the other.
            ui.calendar_range(&mut self.stay);
        });
        row(ui, "ui.date_range_picker", "Range of days", |ui| {
            ui.date_range_picker(&mut self.period);
        });
        row(ui, "ui.time_input", "Time input", |ui| {
            ui.time_input(&mut self.alarm);
        });
        row(ui, "ui.time_input", "Earliest and latest time", |ui| {
            // Times outside working hours become the nearest one inside.
            ui.time_input(&mut self.shift)
                .min(Time::new(9, 0).expect("a real time"))
                .max(Time::new(17, 0).expect("a real time"));
        });
        row(ui, "ui.time_input", "Disabled", |ui| {
            ui.time_input(&mut self.frozen).disabled(true);
        });
        row(ui, "ui.tabs", "Tabs, two styles", |ui| {
            let tabs = [(0, "Overview"), (1, "Settings"), (2, "About")];
            ui.tabs(&mut self.tab, &tabs);
        });
        row(ui, "ui.tabs", "Line style", |ui| {
            let tabs = [(0, "Overview"), (1, "Settings"), (2, "About")];
            ui.tabs(&mut self.view, &tabs).line();
        });
        row(ui, "ui.tabs", "With the page below", |ui| {
            let tabs = [(0, "Overview"), (1, "Settings")];
            ui.column().w_fill().gap(12).children(|ui| {
                ui.tabs(&mut self.pane, &tabs).line();
                match self.pane {
                    0 => ui.text("The overview page.").muted(),
                    _ => ui.text("The settings page.").muted(),
                };
            });
        });
        row(ui, "ui.tabs", "Disabled", |ui| {
            let tabs = [(0, "Day"), (1, "Week"), (2, "Month")];
            ui.tabs(&mut self.step, &tabs).disabled(true);
        });
        row(ui, "ui.sidebar_item", "Sidebar navigation item", |ui| {
            ui.column().w(200).p(8).gap(2).bordered().rounded_md().children(|ui| {
                ui.sidebar_label("Mail");
                ui.sidebar_item(&mut self.page, 0, "Inbox").icon(IconName::Mail);
                ui.sidebar_item(&mut self.page, 1, "Archive").icon(IconName::Folder);
                ui.sidebar_item(&mut self.page, 2, "Settings").icon(IconName::Settings);
            });
        });
        row(ui, "ui.sidebar_item", "With a badge", |ui| {
            ui.column().w(200).p(8).gap(2).bordered().rounded_md().children(|ui| {
                ui.sidebar_item(&mut self.section, 0, "Inbox").icon(IconName::Mail).badge(12);
                ui.sidebar_item(&mut self.section, 1, "Updates")
                    .icon(IconName::Bell)
                    .badge("New");
            });
        });
        row(ui, "ui.sidebar_item", "Disabled", |ui| {
            ui.column().w(200).p(8).gap(2).bordered().rounded_md().children(|ui| {
                ui.sidebar_item(&mut self.area, 0, "Files").icon(IconName::Folder);
                ui.sidebar_item(&mut self.area, 1, "Trash").icon(IconName::Trash).disabled(true);
            });
        });
        row(ui, "ui.collapsible", "Collapsible group", |ui| {
            ui.collapsible("Advanced options").default_open(true).children(|ui| {
                ui.text("The content is not built while collapsed.").text_sm().muted();
            });
        });
        row(ui, "ui.collapsible", "Closed until clicked", |ui| {
            ui.collapsible("Details").children(|ui| {
                ui.text("Shown after a click on the title.").text_sm().muted();
            });
        });
        row(ui, "ui.accordion", "One section open at a time", |ui| {
            ui.column().w(320).children(|ui| {
                ui.accordion().default_open(0).children(|a| {
                    a.item("Is it free?").children(|ui| {
                        ui.text("Yes, under the Apache 2.0 license.").muted();
                    });
                    a.item("Does it need a GPU?").children(|ui| {
                        ui.text("No. Everything is drawn on the CPU.").muted();
                    });
                    a.item("Which platforms?").children(|ui| {
                        ui.text("macOS, Windows and Linux.").muted();
                    });
                });
            });
        });
        row(ui, "ui.accordion", "Several open at once", |ui| {
            ui.column().w(320).children(|ui| {
                ui.accordion().multiple().default_open(1).children(|a| {
                    a.item("Appearance").children(|ui| {
                        ui.text("Follows the system.").muted();
                    });
                    a.item("Language").children(|ui| {
                        ui.text("English").muted();
                    });
                });
            });
        });
    }
}
