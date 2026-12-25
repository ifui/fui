//! Windows and the event loop: turns system events into [`Input`](crate::Input) and draws on
//! demand. Each window has its own interface state; the app and glyph cache are shared.

mod lifecycle;
mod render;
mod windows;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use fui_render::{FontSet, Renderer};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy};
use winit::window::{Fullscreen, WindowId};

use super::view::{Shared, Style, Surface, View};
use super::{App, AppControl, Error, Options, Requests, Waker};
use crate::action::Keymap;
use crate::id::Id;
use crate::input::CursorIcon;
use crate::platform::{self, Instant, MOBILE, Native};
use crate::window::Window;

#[derive(Debug)]
pub(super) enum Event {
    Access(accesskit_winit::Event),
    Wake,
    /// The desktop's appearance or text settings changed (from the desktop portal or XSETTINGS on
    /// Linux and other Unix desktops, and the registry on Windows).
    Settings,
    /// A file dialog closed: window, the request that opened it, and the selected paths.
    FileDialog(Window, Arc<Id>, Option<Vec<PathBuf>>),
    /// A drag out of a window ended.
    DragOut(Window, crate::DragEnd),
    /// The user quit the application (macOS).
    Quit,
    /// The user opened the application again while it runs (macOS).
    Reopen,
    /// Screens were connected, removed or rearranged, or their work areas changed.
    Screens,
    /// Android's UI thread handed over input, such as a press of back: draw the windows.
    #[cfg(target_os = "android")]
    Redraw,
}

impl From<accesskit_winit::Event> for Event {
    fn from(event: accesskit_winit::Event) -> Event {
        Event::Access(event)
    }
}

pub(super) struct Runner<A: App> {
    app: A,
    /// The main window stays first until closed.
    views: Vec<View>,
    /// A reused snapshot: building a frame can open or close windows.
    #[cfg(windows)]
    app_frames: Vec<WindowId>,
    /// The keys of `views`, for `App::update`.
    windows: Vec<Window>,
    /// The keys of the hidden ones.
    hidden: Vec<Window>,
    /// The windows `App::update` may ask the system about.
    handles: Vec<(Window, Arc<winit::window::Window>)>,
    /// Wakes the event loop, which runs `App::update` and draws the windows.
    waker: Waker,
    /// `App::update` ran at startup.
    started: bool,
    shared: Shared,
    /// The main window's fonts. Later renderers share the first one's.
    fonts: FontSet,
    /// Shared by all windows; a change in one is synced to the others.
    style: Style,
    /// Synced like `style`.
    keymap: Arc<Keymap>,
    /// The application badge, shown for all windows.
    badge: Option<String>,
    /// Changes of the screens are followed.
    screens_watched: bool,
    /// Unread in a browser, where `run` returns before the loop starts.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(super) error: Option<Error>,
}

impl<A: App> Runner<A> {
    /// Windows and renderers are created once the event loop runs. Without `main`, `options`
    /// only give the settings all windows share.
    pub(super) fn new(
        mut options: Options,
        app: A,
        proxy: EventLoopProxy<Event>,
        main: bool,
    ) -> Self {
        let wake = proxy.clone();
        let waker = Waker::new(move || {
            let _ = wake.send_event(Event::Wake);
        });
        #[cfg(target_os = "android")]
        {
            let wake = proxy.clone();
            platform::android::set_wake(move || {
                let _ = wake.send_event(Event::Redraw);
            });
        }
        let shared = Shared {
            proxy,
            trace: std::env::var_os("FUI_TRACE").is_some(),
            started: Instant::now(),
            app_id: options.app_id.take(),
        };
        // Before any window, which takes the process's identity on Windows.
        if let Some(id) = &shared.app_id {
            platform::set_app_id(id);
        }
        let style = (
            options.themes.0,
            options.themes.1,
            options.appearance,
            options.locale,
            options.text_scale,
            options.zoom,
        );
        let fonts = std::mem::take(&mut options.fonts);
        let keymap = Arc::new(std::mem::take(&mut options.keymap));
        let mut views = Vec::new();
        if main {
            let mut main = View::new(Window::MAIN, options, style, &shared);
            main.ctx.share_keymap(Arc::clone(&keymap));
            views.push(main);
        }
        Runner {
            app,
            windows: views.iter().map(|v| v.key).collect(),
            hidden: Vec::new(),
            handles: Vec::new(),
            views,
            #[cfg(windows)]
            app_frames: Vec::new(),
            waker,
            started: false,
            shared,
            fonts,
            style,
            keymap,
            badge: None,
            screens_watched: false,
            error: None,
        }
    }
}

impl<A: App> Drop for Runner<A> {
    fn drop(&mut self) {
        // As the application exits, windows over another close before it, as when it closes: they
        // opened after it.
        while self.views.pop().is_some() {}
    }
}

/// Whether each window shows, given each window, the window it is over and whether it is hidden: a
/// window over a hidden one hides with it. Windows over another come after it, as they open after.
pub(super) fn visible(windows: &[(Window, Option<Window>, bool)]) -> Vec<bool> {
    let mut visible = Vec::with_capacity(windows.len());
    for &(_, parent, hidden) in windows {
        let parent = parent.and_then(|parent| windows.iter().position(|w| w.0 == parent));
        let parent_visible = parent.is_none_or(|at| visible.get(at).copied().unwrap_or(true));
        visible.push(!hidden && parent_visible);
    }
    visible
}

