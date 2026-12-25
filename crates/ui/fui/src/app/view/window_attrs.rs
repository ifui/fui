//! 绐楀彛灞炴€с€佸昂瀵搞€佸瑙備笌鏂囦欢瀵硅瘽妗嗐€佹嫋鍑哄洖璋冦€?
use super::*;

impl View {
    /// The system window is created later.
    pub(crate) fn new(key: Window, options: Options, style: Style, shared: &Shared) -> View {
        let (light, dark, appearance, locale, text_scale, zoom) = style;
        let mut ctx = Context::new(light);
        ctx.set_themes(light, dark);
        ctx.set_appearance(appearance);
        ctx.set_locale(locale);
        ctx.set_text_scale(text_scale);
        ctx.set_zoom(zoom);
        let wake = shared.proxy.clone();
        ctx.set_waker(Waker::new(move || {
            let _ = wake.send_event(Event::Wake);
        }));
        let desktop = !MOBILE && !cfg!(target_arch = "wasm32");
        let hidden = desktop && !options.visible;
        // A maximized window is not moved to the middle.
        let center =
            desktop && options.centered && options.position.is_none() && !options.fills_screen();
        View {
            key,
            decorations: options.decorations,
            applied_decorations: options.decorations,
            options,
            ctx,
            surface: None,
            cursor: CursorIcon::Default,
            transparent: false,
            click_through: false,
            edge: None,
            dialog_open: None,
            dialog_parent: Default::default(),
            appearance,
            modifiers: ModifiersState::empty(),
            shown: false,
            hidden,
            visible: !hidden,
            held: false,
            focus_on_show: false,
            center,
            maximize_button: None,
            hidden_at: None,
            parent: None,
            screen: None,
            animating: false,
            wake: None,
            last_frame: Instant::now(),
            ime: None,
            ime_area: None,
            ime_target: None,
            ime_handled: false,
            touch: Touch::default(),
            lifted: false,
            wheel_ended: None,
            minimized: false,
            rescaled: false,
            touched: false,
            attention: Asked::default(),
            #[cfg(target_os = "android")]
            insets_polled: (Instant::now(), Instant::now()),
            #[cfg(target_os = "android")]
            bars_dark: None,
            #[cfg(target_os = "android")]
            back_handled: None,
        }
    }

    pub(crate) fn window(&self) -> Option<&Arc<WinitWindow>> {
        self.surface.as_ref().map(|s| &s.window)
    }

    /// Physical pixels per logical interface pixel, including the zoom.
    pub(crate) fn input_scale(&self) -> f64 {
        self.window().map_or(1.0, |w| w.scale_factor()) * f64::from(self.ctx.zoom())
    }

    /// Keeps the logical pointer over the same physical pixel when zoom changes.
    pub(crate) fn rescale_pointer(&mut self, from: f32, to: f32) {
        if let Some((x, y)) = &mut self.ctx.input.pointer {
            let ratio = from / to;
            (*x, *y) = (*x * ratio, *y * ratio);
        }
    }

    pub(crate) fn redraw(&self) {
        if let Some(window) = self.window() {
            window.request_redraw();
        }
    }

    /// Whether the size the window has just taken came with a new scale and is to be drawn at
    /// once. Windows gives a window that size before it asks for a frame, and until one is drawn
    /// shows what the window held at the old scale, with the rest of it empty.
    pub(crate) fn draws_rescaled(&self) -> bool {
        cfg!(windows) && self.rescaled && self.shown
    }

    /// Re-reads the appearance and the text size, and updates the title bar.
    pub(crate) fn system_appearance_changed(&mut self) {
        let Some(window) = self.window().cloned() else {
            return;
        };
        self.ctx.set_system_dark(platform::system_dark(&window));
        self.ctx.set_system_text_scale(platform::text_scale(&window));
        window.set_theme(window_theme(self.appearance));
        window.request_redraw();
    }

    pub(crate) fn has_frame_clock(&self) -> bool {
        (self.surface.as_ref()).is_some_and(|s| s.native.has_frame_clock())
    }

    /// Whether the content extends into the title bar, which a window has only with decorations.
    pub(crate) fn integrated(&self) -> bool {
        self.options.integrated_title_bar && self.decorations
    }

    /// Whether the window has the system's title bar and border. Windows shows a `transparent`
    /// window, which keeps alpha, from a bitmap that covers all of it.
    pub(crate) fn decorated(&self, transparent: bool) -> bool {
        self.decorations && !(cfg!(windows) && transparent)
    }

    /// Whether the window keeps the system's sizing frame outside its content: on Windows, one
    /// without decorations that the user may resize, unless it keeps alpha.
    pub(crate) fn has_sizing_frame(&self, transparent: bool) -> bool {
        cfg!(windows) && !self.decorations && self.options.resizable && !transparent
    }

