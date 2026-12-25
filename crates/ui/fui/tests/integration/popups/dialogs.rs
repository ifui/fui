//! 模态对话框、淡入淡出与视口生命周期。

use super::*;

#[derive(Default)]
struct Modal {
    open: bool,
    base_clicks: u32,
    base: Rect,
    inside: Rect,
    inside_clicks: u32,
    close: bool,
    dismissed: u32,
}

impl App for Modal {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20).w_fill().h_fill()).children(|ui| {
            let b = ui.button("底层按钮").response();
            self.base = b.rect();
            self.base_clicks += u32::from(b.clicked());
            if self.open {
                ui.open_dialog("modal");
            }
            ui.dialog("modal").title("确认").children(|ui| {
                let r = ui.button("确定").response();
                self.inside = r.rect();
                self.inside_clicks += u32::from(r.clicked());
            });
            if std::mem::take(&mut self.close) {
                ui.close_dialog("modal");
            }
            self.dismissed += u32::from(ui.dialog_dismissed("modal"));
            self.open = ui.is_dialog_open("modal");
        });
    }
}

#[test]
fn dialogs_block_the_window_and_close_on_escape_or_scrim() {
    let mut harness = large(Modal {
        open: true,
        ..Modal::default()
    });
    harness.frame();
    harness.click_at(rect_center(harness.app.base));
    assert_eq!(
        (
            harness.app.base_clicks,
            harness.app.open,
            harness.app.dismissed
        ),
        (0, false, 1)
    );
    harness.app.open = true;
    harness.frame();
    harness.frame();
    harness.click_at(rect_center(harness.app.inside));
    assert_eq!((harness.app.inside_clicks, harness.app.open), (1, true));
    harness.key(Key::Escape);
    assert_eq!((harness.app.open, harness.app.dismissed), (false, 2));
    // The app's own close is not a dismissal.
    harness.app.open = true;
    harness.frame();
    harness.app.close = true;
    harness.frame();
    harness.frame();
    assert_eq!((harness.app.open, harness.app.dismissed), (false, 2));
    harness.click_at(rect_center(harness.app.base));
    assert_eq!(harness.app.base_clicks, 1);
}

/// A button that opens a dialog, the way a row that opens a confirmation does.
#[derive(Default)]
struct Opener {
    open: bool,
    base: Rect,
    dismissed: u32,
}

impl App for Opener {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let b = ui.button("打开文件").response();
        self.base = b.rect();
        if b.clicked() {
            self.open = true;
        }
        if self.open {
            ui.open_dialog("d");
        }
        ui.dialog("d").title("打开这个文件？").children(|ui| {
            ui.button("打开");
        });
        self.dismissed += u32::from(ui.dialog_dismissed("d"));
        self.open = ui.is_dialog_open("d");
    }
}

#[test]
fn the_second_click_of_a_double_click_that_opened_a_dialog_leaves_it_open() {
    let mut harness = large(Opener::default());
    harness.frame();
    let at = rect_center(harness.app.base);
    harness.click_at(at);
    assert!(harness.app.open, "the first click opens it");
    // The second lands on the scrim, where the button was: it continues the double click.
    harness.click_at(at);
    assert!(harness.app.open);
    assert_eq!(harness.app.dismissed, 0);
    // A click of its own, once the double click is over, closes it as ever.
    harness.advance(Duration::from_millis(600));
    harness.click_at(at);
    assert!(!harness.app.open);
    assert_eq!(harness.app.dismissed, 1);
}

#[test]
fn dialogs_fade_in_and_out_without_taking_input_while_closing() {
    let dialog = |harness: &Harness<Modal>| harness.all(Role::Dialog).first().map(Element::rect);
    // The window's corner, under the scrim: lighter while the scrim fades in.
    let corner = |harness: &Harness<Modal>| {
        let image = harness.snapshot();
        image.pixels[(image.height as usize - 2) * image.width as usize + 1] & 0xff
    };
    let mut harness = animated(Modal::default());
    let clear = corner(&harness);
    harness.app.open = true;
    harness.advance(ms(16));
    assert!(dialog(&harness).is_some(), "shown from the first frame");
    let fading = corner(&harness);
    harness.settle();
    let dimmed = corner(&harness);
    assert!(
        clear > fading && fading > dimmed,
        "{clear} > {fading} > {dimmed}"
    );

    harness.key(Key::Escape);
    assert!(!harness.app.open);
    assert!(dialog(&harness).is_some(), "still drawn while it fades out");
    // A click where its button is reaches nothing in it.
    harness.click_at(rect_center(harness.app.inside));
    assert_eq!(harness.app.inside_clicks, 0);
    harness.settle();
    assert_eq!(dialog(&harness), None, "gone once faded out");
}

