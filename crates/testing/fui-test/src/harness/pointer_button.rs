//! 按压、拖动等按下与抬起分开的指针操作。

use super::*;

impl<A: App> Harness<A> {
    /// Presses the primary button at a point and keeps it down, to begin a drag.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Mixer(f32);
    /// # impl fui::App for Mixer {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.slider(&mut self.0, 0.0..=100.0).aria_label("Volume");
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Mixer(0.0));
    /// let track = harness.get(Role::Slider, "Volume").rect();
    /// let y = track.y + track.h / 2.0;
    /// harness.press_at((track.x + 2.0, y));
    /// harness.move_to((track.x + track.w / 2.0, y));
    /// harness.release_at((track.x + track.w / 2.0, y));
    /// assert!((40.0..=60.0).contains(&harness.app.0));
    /// ```
    pub fn press_at(&mut self, at: (f32, f32)) -> FrameOutput {
        let input = &mut self.ctx.input;
        input.pointer = Some(at);
        (input.pressed, input.down) = (true, true);
        self.frame()
    }

    /// Moves the pointer to a point, the button as it is: a hover, or with the button down a
    /// drag.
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
    /// let button = harness.get(Role::Button, "Save").rect();
    /// harness.move_to((button.x + 2.0, button.y + 2.0));
    /// assert!(harness.app.0);
    /// harness.move_to((button.right() + 20.0, button.y));
    /// assert!(!harness.app.0);
    /// ```
    pub fn move_to(&mut self, at: (f32, f32)) -> FrameOutput {
        self.ctx.input.pointer = Some(at);
        self.frame()
    }

    /// Lets go of the primary button at a point.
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
    /// let button = harness.get(Role::Button, "Add one").center();
    /// harness.press_at(button);
    /// assert_eq!(harness.app.0, 0, "not before the button is let go");
    /// harness.release_at(button);
    /// assert_eq!(harness.app.0, 1);
    /// ```
    pub fn release_at(&mut self, at: (f32, f32)) -> FrameOutput {
        let input = &mut self.ctx.input;
        input.pointer = Some(at);
        (input.released, input.down) = (true, false);
        self.frame()
    }

    /// Presses the primary button where the pointer is and keeps it down.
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
    /// harness.hover(Role::Button, "Add one");
    /// harness.press();
    /// harness.release();
    /// assert_eq!(harness.app.0, 1);
    /// ```
    pub fn press(&mut self) -> FrameOutput {
        let input = &mut self.ctx.input;
        (input.pressed, input.down) = (true, true);
        self.frame()
    }

    /// Lets go of the primary button where the pointer is.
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
    /// harness.press_at(harness.get(Role::Button, "Add one").center());
    /// // Let go away from the button, the press is no click.
    /// harness.move_to((700.0, 500.0));
    /// harness.release();
    /// assert_eq!(harness.app.0, 0);
    /// ```
    pub fn release(&mut self) -> FrameOutput {
        let input = &mut self.ctx.input;
        (input.released, input.down) = (true, false);
        self.frame()
    }

    /// Drags with the primary button from one point to another: a press, the move and the
    /// release, a frame each.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Mixer(f32);
    /// # impl fui::App for Mixer {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.slider(&mut self.0, 0.0..=100.0).aria_label("Volume");
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Mixer(0.0));
    /// let track = harness.get(Role::Slider, "Volume").rect();
    /// let y = track.y + track.h / 2.0;
    /// harness.drag_at((track.x + 2.0, y), (track.x + track.w / 2.0, y));
    /// assert!((40.0..=60.0).contains(&harness.app.0));
    /// ```
    pub fn drag_at(&mut self, from: (f32, f32), to: (f32, f32)) -> FrameOutput {
        self.press_at(from);
        self.move_to(to);
        self.release_at(to)
    }

    /// Clicks at a point with the middle button: a press there in one frame and the release in
    /// the next.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Tabs(u32);
    /// # impl fui::App for Tabs {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         if ui.button("Notes").middle_clicked() {
    /// #             self.0 += 1;
    /// #         }
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Tabs(0));
    /// harness.middle_click_at(harness.get(Role::Button, "Notes").center());
    /// assert_eq!(harness.app.0, 1);
    /// ```
    pub fn middle_click_at(&mut self, at: (f32, f32)) -> FrameOutput {
        let input = &mut self.ctx.input;
        input.pointer = Some(at);
        (input.middle_pressed, input.middle_down) = (true, true);
        self.frame();
        let input = &mut self.ctx.input;
        (input.middle_released, input.middle_down) = (true, false);
        self.frame()
    }
}
