//! Waker：从任意线程唤醒应用，随后运行更新并重绘打开的窗口。

use std::sync::Arc;

/// Wakes the app from any thread, such as when background work finishes: [`App::update`] runs,
/// then the open windows draw. See [`Ui::waker`] and [`AppControl::waker`].
///
/// # Examples
///
/// ```
/// use std::sync::Arc;
/// use std::sync::atomic::{AtomicBool, Ordering};
///
/// use fui::Waker;
///
/// let woken = Arc::new(AtomicBool::new(false));
/// let flag = woken.clone();
/// let waker = Waker::new(move || flag.store(true, Ordering::Relaxed));
/// std::thread::spawn(move || waker.wake()).join().unwrap();
/// assert!(woken.load(Ordering::Relaxed));
/// ```
#[derive(Clone)]
pub struct Waker(Arc<dyn Fn() + Send + Sync>);

impl Waker {
    /// Creates a waker that calls `wake`.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Waker;
    ///
    /// let waker = Waker::new(|| println!("redraw requested"));
    /// waker.wake();
    /// ```
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Waker {
        Waker(Arc::new(wake))
    }

    /// Wakes the app.
    ///
    /// # Examples
    ///
    /// ```
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Start").clicked() {
    ///     let waker = ui.waker();
    ///     std::thread::spawn(move || {
    ///         // Request a redraw once the computation is done.
    ///         waker.wake();
    ///     });
    /// }
    /// # });
    /// ```
    pub fn wake(&self) {
        (self.0)();
    }
}

impl std::fmt::Debug for Waker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Waker")
    }
}