    /// Created invisible; shown after the first frame. `transparent` tells whether the window
    /// is to keep alpha; `app_id` identifies the application, if the options set it.
    #[cfg_attr(
        not(all(unix, not(any(target_vendor = "apple", target_os = "android")))),
        allow(unused_variables)
    )]
    pub(crate) fn attributes(
        &self,
        event_loop: &ActiveEventLoop,
        transparent: bool,
        app_id: Option<&str>,
    ) -> winit::window::WindowAttributes {
        let options = &self.options;
        let mut attributes = WinitWindow::default_attributes()
            .with_title(options.title.clone())
            .with_resizable(options.resizable)
            .with_decorations(self.decorated(transparent))
            // Windows needs no transparency from winit for its bitmap.
            .with_transparent(transparent && !cfg!(windows))
            .with_active(options.focused)
            .with_visible(false)
            .with_theme(window_theme(self.appearance))
            .with_window_level(window_level(options.always_on_top));
        if let Some((w, h)) = options.min_size {
            attributes = attributes.with_min_inner_size(LogicalSize::new(w, h));
        }
        if let Some((w, h)) = options.max_size {
            attributes = attributes.with_max_inner_size(LogicalSize::new(w, h));
        }
        // A window with a sizing frame fills the screen once it has the frame, to come back to it.
        if !self.has_sizing_frame(transparent) {
            if options.fullscreen {
                attributes = attributes.with_fullscreen(Some(Fullscreen::Borderless(None)));
            } else if options.fills_screen() {
                attributes = attributes.with_maximized(true);
            }
        }
        let icon = options.icon.as_ref().and_then(|icon| {
            let (w, h) = icon.size();
            winit::window::Icon::from_rgba(icon.rgba().to_vec(), w, h).ok()
        });
        attributes = attributes.with_window_icon(icon);
        // Mobile windows fill the screen.
        if !MOBILE {
            let (w, h) = options.size;
            attributes = attributes.with_inner_size(LogicalSize::new(w, h));
            if let Some((x, y)) = options.position {
                let (monitors, primary) = (
                    event_loop.available_monitors(),
                    event_loop.primary_monitor(),
                );
                attributes =
                    attributes.with_position(screens::position_at(monitors, primary, (x, y)));
            }
        }
        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::WindowAttributesExtMacOS;
            if self.integrated() {
                attributes = attributes
                    .with_titlebar_transparent(true)
                    .with_fullsize_content_view(true)
                    .with_title_hidden(true);
            }
            // The system would draw a shadow around what the first frame showed.
            attributes = attributes.with_has_shadow(!transparent);
        }
        #[cfg(windows)]
        {
            use winit::platform::windows::WindowAttributesExtWindows;
            // The window takes drops of its own, which also tell where the pointer is.
            attributes =
                attributes.with_skip_taskbar(options.skip_taskbar).with_drag_and_drop(false);
        }
        #[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
        {
            // Both the Wayland and the X11 name. X11 would take the executable's without one, so
            // Wayland takes it too.
            use winit::platform::wayland::WindowAttributesExtWayland;
            let executable = || {
                let path = std::env::args_os().next()?;
                Some(std::path::Path::new(&path).file_name()?.to_str()?.to_owned())
            };
            if let Some(id) = app_id.map(str::to_owned).or_else(executable) {
                attributes = attributes.with_name(id.clone(), id);
            }
        }
        #[cfg(target_arch = "wasm32")]
        let attributes = platform::web::attach(attributes, options.canvas.as_deref());
        attributes
    }

    /// The result, chosen paths, empty if cancelled, or `None` if the dialog could not be shown, is
    /// read next frame by `Ui::file_dialog_outcome`.
    pub(crate) fn file_dialog_closed(
        &mut self,
        request: &Arc<Id>,
        paths: Option<Vec<PathBuf>>,
        trace: bool,
    ) {
        let Some(id) = finish_file_dialog(&mut self.dialog_open, request) else {
            return;
        };
        self.dialog_parent = Default::default();
        if trace {
            match &paths {
                Some(paths) => eprintln!("fui: file dialog closed, {} paths", paths.len()),
                None => eprintln!("fui: file dialog unavailable"),
            }
        }
        match paths {
            Some(paths) => self.ctx.input.file_dialog = Some((id, paths)),
            None => self.ctx.input.file_dialog_unavailable = Some(id),
        }
        self.touched = true;
        self.redraw();
    }

    /// Hands the drag of `out`, which the pointer held down began, to the system.
    pub(crate) fn start_drag_out(
        &mut self,
        window: &Arc<winit::window::Window>,
        out: &DragOut,
        shared: &Shared,
    ) {
        // The pointer is in the interface's pixels; the system takes those of the window.
        let zoom = self.ctx.zoom();
        let at = self.ctx.input.pointer.map_or((0.0, 0.0), |(x, y)| (x * zoom, y * zoom));
        let (proxy, key) = (shared.proxy.clone(), self.key);
        let done = move |end| {
            let _ = proxy.send_event(Event::DragOut(key, end));
        };
        #[cfg(any(windows, target_os = "macos"))]
        let started = {
            let theme = *self.ctx.theme();
            let scale = window.scale_factor() as f32;
            let image = drag_image(&out.label(), theme, &self.options.fonts, scale, zoom);
            platform::drag_out(window, out, image.as_ref(), at, Box::new(done))
        };
        #[cfg(not(any(windows, target_os = "macos")))]
        let started = {
            let _ = (window, out, at, done);
            false
        };
        // The release belongs to the system now, which keeps the pointer until it ends.
        self.ctx.input.down = false;
        if !started {
            self.drag_out_ended(DragEnd::Cancelled);
        }
    }

    /// A drag out of the window ended, which the interface reads in its next frame.
    pub(crate) fn drag_out_ended(&mut self, end: DragEnd) {
        self.ctx.input.drag_ended = Some(end);
        self.touched = true;
        self.redraw();
    }
}