#[test]
fn a_dialog_viewport_tracks_layout_and_expires_when_closed() {
    #[derive(Default)]
    struct Downloads {
        open: bool,
        close: bool,
        nested: Option<Option<Rect>>,
        insert_overlay: bool,
        close_and_reopen: bool,
        first: Rect,
        view: Option<Rect>,
        awaiting_layout: bool,
        returned: Option<()>,
    }
    impl App for Downloads {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            if std::mem::take(&mut self.open) {
                ui.open_dialog("downloads");
            }
            if self.insert_overlay {
                ui.overlay(fui::Place::At(0.0, 0.0)).children(|_| {});
            }
            if std::mem::take(&mut self.close_and_reopen) {
                ui.close_dialog("downloads");
                ui.open_dialog("downloads");
            }
            if std::mem::take(&mut self.close) {
                ui.close_dialog("downloads");
            }
            self.nested = None;
            self.view = None;
            let open = ui.is_dialog_open("downloads");
            self.returned =
                ui.dialog("downloads").title("Downloads").children_with_viewport(|ui, view| {
                    self.awaiting_layout |= open && view.is_none();
                    self.view = view;
                    let first = ui.button("First").response();
                    self.first = first.rect();
                    ui.popover(&first).children_with_viewport(|ui, view| {
                        self.nested = Some(view);
                        ui.text("Details");
                    });
                    ui.column().h(400).children(|_| {});
                    ui.button("Last");
                });
        }
    }

    let mut h = Harness::with(
        Setup::new().size(400, 240).motion(true),
        Downloads::default(),
    );
    h.app.open = true;
    h.advance(ms(16));
    assert!(h.app.awaiting_layout);
    assert!(h.app.view.is_some(), "measured in the opening frame");
    h.settle();

    let view = h.app.view.unwrap();
    let panel = h.only(Role::Dialog).rect();
    let first = h.get(Role::Button, "First").rect();
    assert_eq!(view, panel, "the clip includes padding inside the panel");
    assert_eq!(view.intersect(first), first);
    assert_eq!(view.intersect(h.get(Role::Button, "Last").rect()).h, 0.0);
    h.app.insert_overlay = true;
    h.app.awaiting_layout = false;
    h.frame();
    assert!(h.app.awaiting_layout, "expected a new scroll identity");
    assert_eq!((h.app.view, h.app.first), (Some(view), first));

    h.app.close_and_reopen = true;
    h.app.awaiting_layout = false;
    h.frame();
    assert!(h.app.awaiting_layout, "close invalidates the viewport");
    assert_eq!(h.app.view, Some(view));
    let title = h.get(Role::Heading, "Downloads").rect();
    h.scroll_at(rect_center(view), 0.0, 48.0);
    assert!(h.get(Role::Heading, "Downloads").rect().y < title.y);
    assert_eq!(
        h.app.view,
        Some(view),
        "the title scrolls, not the viewport"
    );
    let first = h.get(Role::Button, "First").rect();
    let y = (first.y.max(view.y) + first.bottom().min(title.y)) / 2.0;
    assert!(y < title.y && first.contains(first.x + 4.0, y));
    assert!(view.contains(first.x + 4.0, y));
    h.click_at((first.x + 4.0, y));
    assert_eq!(h.focused().unwrap().name(), Some("First"));

    h.resize(360, 180);
    let resized = h.app.view.unwrap();
    assert!(resized.w < view.w && resized.h < view.h);
    h.settle();
    assert!(h.app.nested.is_some_and(|view| view.is_some()));
    h.app.close = true;
    h.frame();
    assert_eq!(h.app.nested, Some(None), "closing ancestor");
    assert_eq!((h.app.returned, h.app.view), (None, None));
}
