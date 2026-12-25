//! 读取最后一帧的像素，并与参考快照比对。

use super::*;
use crate::snapshot;
use fui::Snapshot;

impl<A: App> Harness<A> {
    /// The pixels of the last frame.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Theme;
    /// use fui_test::{Harness, Setup};
    ///
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, _: &mut fui::Ui<'_>) {}
    /// # }
    /// let harness = Harness::with(Setup::new().theme(Theme::dark()), Hello);
    /// let corner = harness.snapshot().pixels[0];
    /// assert!((corner >> 16) & 0xff < 0x40, "a dark background");
    /// ```
    #[must_use]
    pub fn snapshot(&self) -> &Snapshot {
        self.target.snapshot()
    }

    /// Compares what the last frame drew with the reference image `name`, a PNG file in the
    /// package under test at `tests/snapshots/<system>/<name>.png`, where the system is `macos`,
    /// `windows` or `linux`: text is drawn as each system draws it, so each has its own images.
    /// Every pixel has to be the same.
    ///
    /// Running the test with `FUI_UPDATE_SNAPSHOTS=1` records what is drawn as the reference
    /// instead. Commit the references with the tests.
    ///
    /// # Panics
    ///
    /// Panics when a pixel differs, the size does, or there is no reference yet. What was drawn
    /// is then left beside the reference as `<name>.new.png`, and with it `<name>.diff.png`, which
    /// marks the pixels that differ in red; keep both out of version control.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Settings(bool);
    /// # impl fui::App for Settings {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.switch(&mut self.0, "Wi-Fi");
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Settings(false));
    /// harness.assert_snapshot("settings");
    /// harness.click(Role::Switch, "Wi-Fi");
    /// harness.assert_snapshot("settings-wifi-on");
    /// ```
    #[track_caller]
    pub fn assert_snapshot(&self, name: &str) {
        let image = self.snapshot();
        let (path, pixels) = (snapshot::reference(name), snapshot::rgba(image));
        let checked = snapshot::check(
            &path,
            image.width,
            image.height,
            &pixels,
            snapshot::records(),
        );
        if let Err(problem) = checked {
            panic!("snapshot {name:?}: {problem}");
        }
    }
}
