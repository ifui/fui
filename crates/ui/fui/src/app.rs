//! Application entry point, window options and [`run`].

mod control;
mod options;
mod options_behavior;
mod options_fonts;
mod options_look;
mod options_shape;
mod runner;
mod touch;
mod view;
mod waker;

pub use control::AppControl;
pub(crate) use control::Requests;
pub use options::{Appearance, Options, TextScale};
pub use waker::Waker;

use fui_render::{FontSet, FontSpec, Frame, Rect};
use winit::event_loop::EventLoop;

use crate::action::Keymap;
use crate::locale::Locale;
use crate::style::Length;
use crate::theme::Theme;
use crate::ui::{Bitmap, Ui};
use crate::window::Window;
use runner::Runner;

/// An application.
///
/// # Examples
///
/// ```
/// use fui::{App, Ui, Window};
///
/// struct Editor {
///     dirty: bool,
///     confirming: bool,
/// }
///
/// impl App for Editor {
///     fn ui(&mut self, ui: &mut Ui<'_>) {
///         ui.checkbox(&mut self.dirty, "Unsaved changes");
///         if std::mem::take(&mut self.confirming) {
///             ui.open_dialog("discard");
///         }
///         let discard = ui
///             .alert_dialog("discard", "Discard changes?")
///             .confirm("Discard")
///             .danger();
///         if discard.confirmed() {
///             self.dirty = false;
///             ui.quit();
///         }
///     }
///
///     fn close_requested(&mut self, _window: Window) -> bool {
///         self.confirming = self.dirty;
///         !self.dirty
///     }
/// }
/// # fui::doctest::run(Editor { dirty: false, confirming: false });
/// ```
pub trait App: 'static {
    /// Declares the interface of this frame.
    fn ui(&mut self, ui: &mut Ui<'_>);

    /// Paints an area declared with [`Ui::custom_area`].
    ///
    /// It runs only while some of the area is redrawn, which a change elsewhere in the window need
    /// not cause, and may run more than once in a frame. So only draw here, the same each time, and
    /// leave changes of state to [`ui`](Self::ui).
    fn paint(&mut self, tag: u32, frame: &mut Frame<'_>, rect: Rect) {
        let _ = (tag, frame, rect);
    }

    /// Called when the user closes a window; false keeps it open. Once it closes,
    /// [`update`](Self::update) runs, which by default quits after the last window.
    ///
    /// On macOS, quitting with the Quit menu item, Command + Q or the Dock asks each open window in
    /// turn, and the app exits only if all agree; one that refuses keeps every window open. A
    /// logout, restart or shutdown quits without asking.
    fn close_requested(&mut self, window: Window) -> bool {
        let _ = window;
        true
    }

    /// Runs when the app starts, when a [`Waker`] wakes it and after a window closes, before any
    /// window draws, and also with no window open. Here the app reads what other threads sent it,
    /// such as the clicks on a tray icon, and opens or closes windows.
    ///
    /// By default it quits once no window is open. An app that keeps running without windows,
    /// such as one in the tray or menu bar, quits with [`AppControl::quit`] instead.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::sync::mpsc::{Receiver, channel};
    ///
    /// use fui::{App, AppControl, Options, Ui, Window};
    ///
    /// #[derive(Default)]
    /// struct Tray {
    ///     clicks: Option<Receiver<()>>,
    /// }
    ///
    /// impl App for Tray {
    ///     fn ui(&mut self, ui: &mut Ui<'_>) {
    ///         ui.text("Messages received today");
    ///     }
    ///
    ///     fn update(&mut self, app: &mut AppControl<'_>) {
    ///         let clicks = self.clicks.get_or_insert_with(|| {
    ///             let (sender, clicks) = channel();
    ///             let waker = app.waker();
    ///             // Hand both to whatever reports the clicks, such as a tray icon.
    ///             std::thread::spawn(move || {
    ///                 let _ = sender.send(());
    ///                 waker.wake();
    ///             });
    ///             clicks
    ///         });
    ///         if clicks.try_iter().count() > 0 {
    ///             app.open_window(Window::named("history"), Options::new("History"));
    ///         }
    ///         // Without a quit here, closing the last window keeps the app running.
    ///     }
    /// }
    ///
    /// fn main() -> Result<(), fui::Error> {
    ///     fui::run_in_background(Options::new("Tray"), Tray::default())
    /// }
    /// ```
    fn update(&mut self, app: &mut AppControl<'_>) {
        if app.windows().is_empty() {
            app.quit();
        }
    }
}

