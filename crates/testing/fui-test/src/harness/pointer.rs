//! 指针操作：按名称点击或悬停控件，以及指向某点的点击与滚轮。

use super::*;
use fui::accesskit::Role;

/// The pointer.
impl<A: App> Harness<A> {
    /// Clicks the widget of `role` named `name`, found as by [`get`](Harness::get): the pointer
    /// goes to its middle, presses in one frame and lets go in the next.
    ///
    /// The click goes where a user's would: to what covers the middle, if anything does, and a
    /// disabled widget does nothing with it. A second click in the same place before time has
    /// passed is a double click.
    ///
    /// # Panics
    ///
    /// Panics when there is no such widget or several, and when its middle is outside the
    /// window.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Counter(u32);
    /// # impl fui::App for Counter {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         if ui.button("Add one").clicked() {
    /// #             self.0 += 1;
    /// #         }
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Counter(0));
    /// harness.click(Role::Button, "Add one");
    /// assert_eq!(harness.app.0, 1);
    /// ```
    #[track_caller]
    pub fn click(&mut self, role: Role, name: &str) -> FrameOutput {
        self.click_at(self.point(role, name))
    }

    /// Clicks the widget of `role` named `name` twice in one place, with no time between.
    ///
    /// # Panics
    ///
    /// Panics as [`click`](Harness::click) does.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Counter(u32);
    /// # impl fui::App for Counter {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         if ui.button("Open").double_clicked() {
    /// #             self.0 += 1;
    /// #         }
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Counter(0));
    /// harness.double_click(Role::Button, "Open");
    /// assert_eq!(harness.app.0, 1);
    /// ```
    #[track_caller]
    pub fn double_click(&mut self, role: Role, name: &str) -> FrameOutput {
        let at = self.point(role, name);
        self.click_at(at);
        self.click_at(at)
    }

    /// Clicks the widget of `role` named `name` with the secondary button, as for its context
    /// menu.
    ///
    /// # Panics
    ///
    /// Panics as [`click`](Harness::click) does.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Counter(u32);
    /// # impl fui::App for Counter {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         if ui.button("File").secondary_clicked() {
    /// #             self.0 += 1;
    /// #         }
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Counter(0));
    /// harness.secondary_click(Role::Button, "File");
    /// assert_eq!(harness.app.0, 1);
    /// ```
    #[track_caller]
    pub fn secondary_click(&mut self, role: Role, name: &str) -> FrameOutput {
        self.secondary_click_at(self.point(role, name))
    }

    /// Moves the pointer onto the widget of `role` named `name`.
    ///
    /// # Panics
    ///
    /// Panics as [`click`](Harness::click) does.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Toolbar(bool);
    /// # impl fui::App for Toolbar {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         self.0 = ui.button("Save").hovered();
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Toolbar(false));
    /// harness.hover(Role::Button, "Save");
    /// assert!(harness.app.0);
    /// ```
    #[track_caller]
    pub fn hover(&mut self, role: Role, name: &str) -> FrameOutput {
        self.move_to(self.point(role, name))
    }

    /// Clicks at a point of the window, in logical pixels: a press there in one frame and the
    /// release in the next.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Counter(u32);
    /// # impl fui::App for Counter {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         if ui.button("Add one").clicked() {
    /// #             self.0 += 1;
    /// #         }
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Counter(0));
    /// let button = harness.get(Role::Button, "Add one").rect();
    /// harness.click_at((button.x + 4.0, button.y + 4.0));
    /// assert_eq!(harness.app.0, 1);
    /// ```
    pub fn click_at(&mut self, at: (f32, f32)) -> FrameOutput {
        self.press_at(at);
        self.release_at(at)
    }

    /// Clicks at a point with the secondary button.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Counter(u32);
    /// # impl fui::App for Counter {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         if ui.button("File").secondary_clicked() {
    /// #             self.0 += 1;
    /// #         }
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Counter(0));
    /// harness.secondary_click_at(harness.get(Role::Button, "File").center());
    /// assert_eq!(harness.app.0, 1);
    /// ```
    pub fn secondary_click_at(&mut self, at: (f32, f32)) -> FrameOutput {
        self.ctx.input.pointer = Some(at);
        self.ctx.input.secondary = true;
        self.frame()
    }

    /// Moves the pointer out of the window, which ends a hover.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Toolbar(bool);
    /// # impl fui::App for Toolbar {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         self.0 = ui.button("Save").hovered();
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Toolbar(false));
    /// harness.hover(Role::Button, "Save");
    /// assert!(harness.app.0);
    /// harness.leave();
    /// assert!(!harness.app.0);
    /// ```
    pub fn leave(&mut self) -> FrameOutput {
        self.ctx.input.pointer = None;
        self.frame()
    }

    /// Scrolls with the pointer at a point, by logical pixels: `dx` rightwards and `dy`
    /// downwards, as a trackpad does.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct List;
    /// # impl fui::App for List {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.scroll().w_fill().h(200).children(|ui| {
    /// #             for n in 0..100 {
    /// #                 ui.text(format!("Row {n}"));
    /// #             }
    /// #         });
    /// #     }
    /// # }
    /// let mut harness = Harness::new(List);
    /// let before = harness.get(Role::Label, "Row 0").rect().y;
    /// harness.scroll_at((400.0, 100.0), 0.0, 120.0);
    /// assert_eq!(harness.get(Role::Label, "Row 0").rect().y, before - 120.0);
    /// ```
    pub fn scroll_at(&mut self, at: (f32, f32), dx: f32, dy: f32) -> FrameOutput {
        let input = &mut self.ctx.input;
        input.pointer = Some(at);
        (input.scroll_x, input.scroll) = (dx, dy);
        self.frame()
    }
}
