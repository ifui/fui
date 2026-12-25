//! The harness: an app, its interface state and what it draws into, with a clock of their own.

mod keyboard;
mod pointer;
mod pointer_button;
mod query;
mod setup;
mod shots;
mod time;

use std::time::Instant;

use fui::{App, Context, FontSet, FrameOutput, Length, Offscreen, TextAntialias};

pub use setup::Setup;

/// An app running without a window, for a test to drive.
///
/// It is created with its first frame drawn. A test then finds widgets by role and name, as
/// assistive technology does, and acts on them with the pointer and the keyboard, as a user does.
///
/// Each action draws the frames its input takes, a click one for the press and one for the
/// release, and returns what the last of them asked of the window. A frame rebuilds the
/// interface until it is stable, so what an action leads to is there when it returns.
///
/// Time is the harness's own: it starts when the harness is created and passes only in
/// [`advance`](Harness::advance) and [`settle`](Harness::settle), so a test runs the same on a
/// fast machine and a slow one.
///
/// # Examples
///
/// ```
/// use fui::{App, Ui};
/// use fui_test::{Harness, Role};
///
/// struct Counter(u32);
///
/// impl App for Counter {
///     fn ui(&mut self, ui: &mut Ui<'_>) {
///         if ui.button("Add one").clicked() {
///             self.0 += 1;
///         }
///         ui.text(format!("Count {}", self.0));
///     }
/// }
///
/// let mut harness = Harness::new(Counter(0));
/// harness.click(Role::Button, "Add one");
/// assert_eq!(harness.app.0, 1);
/// assert!(harness.find(Role::Label, "Count 1").is_some());
/// ```
pub struct Harness<A: App> {
    /// The app, to read what the interface did to it. After changing it, draw a
    /// [`frame`](Harness::frame).
    pub app: A,
    /// The state of the interface, for what the harness has no method for: input a window
    /// reports that is set in [`ctx.input`](Context::input) before a [`frame`](Harness::frame),
    /// such as a touch or files dropped, the theme, the language. A theme set here brings its
    /// transitions with it.
    pub ctx: Context,
    target: Offscreen,
    size: (f32, f32),
    scale: f32,
    fonts: FontSet,
    now: Instant,
    /// What the last frame returned.
    output: FrameOutput,
}

impl<A: App> Harness<A> {
    /// Runs `app` with the default [`Setup`].
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.text("Hello");
    /// #     }
    /// # }
    /// let harness = Harness::new(Hello);
    /// assert!(harness.find(Role::Label, "Hello").is_some());
    /// ```
    pub fn new(app: A) -> Harness<A> {
        Harness::with(Setup::new(), app)
    }

    /// Runs `app` as `setup` says.
    ///
    /// # Panics
    ///
    /// Panics when the fonts of the setup hold no usable font.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Setup};
    ///
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.text("Hello");
    /// #     }
    /// # }
    /// let harness = Harness::with(Setup::new().size(480, 320), Hello);
    /// assert_eq!(harness.snapshot().width, 480);
    /// ```
    pub fn with(setup: Setup, app: A) -> Harness<A> {
        let Setup {
            size,
            scale,
            mut theme,
            fonts,
            motion,
        } = setup;
        if !motion {
            theme.motion = 0.0;
        }
        let mut ctx = Context::new(theme);
        // The system's setting differs from one machine to another.
        ctx.set_text_antialias(TextAntialias::Grayscale);
        let (mut app, mut target, now) = (app, target(size, scale, &fonts), Instant::now());
        ctx.input.time = Some(now);
        let output = ctx.frame(&mut target, &mut app);
        Harness {
            app,
            ctx,
            target,
            size,
            scale,
            fonts,
            now,
            output,
        }
    }

    /// Draws a frame, at the time the clock stands at: after changing [`app`](Harness::app) or
    /// input in [`ctx`](Harness::ctx), or for the frame after an action's.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Counter(u32);
    /// # impl fui::App for Counter {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.text(format!("Count {}", self.0));
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Counter(0));
    /// harness.app.0 = 5;
    /// harness.frame();
    /// assert!(harness.find(Role::Label, "Count 5").is_some());
    /// ```
    pub fn frame(&mut self) -> FrameOutput {
        self.ctx.input.time = Some(self.now);
        self.output = self.ctx.frame(&mut self.target, &mut self.app);
        self.output.clone()
    }

    /// The time the harness's clock stands at: the time of the last frame, and of the next
    /// until the clock is moved.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Toolbar;
    /// # impl fui::App for Toolbar {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.button("Save").tooltip("Writes the file");
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Toolbar);
    /// let start = harness.now();
    /// // The interface asks to be drawn again when the tooltip is due.
    /// let due = harness.hover(Role::Button, "Save").wake.unwrap();
    /// assert!(due > start);
    /// harness.advance(Duration::from_secs(1));
    /// assert_eq!(harness.now(), start + Duration::from_secs(1));
    /// ```
    #[must_use]
    pub fn now(&self) -> Instant {
        self.now
    }

    /// What the last frame asked of the window, which the action that drew it returned too. Right
    /// after the harness is created it is the first frame's: the title an app sets as it starts,
    /// or a window it opens.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::Harness;
    ///
    /// # struct Editor;
    /// # impl fui::App for Editor {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.set_title("Untitled");
    /// #     }
    /// # }
    /// let harness = Harness::new(Editor);
    /// assert_eq!(harness.output().title.as_deref(), Some("Untitled"));
    /// ```
    #[must_use]
    pub fn output(&self) -> &FrameOutput {
        &self.output
    }

    /// Resizes the window to `width` × `height` logical pixels and draws a frame, as when a user
    /// drags its edge.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.button("Save").w_fill();
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Hello);
    /// let wide = harness.get(Role::Button, "Save").rect().w;
    /// harness.resize(400, 600);
    /// assert_eq!(harness.get(Role::Button, "Save").rect().w, wide - 400.0);
    /// ```
    pub fn resize(&mut self, width: impl Length, height: impl Length) -> FrameOutput {
        self.size = (width.px(), height.px());
        // The state of the interface is in the context: a target holds only pixels.
        self.target = target(self.size, self.scale, &self.fonts);
        self.frame()
    }
}

/// A target of `size` logical pixels at `scale`, drawing with `fonts`.
fn target(size: (f32, f32), scale: f32, fonts: &FontSet) -> Offscreen {
    match Offscreen::with_fonts(size.0, size.1, scale, fonts) {
        Ok(target) => target,
        Err(problem) => panic!("the harness has nothing to draw with: {problem}"),
    }
}
