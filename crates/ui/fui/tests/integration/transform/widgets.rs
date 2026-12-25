//! 变换中的标签页、折叠、选择器、列表、表格与树。

use super::*;

#[test]
fn tabs_switch_selection_inside_scaled_subtree() {
    struct TabApp {
        scale: f32,
        tab: u32,
    }
    impl App for TabApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().fill().scale(self.scale).children(|ui| {
                ui.column().w(220).p(8).children(|ui| {
                    ui.tabs(&mut self.tab, &[(0, "One"), (1, "Two"), (2, "Three")]);
                });
            });
        }
    }

    for scale in [2.0_f32, 0.5] {
        let mut h = sized(TabApp { scale, tab: 0 }, 500.0, 200.0);
        h.click(Role::Tab, "Three");
        h.settle();
        assert_eq!(h.app.tab, 2, "scale={scale}");
        h.click(Role::Tab, "Two");
        h.settle();
        assert_eq!(h.app.tab, 1, "scale={scale}");
    }
}

#[test]
fn collapsible_animates_along_scaled_trajectory() {
    struct Fold {
        zoom: f32,
        open: bool,
    }
    impl App for Fold {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().fill().scale(self.zoom).children(|ui| {
                ui.column().w(180).children(|ui| {
                    ui.collapsible("More").open(&mut self.open).children(|ui| {
                        for i in 0..6 {
                            ui.text(format_args!("Line {i}"));
                        }
                    });
                    ui.button("Below");
                });
            });
        }
    }

    let sample = |logical: (f32, f32), dpi: f32, zoom: f32| {
        let setup = Setup::new().size(logical.0, logical.1).scale(dpi).motion(true);
        let mut h = Harness::with(setup, Fold { zoom, open: false });
        h.settle();
        let mut ys = vec![h.get(Role::Button, "Below").rect().y / zoom];
        h.click(Role::Button, "More");
        for _ in 0..8 {
            h.advance(Duration::from_millis(32));
            ys.push(h.get(Role::Button, "Below").rect().y / zoom);
        }
        h.advance(Duration::from_secs(2));
        ys.push(h.get(Role::Button, "Below").rect().y / zoom);
        (h.app.open, ys)
    };

    let (open_base, base) = sample((200.0, 300.0), 2.0, 1.0);
    let (open_2x, zoomed) = sample((400.0, 600.0), 1.0, 2.0);
    let (open_half, half) = sample((100.0, 150.0), 4.0, 0.5);
    assert!(open_base && open_2x && open_half);
    assert_eq!(base, zoomed);
    assert_eq!(base, half);
}

#[test]
fn select_and_combobox_work_inside_scaled_subtree() {
    struct PickersApp {
        scale: f32,
        picked: u8,
        single: u8,
        multi: Vec<u8>,
    }
    impl App for PickersApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().fill().scale(self.scale).children(|ui| {
                ui.column().p(8).gap(8).children(|ui| {
                    ui.select(&mut self.picked, &FRUITS).w(160);
                    ui.combobox(&mut self.single, &FRUITS).w(160).placeholder("Single");
                    ui.multi_combobox(&mut self.multi, &FRUITS).w(160).placeholder("Multi");
                });
            });
        }
    }

    for scale in [2.0_f32, 0.4] {
        let mut h = sized(
            PickersApp {
                scale,
                picked: 1,
                single: 1,
                multi: vec![1],
            },
            500.0,
            400.0,
        );
        let controls = h.all(Role::ComboBox);
        assert_eq!(controls.len(), 3, "scale={scale}");
        assert!(
            (controls[0].rect().w - 160.0 * scale).abs() <= 1.0,
            "scale={scale} select trigger width {}",
            controls[0].rect().w
        );

        let checks: &[(usize, &str)] = &[(0, "Banana"), (1, "Cherry"), (2, "Banana")];
        for &(index, option) in checks {
            h.click_at(controls[index].center());
            let list = h.only(Role::ListBox).rect();
            assert!(
                (list.w - 160.0).abs() <= 1.0,
                "scale={scale} control={index} list width {} != 160",
                list.w
            );
            h.click(Role::ListBoxOption, option);
        }
        assert_eq!(h.app.picked, 2, "scale={scale}");
        assert_eq!(h.app.single, 3, "scale={scale}");
        assert_eq!(h.app.multi, vec![1, 2], "scale={scale}");
    }
}