/// `window` and the windows over it in the order they close, the ones over another first, given
/// each window and the window it is over.
pub(super) fn closing(windows: &[(Window, Option<Window>)], window: Window) -> Vec<Window> {
    let mut closing = vec![window];
    let mut next = 0;
    while let Some(&parent) = closing.get(next) {
        let over = windows.iter().filter(|(_, over)| *over == Some(parent));
        closing.extend(over.map(|&(window, _)| window));
        next += 1;
    }
    closing.reverse();
    closing
}

impl<A: App> ApplicationHandler<Event> for Runner<A> {
    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: Event) {
        let trace = self.shared.trace;
        match event {
            Event::Wake => {
                self.update(event_loop, false);
                self.redraw_all();
            }
            #[cfg(target_os = "android")]
            Event::Redraw => self.redraw_all(),
            Event::Reopen => self.update(event_loop, true),
            Event::Settings => {
                self.views.iter_mut().for_each(View::system_appearance_changed);
                self.desktop_text_changed();
            }
            Event::Screens => {
                for view in &mut self.views {
                    if view.ctx.monitors.take().is_some() {
                        view.redraw();
                    }
                }
            }
            Event::FileDialog(key, request, paths) => {
                if let Some(view) = self.views.iter_mut().find(|v| v.key == key) {
                    view.file_dialog_closed(&request, paths, trace);
                }
            }
            Event::DragOut(key, end) => {
                if let Some(view) = self.views.iter_mut().find(|v| v.key == key) {
                    view.drag_out_ended(end);
                }
            }
            Event::Access(event) => {
                if let Some(index) = self.find(event.window_id) {
                    self.views[index].access_event(event.window_event, trace);
                }
            }
            Event::Quit => self.quit_requested(event_loop),
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        if !platform::SURFACE_LOST_ON_SUSPEND {
            return;
        }
        // The surface is going away: drop windows and renderers, keep interface state.
        for view in &mut self.views {
            view.surface = None;
            (view.shown, view.ime, view.ime_area, view.ime_target) = (false, None, None, None);
            view.cursor = CursorIcon::Default;
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.shared.mark("event loop running");
        // Read the appearance before creating windows, for the right first theme.
        let proxy = self.shared.proxy.clone();
        platform::watch_appearance(move || {
            let _ = proxy.send_event(Event::Settings);
        });
        let (quit, reopen) = (self.shared.proxy.clone(), self.shared.proxy.clone());
        platform::handle_app_events(
            move || {
                let _ = quit.send_event(Event::Quit);
            },
            move || {
                let _ = reopen.send_event(Event::Reopen);
            },
        );
        for index in 0..self.views.len() {
            if self.views[index].surface.is_some() {
                continue;
            }
            if let Err(error) = self.create(event_loop, index) {
                // `run` has already returned in a browser.
                #[cfg(target_arch = "wasm32")]
                platform::web::error(&error.0);
                self.error = Some(error);
                event_loop.exit();
                return;
            }
        }
        // Resumed again after a suspension on mobile: not a start.
        if !std::mem::replace(&mut self.started, true) {
            self.update(event_loop, false);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(index) = self.find(id) else {
            return;
        };
        let trace = self.shared.trace;
        let view = &mut self.views[index];
        if let Some(surface) = &mut view.surface {
            surface.access.process_event(&surface.window, &event);
        }
        if trace && !matches!(event, WindowEvent::RedrawRequested) {
            match &event {
                WindowEvent::Touch(t) => {
                    eprintln!("fui: event Touch {:?} {:?}", t.phase, t.location)
                }
                WindowEvent::Focused(focused) => eprintln!("fui: event Focused {focused}"),
                WindowEvent::Occluded(occluded) => eprintln!("fui: event Occluded {occluded}"),
                _ => {
                    let name = format!("{event:?}");
                    eprintln!(
                        "fui: event {}",
                        name.split([' ', '(', '{']).next().unwrap_or("")
                    );
                }
            }
        }
        match event {
            WindowEvent::CloseRequested => {
                // Then `App::update`, which by default exits if no window is left.
                if self.close_if_agreed(index) {
                    self.update(event_loop, false);
                }
            }
            WindowEvent::RedrawRequested => self.redraw_frame(event_loop, index, false),
            event => {
                let sized = matches!(event, WindowEvent::Resized(_));
                view.input(event, trace);
                if sized && view.draws_rescaled() {
                    self.frame(event_loop, index, false);
                }
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(windows)]
        self.draw_app_frames(event_loop);
        if platform::ime_poll() {
            self.redraw_all();
        }
        let now = Instant::now();
        let mut wake = self.views.iter_mut().filter_map(|view| view.poll(now)).min();
        if let Some(every) = platform::ime_polling() {
            let next = now + Duration::from_secs_f64(every.as_secs_f64());
            wake = Some(wake.map_or(next, |wake: Instant| wake.min(next)));
        }
        event_loop.set_control_flow(wake.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
}