/// Why running failed.
///
/// # Examples
///
/// ```
/// use fui::Offscreen;
///
/// if let Err(error) = Offscreen::new(200.0, 100.0, 1.0) {
///     eprintln!("cannot create the drawing target: {error}");
/// }
/// ```
#[derive(Debug)]
pub struct Error(pub(crate) String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Opens the main window and runs `app` until it quits: by default once all windows close (see
/// [`App::update`]), or with [`Ui::quit`].
///
/// # Errors
///
/// If the event loop, window or renderer cannot be created, for example without a font.
///
/// # Examples
///
/// ```no_run
/// use fui::{App, Options, Ui};
///
/// struct Hello;
///
/// impl App for Hello {
///     fn ui(&mut self, ui: &mut Ui<'_>) {
///         ui.heading("Hello");
///     }
/// }
///
/// fn main() -> Result<(), fui::Error> {
///     fui::run(Options::new("Hello").size(480, 320), Hello)
/// }
/// ```
#[cfg(not(target_os = "android"))]
pub fn run(options: Options, app: impl App) -> Result<(), Error> {
    let mut builder = EventLoop::<runner::Event>::with_user_event();
    crate::platform::prepare_event_loop(&mut builder);
    let event_loop = builder.build().map_err(|e| Error(e.to_string()))?;
    drive(event_loop, options, app)
}

/// Runs `app` without opening a window, for an app that lives in the tray or menu bar: its
/// [`App::update`] opens windows when needed and keeps it running while none is open.
///
/// `options` gives the theme, appearance, fonts, keymap and locale that all windows share; the
/// rest applies to no window. With the default `update`, the app quits at once.
///
/// On macOS, an app bundle whose `Info.plist` sets `LSUIElement` shows no Dock icon. Not available
/// on iOS, Android and the web, where the system shows the app in a window.
///
/// # Errors
///
/// If the event loop cannot be created; a window that cannot open later is reported on standard
/// error.
///
/// # Examples
///
/// ```no_run
/// use fui::{App, AppControl, Options, Ui, Window};
///
/// struct Reminder {
///     opened: bool,
/// }
///
/// impl App for Reminder {
///     fn ui(&mut self, ui: &mut Ui<'_>) {
///         ui.text("Time for a break");
///     }
///
///     fn update(&mut self, app: &mut AppControl<'_>) {
///         // Open the window once, then keep running after it closes.
///         if !std::mem::replace(&mut self.opened, true) {
///             app.open_window(Window::named("reminder"), Options::new("Reminder"));
///         }
///     }
/// }
///
/// fn main() -> Result<(), fui::Error> {
///     fui::run_in_background(Options::new("Reminder"), Reminder { opened: false })
/// }
/// ```
#[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
pub fn run_in_background(options: Options, app: impl App) -> Result<(), Error> {
    let mut builder = EventLoop::<runner::Event>::with_user_event();
    crate::platform::prepare_event_loop(&mut builder);
    let event_loop = builder.build().map_err(|e| Error(e.to_string()))?;
    let runner = Runner::new(options, app, event_loop.create_proxy(), false);
    run_loop(event_loop, runner)
}

/// The Android application handle.
#[cfg(target_os = "android")]
pub use winit::platform::android::activity::AndroidApp;

/// Runs `app` on Android until the activity ends.
///
/// `android` comes from `android_main`. Suspending releases the window but keeps interface state.
///
/// # Errors
///
/// If the event loop, window or renderer cannot be created, for example without a font.
///
/// # Examples
///
/// ```no_run
/// use fui::{AndroidApp, App, Options, Ui};
///
/// struct Hello;
///
/// impl App for Hello {
///     fn ui(&mut self, ui: &mut Ui<'_>) {
///         ui.heading("Hello");
///     }
/// }
///
/// #[unsafe(no_mangle)]
/// fn android_main(android: AndroidApp) {
///     fui::run(android, Options::new("Hello"), Hello).unwrap();
/// }
/// ```
#[cfg(target_os = "android")]
pub fn run(android: AndroidApp, options: Options, app: impl App) -> Result<(), Error> {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    crate::platform::android::set_app(&android);
    let event_loop = EventLoop::<runner::Event>::with_user_event()
        .with_android_app(android)
        .build()
        .map_err(|e| Error(e.to_string()))?;
    drive(event_loop, options, app)
}

#[cfg(not(target_arch = "wasm32"))]
fn drive(
    event_loop: EventLoop<runner::Event>,
    options: Options,
    app: impl App,
) -> Result<(), Error> {
    let runner = Runner::new(options, app, event_loop.create_proxy(), true);
    run_loop(event_loop, runner)
}

#[cfg(not(target_arch = "wasm32"))]
fn run_loop<A: App>(
    event_loop: EventLoop<runner::Event>,
    mut runner: Runner<A>,
) -> Result<(), Error> {
    event_loop.run_app(&mut runner).map_err(|e| Error(e.to_string()))?;
    runner.error.take().map_or(Ok(()), Err)
}

/// The browser owns the event loop, so this returns once the app is scheduled.
#[cfg(target_arch = "wasm32")]
fn drive(
    event_loop: EventLoop<runner::Event>,
    options: Options,
    app: impl App,
) -> Result<(), Error> {
    use winit::platform::web::EventLoopExtWebSys;
    crate::platform::web::log_panics();
    let runner = Runner::new(options, app, event_loop.create_proxy(), true);
    event_loop.spawn_app(runner);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Plain;

    impl App for Plain {
        fn ui(&mut self, _: &mut Ui<'_>) {}
    }

    #[test]
    fn by_default_an_app_quits_once_no_window_is_open() {
        let waker = Waker::new(|| {});
        let quits = |windows: &[Window]| {
            let mut requests = Requests::default();
            Plain.update(&mut AppControl::new(
                windows,
                &[],
                &|_| false,
                &waker,
                false,
                &mut requests,
            ));
            requests.quit
        };
        assert!(!quits(&[Window::MAIN]));
        assert!(quits(&[]));
    }

    #[test]
    fn a_window_closes_after_the_windows_over_it() {
        let (settings, find, palette) = (
            Window::named("settings"),
            Window::named("find"),
            Window::named("palette"),
        );
        // Find is over settings, which is over the main window; the palette is on its own.
        let windows = [
            (Window::MAIN, None),
            (settings, Some(Window::MAIN)),
            (find, Some(settings)),
            (palette, None),
        ];
        assert_eq!(
            runner::closing(&windows, Window::MAIN),
            [find, settings, Window::MAIN]
        );
        assert_eq!(runner::closing(&windows, palette), [palette]);
    }

    #[test]
    fn a_window_over_a_hidden_one_hides_with_it() {
        let (settings, find) = (Window::named("settings"), Window::named("find"));
        let windows = |main_hidden, find_hidden| {
            runner::visible(&[
                (Window::MAIN, None, main_hidden),
                (settings, Some(Window::MAIN), false),
                (find, Some(settings), find_hidden),
            ])
        };
        assert_eq!(windows(false, false), [true, true, true]);
        assert_eq!(windows(true, false), [false, false, false]);
        assert_eq!(
            windows(false, true),
            [true, true, false],
            "hidden on its own"
        );
    }
}
