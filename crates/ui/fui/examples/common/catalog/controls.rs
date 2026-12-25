//! 按钮、切换、滑块、选择器与颜色选择等输入控件区块。

use super::support::*;
use super::*;

impl Catalog {
    pub(super) fn controls(&mut self, ui: &mut Ui<'_>) {
        row(ui, "ui.button", "Six variants, three sizes, icons", |ui| {
            ui.row().gap(8).children(|ui| {
                ui.button("Cancel");
                ui.button("Save").primary();
            });
        });
        row(ui, "ui.button", "Variants", |ui| {
            ui.column().gap(8).children(|ui| {
                ui.button("Primary").primary();
                ui.button("Default");
                ui.button("Outline").outline();
                ui.button("Ghost").ghost();
                ui.button("Delete").danger();
                ui.button("Link").link();
            });
        });
        row(ui, "ui.button", "Sizes", |ui| {
            ui.row().gap(8).children(|ui| {
                ui.button("Small").small();
                ui.button("Default");
                ui.button("Large").large();
            });
        });
        row(ui, "ui.button", "With an icon", |ui| {
            ui.row().gap(8).children(|ui| {
                ui.button("New").icon(IconName::Plus);
                ui.button("Next").icon_end(IconName::ChevronRight);
                // The text stays the accessible name; say it in a tooltip too.
                ui.button("Refresh").icon(IconName::Refresh).icon_only().tooltip("Refresh");
            });
        });
        row(ui, "ui.button", "Loading", |ui| {
            ui.row().gap(8).children(|ui| {
                ui.button("Saving").primary().loading(true);
                ui.button("Loading").outline().loading(true);
            });
        });
        row(ui, "ui.button", "Disabled", |ui| {
            ui.row().gap(8).children(|ui| {
                ui.button("Save").primary().disabled(true);
                ui.button("Cancel").disabled(true);
                ui.button("Delete").outline().disabled(true);
            });
        });
        row(ui, "ui.button", "Full width", |ui| {
            ui.button("Continue").primary().w_fill();
        });
        row(ui, "ui.toggle", "Stays pressed", |ui| {
            ui.toggle(&mut self.pressed[0], "Bold");
        });
        row(ui, "ui.toggle", "Outline", |ui| {
            ui.toggle(&mut self.pressed[1], "Pinned").outline();
        });
        row(ui, "ui.toggle", "With an icon", |ui| {
            ui.toggle(&mut self.pressed[2], "Starred").icon(IconName::Star);
        });
        row(ui, "ui.toggle", "Icon only", |ui| {
            // A tooltip names what the icon alone does not.
            ui.row().gap(4).children(|ui| {
                let [_, _, _, star, lock, hide, ..] = &mut self.pressed;
                ui.toggle(star, "Star").icon(IconName::Star).icon_only().tooltip("Star");
                ui.toggle(lock, "Lock").icon(IconName::Lock).icon_only().tooltip("Lock");
                ui.toggle(hide, "Hide").icon(IconName::EyeOff).icon_only().tooltip("Hide");
            });
        });
        row(ui, "ui.toggle", "Sizes", |ui| {
            ui.row().gap(8).children(|ui| {
                ui.toggle(&mut self.pressed[6], "Small").small();
                ui.toggle(&mut self.pressed[7], "Default");
                ui.toggle(&mut self.pressed[8], "Large").large();
            });
        });
        row(ui, "ui.toggle", "Disabled", |ui| {
            ui.toggle(&mut self.pressed[9], "Synced").disabled(true);
        });
        row(ui, "ui.toggle_group", "One of a few", |ui| {
            // Pressing the pressed one again leaves none.
            ui.toggle_group(&mut self.align).children(|group| {
                group.item(0, "Left");
                group.item(1, "Center");
                group.item(2, "Right");
            });
        });
        row(ui, "ui.toggle_group", "With icons", |ui| {
            ui.toggle_group(&mut self.layout).children(|group| {
                group.item(0, "List").icon(IconName::List);
                group.item(1, "Images").icon(IconName::Image);
                group.item(2, "Files").icon(IconName::File);
            });
        });
        row(ui, "ui.toggle_group", "Outline", |ui| {
            ui.toggle_group(&mut self.group_span).outline().children(|group| {
                group.item(0, "Day");
                group.item(1, "Week");
                group.item(2, "Month");
            });
        });
        row(ui, "ui.segmented", "Exactly one", |ui| {
            ui.segmented(&mut self.appearance).aria_label("Appearance").children(|group| {
                group.item(0, "Light");
                group.item(1, "Dark");
                group.item(2, "System");
            });
        });
        row(ui, "ui.segmented", "Icons, small", |ui| {
            ui.segmented(&mut self.browse).small().aria_label("View").children(|group| {
                group.item(0, "List").icon(IconName::List).icon_only().tooltip("List");
                group.item(1, "Images").icon(IconName::Image).icon_only().tooltip("Images");
                let files = group.item(2, "Files").icon(IconName::File).icon_only();
                files.tooltip("Files").badge(3);
            });
        });
        row(ui, "ui.multi_toggle_group", "Several at once", |ui| {
            ui.multi_toggle_group(&mut self.marks).children(|group| {
                group.item(0, "Star").icon(IconName::Star).icon_only().tooltip("Star");
                group.item(1, "Like").icon(IconName::Heart).icon_only().tooltip("Like");
                group.item(2, "Lock").icon(IconName::Lock).icon_only().tooltip("Lock");
            });
        });
        row(ui, "ui.toggle_group", "Sizes", |ui| {
            ui.column().gap(8).children(|ui| {
                ui.toggle_group(&mut self.scale).small().children(|group| {
                    group.item(0, "50%");
                    group.item(1, "100%");
                    group.item(2, "200%");
                });
                ui.toggle_group(&mut self.scale).large().children(|group| {
                    group.item(0, "50%");
                    group.item(1, "100%");
                    group.item(2, "200%");
                });
            });
        });
        row(ui, "ui.checkbox", "Checkbox, can be indeterminate", |ui| {
            ui.checkbox(&mut self.agree, "I have read and accept the terms");
        });
        row(ui, "ui.checkbox", "Indeterminate", |ui| {
            ui.column().gap(8).children(|ui| {
                // A parent box is indeterminate while only some of its children are on.
                let on = self.layers.iter().filter(|on| **on).count();
                let mut all = on == self.layers.len();
                let some = on > 0 && !all;
                let parent = ui.checkbox(&mut all, "All layers").indeterminate(some);
                if parent.changed() {
                    self.layers.fill(all);
                }
                // Under the parent's label: past its box and the gap.
                ui.column().gap(8).pl(24).children(|ui| {
                    ui.checkbox(&mut self.layers[0], "Background");
                    ui.checkbox(&mut self.layers[1], "Text");
                    ui.checkbox(&mut self.layers[2], "Notes");
                });
            });
        });
        row(ui, "ui.checkbox", "Disabled", |ui| {
            ui.column().gap(8).children(|ui| {
                ui.checkbox(&mut self.updates, "Checked").disabled(true);
                ui.checkbox(&mut self.beta, "Unchecked").disabled(true);
            });
        });
        row(ui, "ui.radio", "Radio", |ui| {
            ui.row().gap(16).children(|ui| {
                ui.radio(&mut self.plan, 0, "Free");
                ui.radio(&mut self.plan, 1, "Pro");
                ui.radio(&mut self.plan, 2, "Team");
            });
        });
        row(ui, "ui.radio", "Vertical group", |ui| {
            ui.column().gap(8).children(|ui| {
                ui.radio(&mut self.theme, 0, "System");
                ui.radio(&mut self.theme, 1, "Light");
                ui.radio(&mut self.theme, 2, "Dark");
            });
        });
        row(ui, "ui.radio_group", "Radio group", |ui| {
            ui.radio_group(&mut self.density).aria_label("Density").children(|group| {
                group.item(0, "Comfortable");
                group.item(1, "Compact");
            });
        });
        row(ui, "ui.radio_group", "Horizontal", |ui| {
            let group = ui.radio_group(&mut self.alignment).horizontal();
            group.aria_label("Alignment").children(|group| {
                group.item(0, "Left");
                group.item(1, "Center");
                group.item(2, "Right");
            });
        });
        row(ui, "ui.radio", "Disabled", |ui| {
            // Disabling a container disables everything in it.
            ui.row().gap(16).disabled(true).children(|ui| {
                ui.radio(&mut self.tier, 0, "Free");
                ui.radio(&mut self.tier, 1, "Pro");
                ui.radio(&mut self.tier, 2, "Team");
            });
        });
        row(ui, "ui.switch", "Switch", |ui| {
            ui.switch(&mut self.notify, "Notifications");
        });
        row(ui, "ui.switch", "Disabled", |ui| {
            ui.column().gap(8).children(|ui| {
                ui.switch(&mut self.sync, "On").disabled(true);
                ui.switch(&mut self.offline, "Off").disabled(true);
            });
        });
        row(ui, "ui.slider", "Slider", |ui| {
            ui.slider(&mut self.volume, 0.0..=100.0).step(1.0);
        });
        row(ui, "ui.slider", "Integer values", |ui| {
            // An integer slider stops at whole numbers.
            ui.slider(&mut self.rating, 0..=10);
        });
        row(ui, "ui.slider", "Fixed width", |ui| {
            ui.slider(&mut self.opacity, 0.0..=100.0).w(160);
        });
        row(ui, "ui.slider", "With the value shown", |ui| {
            ui.row().w_fill().gap(12).children(|ui| {
                ui.slider(&mut self.zoom, 0.0..=100.0).step(5.0);
                ui.text(format_args!("{}%", self.zoom)).mono().w(40);
            });
        });
        row(ui, "ui.slider", "Disabled", |ui| {
            ui.slider(&mut self.level, 0.0..=100.0).disabled(true);
        });
        row(ui, "ui.range_slider", "Two thumbs pick a range", |ui| {
            ui.range_slider(&mut self.price.0, &mut self.price.1, 0..=1000).step(50);
        });
        row(ui, "ui.range_slider", "With the range shown", |ui| {
            ui.column().w_fill().gap(4).children(|ui| {
                ui.range_slider(&mut self.hours.0, &mut self.hours.1, 0..=24);
                let (from, to) = self.hours;
                ui.text(format_args!("{from}:00 to {to}:00")).text_sm().muted();
            });
        });
        row(ui, "ui.range_slider", "Fixed width", |ui| {
            ui.range_slider(&mut self.band.0, &mut self.band.1, 0..=100).w(200);
        });
        row(ui, "ui.range_slider", "Disabled", |ui| {
            ui.range_slider(&mut self.span.0, &mut self.span.1, 0..=100).disabled(true);
        });
        row(
            ui,
            "ui.color_picker",
            "Color picker: a button that opens a panel",
            |ui| {
                ui.color_picker(&mut self.color);
            },
        );
        row(ui, "ui.color_picker", "With opacity", |ui| {
            ui.color_picker(&mut self.shade).alpha();
        });
        row(ui, "ui.color_picker", "Presets", |ui| {
            let presets = [
                Color::hex(0x18181b),
                Color::hex(0xdc2626),
                Color::hex(0xd97706),
                Color::hex(0x16a34a),
                Color::hex(0x2563eb),
                Color::hex(0x7c3aed),
            ];
            ui.color_picker(&mut self.tag).presets(&presets);
        });
        row(ui, "ui.color_picker", "Using the color", |ui| {
            ui.row().gap(12).children(|ui| {
                ui.color_picker(&mut self.color);
                ui.container(Style::default().w(96).h(32).rounded(6).bg(self.color));
            });
        });
    }
}
