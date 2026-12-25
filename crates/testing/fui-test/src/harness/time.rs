//! 测试时钟：让时间流逝，并等待界面稳定。

use std::time::Duration;

use super::*;

/// The time between two frames of a 60 Hz display.
const REFRESH: Duration = Duration::from_nanos(1_000_000_000 / 60);
/// How long [`Harness::settle`] goes on before it gives up.
const SETTLE_LIMIT: Duration = Duration::from_secs(10);

impl<A: App> Harness<A> {
    /// Lets `time` pass and draws the frames a window would in it: one each refresh of a 60 Hz
    /// display while the interface asks for the next, one whenever a time it waits for comes, as
    /// for a tooltip or a toast that leaves, and one at the end, a refresh or more after the one
    /// before it.
    ///
    /// It is the interface's time that passes. An app that reads the system's clock is not
    /// moved by it.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.button("Save").tooltip("Writes the file");
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Hello);
    /// harness.hover(Role::Button, "Save");
    /// assert!(harness.find(Role::Label, "Writes the file").is_none());
    ///
    /// harness.advance(Duration::from_secs(1));
    /// assert!(harness.find(Role::Label, "Writes the file").is_some());
    /// ```
    pub fn advance(&mut self, time: Duration) -> FrameOutput {
        let end = self.now + time;
        loop {
            // No sooner than a display shows the next frame, which also keeps a time already
            // past from holding the clock in place.
            let refresh = self.now + REFRESH;
            let next = match (self.output.repaint, self.output.wake) {
                (true, _) => refresh,
                (false, Some(wake)) => wake.max(refresh),
                (false, None) => break,
            };
            // The frame at the end follows, and a display shows no two closer than a refresh.
            if next + REFRESH > end {
                break;
            }
            self.now = next;
            self.frame();
        }
        self.now = end;
        self.frame()
    }

    /// Draws a frame, then one each refresh of a 60 Hz display for as long as the interface asks
    /// for the next right away: until a transition has run, a scroll has come to rest.
    ///
    /// # Panics
    ///
    /// Panics when the interface still asks after 10 seconds: something moves without end, such
    /// as a spinner. Let a time pass with [`advance`](Harness::advance) instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role, Setup};
    ///
    /// # struct Settings(bool);
    /// # impl fui::App for Settings {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.switch(&mut self.0, "Wi-Fi");
    /// #     }
    /// # }
    /// let mut harness = Harness::with(Setup::new().motion(true), Settings(false));
    /// harness.click(Role::Switch, "Wi-Fi");
    /// // The thumb has slid across.
    /// assert!(!harness.settle().repaint);
    /// ```
    #[track_caller]
    pub fn settle(&mut self) -> FrameOutput {
        let end = self.now + SETTLE_LIMIT;
        let mut output = self.frame();
        while output.repaint {
            assert!(
                self.now < end,
                "the interface still asks for the next frame after {SETTLE_LIMIT:?}: something \
                 moves without end, such as a spinner"
            );
            self.now += REFRESH;
            output = self.frame();
        }
        output
    }
}
