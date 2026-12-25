//! 缩放子树与等效显示缩放的逐像素对比。

use super::*;

#[test]
fn scaled_widgets_match_equivalent_display_scale_pixel_for_pixel() {
    const WIDGETS: &[&str] = &[
        "button",
        "text",
        "wrap",
        "checkbox",
        "switch",
        "radio",
        "slider",
        "text_input",
        "tabs",
        "select",
        "combobox",
        "multi_combobox",
        "progress",
        "badge",
        "collapsible",
        "number_input",
        "icon",
        "segmented",
        "card",
        "list",
        "table",
        "tree",
        "scroll",
        "resizable",
        "reorderable",
        "custom_area",
    ];

    struct Showcase {
        widget: &'static str,
        zoom: f32,
        on: bool,
        tab: u32,
        plan: u32,
        fruit: u8,
        fruits: Vec<u8>,
        value: f32,
        amount: f64,
        name: String,
        open: bool,
        mode: u32,
        picked: Option<u32>,
        split: f32,
        order: Vec<&'static str>,
    }

    impl Showcase {
        fn new(widget: &'static str, zoom: f32) -> Self {
            Self {
                widget,
                zoom,
                on: true,
                tab: 1,
                plan: 1,
                fruit: 2,
                fruits: vec![1, 3],
                value: 0.5,
                amount: 3.0,
                name: String::from("abc"),
                open: true,
                mode: 1,
                picked: Some(1),
                split: 70.0,
                order: vec!["Alpha", "Beta"],
            }
        }
    }

    impl App for Showcase {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().fill().scale(self.zoom).children(|ui| {
                ui.column().w(180).p(8).gap(6).children(|ui| match self.widget {
                    "button" => {
                        ui.button("Run");
                    }
                    "text" => {
                        ui.text("Hello world");
                    }
                    "wrap" => {
                        ui.text("One two three four five six seven eight nine ten eleven twelve");
                    }
                    "checkbox" => {
                        ui.checkbox(&mut self.on, "Guides");
                    }
                    "switch" => {
                        ui.switch(&mut self.on, "Sync");
                    }
                    "radio" => {
                        ui.radio(&mut self.plan, 0, "Apple");
                        ui.radio(&mut self.plan, 1, "Pear");
                    }
                    "slider" => {
                        ui.slider(&mut self.value, 0.0..=1.0);
                    }
                    "text_input" => {
                        ui.text_input(&mut self.name);
                    }
                    "tabs" => {
                        ui.tabs(&mut self.tab, &[(0, "One"), (1, "Two"), (2, "Three")]);
                    }
                    "select" => {
                        ui.select(&mut self.fruit, &FRUITS);
                    }
                    "combobox" => {
                        ui.combobox(&mut self.fruit, &FRUITS).placeholder("Pick");
                    }
                    "multi_combobox" => {
                        ui.multi_combobox(&mut self.fruits, &FRUITS);
                    }
                    "progress" => {
                        ui.progress(0.5);
                    }
                    "badge" => {
                        ui.badge("New");
                    }
                    "collapsible" => {
                        ui.collapsible("More").open(&mut self.open).children(|ui| {
                            ui.text("Body");
                        });
                    }
                    "number_input" => {
                        ui.number_input(&mut self.amount, 0.0..=10.0);
                    }
                    "icon" => {
                        ui.icon(IconName::Folder);
                    }
                    "segmented" => {
                        ui.segmented(&mut self.mode).children(|group| {
                            group.item(0, "Off");
                            group.item(1, "On");
                        });
                    }
                    "card" => {
                        ui.card().children(|ui| {
                            ui.text("Card");
                        });
                    }
                    "list" => {
                        ui.list(100).row_height(20.0).h(100).show(|ui, row| {
                            ui.text(format_args!("Row {row}"));
                        });
                    }
                    "table" => {
                        let columns = [TableColumn::new("Name"), TableColumn::new("Size").w(60)];
                        ui.table(&columns, 100).row_height(20.0).h(100).show(|row, i| {
                            row.text(format_args!("Item {i}"));
                            row.text(i);
                        });
                    }
                    "tree" => {
                        ui.tree(&mut self.picked).children(|tree| {
                            tree.item(0u32, "src").default_open(true).children(|tree| {
                                tree.item(1u32, "main.rs").show();
                            });
                            tree.item(2u32, "README").show();
                        });
                    }
                    "scroll" => {
                        ui.scroll().h(60).children(|ui| {
                            for i in 0..10 {
                                ui.text(format_args!("Line {i}"));
                            }
                        });
                    }
                    "resizable" => {
                        ui.row().w(160).h(60).children(|ui| {
                            ui.resizable(&mut self.split)
                                .min(30)
                                .first(|ui| {
                                    ui.text("Left");
                                })
                                .second(|ui| {
                                    ui.text("Right");
                                });
                        });
                    }
                    "reorderable" => {
                        ui.reorderable(&mut self.order, |s| *s).w_fill().gap(4).show(|ui, s, _| {
                            ui.row().w_fill().h(24).px(6).bg_muted().children(|ui| {
                                ui.text(*s);
                            });
                        });
                    }
                    "custom_area" => {
                        ui.custom_area(1, 120, 40);
                    }
                    other => panic!("unknown widget {other}"),
                });
            });
        }

        fn paint(&mut self, key: u32, frame: &mut fui::Frame<'_>, rect: Rect) {
            if key == 1 {
                frame.rounded(rect, 6.0, Color::hex(0x2563eb));
                frame.rect(
                    Rect::new(rect.x + 8.0, rect.y + 8.0, 24.0, 12.0),
                    Color::hex(0xffffff),
                );
            }
        }
    }

    for (logical, dpi, zoom) in [
        ((400.0_f32, 300.0_f32), 1.0_f32, 2.0_f32),
        ((200.0, 150.0), 2.0, 0.5),
        ((500.0, 375.0), 1.0, 1.25),
    ] {
        for &widget in WIDGETS {
            let mut reference = Harness::with(
                Setup::new().size(logical.0 / zoom, logical.1 / zoom).scale(dpi * zoom),
                Showcase::new(widget, 1.0),
            );
            let mut zoomed = Harness::with(
                Setup::new().size(logical.0, logical.1).scale(dpi),
                Showcase::new(widget, zoom),
            );
            reference.settle();
            zoomed.settle();
            assert_eq!(
                reference.snapshot().pixels,
                zoomed.snapshot().pixels,
                "widget={widget} dpi={dpi} zoom={zoom} must match display scale {}",
                dpi * zoom
            );
        }
    }
}