#[test]
fn virtual_list_scrolls_and_clicks_rows_inside_scaled_subtree() {
    struct ListApp {
        zoom: f32,
        clicked: Option<usize>,
    }
    impl App for ListApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let clicked = &mut self.clicked;
            ui.column().fill().scale(self.zoom).children(|ui| {
                ui.column().w(180).children(|ui| {
                    ui.list(1000).row_height(20.0).h(100).show(|ui, row| {
                        if ui.button(format_args!("Row {row}")).w_fill().clicked() {
                            *clicked = Some(row);
                        }
                    });
                });
            });
        }
    }

    let run = |logical: (f32, f32), dpi: f32, zoom: f32, wheel: f32| {
        let setup = Setup::new().size(logical.0, logical.1).scale(dpi);
        let mut h = Harness::with(
            setup,
            ListApp {
                zoom,
                clicked: None,
            },
        );
        h.settle();
        let at = (50.0 * zoom, 50.0 * zoom);
        h.scroll_at(at, 0.0, wheel * zoom);
        h.settle();
        h.click_at(at);
        (h.app.clicked, h.snapshot().pixels.clone())
    };

    for wheel in [0.0_f32, 60.0, 2000.0] {
        let (base_click, base_px) = run((200.0, 150.0), 2.0, 1.0, wheel);
        let (zoom_click, zoom_px) = run((400.0, 300.0), 1.0, 2.0, wheel);
        let (half_click, _) = run((100.0, 75.0), 4.0, 0.5, wheel);
        assert!(base_click.is_some(), "wheel={wheel}");
        assert_eq!(base_click, zoom_click, "wheel={wheel}");
        assert_eq!(base_click, half_click, "wheel={wheel}");
        assert_eq!(base_px, zoom_px, "wheel={wheel}");
    }
}

#[test]
fn table_and_tree_interact_inside_scaled_subtree() {
    struct DataApp {
        picked: Option<u32>,
        row_clicks: u32,
    }
    impl App for DataApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().fill().scale(2.0).children(|ui| {
                ui.column().w(220).gap(8).children(|ui| {
                    let columns = [TableColumn::new("Name"), TableColumn::new("Action").w(80)];
                    ui.table(&columns, 30).row_height(24.0).h(80).show(|row, i| {
                        row.text(format_args!("Item {i}"));
                        row.cell(|ui| {
                            if ui.button(format_args!("Open {i}")).clicked() {
                                self.row_clicks += 1;
                            }
                        });
                    });
                    ui.tree(&mut self.picked).children(|tree| {
                        tree.item(0u32, "src").default_open(false).children(|tree| {
                            tree.item(1u32, "main.rs").show();
                        });
                        tree.item(2u32, "README").show();
                    });
                });
            });
        }
    }

    let mut h = sized(
        DataApp {
            picked: None,
            row_clicks: 0,
        },
        600.0,
        500.0,
    );
    h.click(Role::Button, "Open 0");
    assert_eq!(h.app.row_clicks, 1);

    // Tree folder starts closed; clicking disclosure expands it, then clicking child selects it.
    assert!(h.find(Role::TreeItem, "main.rs").is_none());
    let src = h.get(Role::TreeItem, "src").rect();
    // Clicking near the chevron at the left of the scaled tree item expands the folder.
    h.click_at((src.x + 16.0, src.y + src.h / 2.0));
    h.settle();
    h.click(Role::TreeItem, "main.rs");
    assert_eq!(h.app.picked, Some(1));
}

#[test]
fn reorderable_reorders_items_inside_scaled_subtree() {
    struct OrderApp {
        items: Vec<&'static str>,
    }
    impl App for OrderApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().fill().scale(2.0).children(|ui| {
                ui.column().w(160).children(|ui| {
                    ui.reorderable(&mut self.items, |item| *item).w_fill().gap(4).show(
                        |ui, item, _| {
                            ui.row().w_fill().h(28).px(8).bg_muted().children(|ui| {
                                ui.text(*item);
                            });
                        },
                    );
                });
            });
        }
    }

    let mut h = sized(
        OrderApp {
            items: vec!["First", "Second", "Third"],
        },
        400.0,
        400.0,
    );
    // Each row is 28 local (56 window) tall, gap 4 local (8 window).
    // Row 0 center y = 28, row 2 center y = 128 + 28 = 156.
    h.press_at((60.0, 28.0));
    h.move_to((60.0, 44.0));
    h.move_to((60.0, 156.0));
    h.release();
    h.settle();
    assert_eq!(h.app.items, vec!["Second", "Third", "First"]);
}
