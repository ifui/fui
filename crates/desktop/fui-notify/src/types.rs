//! 通知的数据类型：通知内容、权限与错误。

/// A notification: a title and an optional body. Show it with [`Notifications::send`](crate::Notifications::send).
///
/// # Examples
///
/// ```
/// use fui_notify::Notification;
///
/// let notification = Notification::new("Approval needed").body("Run the migration?");
/// assert_eq!(notification.title, "Approval needed");
/// assert_eq!(notification.body.as_deref(), Some("Run the migration?"));
/// assert!(!notification.show_in_front);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Notification {
    /// The first line, in bold on most systems.
    pub title: String,
    /// The text below the title. `None` shows the title alone.
    pub body: Option<String>,
    /// Whether to show it while the application is in front. See
    /// [`Notification::show_in_front`].
    pub show_in_front: bool,
    /// Whether to show it without the system's sound.
    pub silent: bool,
}

impl Notification {
    /// Creates a notification with a title.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_notify::Notification;
    ///
    /// let notification = Notification::new("Review requested");
    /// assert_eq!(notification.body, None);
    /// ```
    pub fn new(title: impl Into<String>) -> Notification {
        Notification {
            title: title.into(),
            body: None,
            show_in_front: false,
            silent: false,
        }
    }

    /// Sets the text below the title.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_notify::Notification;
    ///
    /// let notification = Notification::new("Review requested").body("src/main.rs, 12 lines");
    /// assert_eq!(notification.body.as_deref(), Some("src/main.rs, 12 lines"));
    /// ```
    #[must_use]
    pub fn body(mut self, body: impl Into<String>) -> Notification {
        self.body = Some(body.into());
        self
    }

    /// Sets whether to show the notification while the application is in front.
    ///
    /// Off by default: the window in front already shows what the notification would say, so
    /// interrupting with a banner repeats it. macOS and iOS then do not show it at all, and
    /// Windows does not post it while a window of the process is in the foreground. Linux
    /// notification servers decide for themselves and usually show it.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_notify::Notification;
    ///
    /// let notification = Notification::new("Build finished").show_in_front(true);
    /// assert!(notification.show_in_front);
    /// ```
    #[must_use]
    pub fn show_in_front(mut self, show_in_front: bool) -> Notification {
        self.show_in_front = show_in_front;
        self
    }

    /// Sets whether to show the notification without the system's sound.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_notify::Notification;
    ///
    /// let notification = Notification::new("Sync finished").silent(true);
    /// assert!(notification.silent);
    /// ```
    #[must_use]
    pub fn silent(mut self, silent: bool) -> Notification {
        self.silent = silent;
        self
    }
}

/// Whether the application may show notifications. See [`Notifications::permission`](crate::Notifications::permission).
///
/// # Examples
///
/// ```no_run
/// use fui_notify::{Notifications, Permission};
///
/// # let notifications = Notifications::new("Console", fui::Waker::new(|| {})).unwrap();
/// let hint = match notifications.permission() {
///     Permission::Granted => "Notifications are on.",
///     Permission::Denied => "Notifications are off in the system settings.",
///     _ => "You will be asked for permission at the first notification.",
/// };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Permission {
    /// Notifications may be shown, including quietly delivered ones on macOS and iOS.
    Granted,
    /// The user or a policy turned notifications off; [`Notifications::send`](crate::Notifications::send) fails.
    Denied,
    /// The user has not been asked yet (macOS and iOS).
    Undetermined,
}

/// Why a notification could not be shown.
///
/// # Examples
///
/// ```no_run
/// use fui_notify::{Error, Notification, Notifications};
///
/// # let notifications = Notifications::new("Console", fui::Waker::new(|| {})).unwrap();
/// if let Err(error) = notifications.send("task-42", Notification::new("Approval needed")) {
///     let message = match error {
///         Error::Denied => "Turn on notifications in the system settings.".to_owned(),
///         error => error.to_string(),
///     };
///     eprintln!("{message}");
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The platform has no supported notification service: Android and the web.
    Unsupported,
    /// On macOS, the program does not run from an app bundle with a bundle identifier, which the
    /// system requires. Package it as described in the notifications guide.
    NotBundled,
    /// The user or a policy turned notifications off for the application.
    Denied,
    /// The notification service cannot be reached, with the reason.
    Unavailable(String),
    /// The notification service reported an error, with its message.
    System(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Unsupported => f.write_str("notifications are not supported on this platform"),
            Error::NotBundled => f.write_str(
                "notifications need the application to run from an app bundle with a bundle \
                 identifier",
            ),
            Error::Denied => f.write_str("notifications are turned off for this application"),
            Error::Unavailable(reason) => {
                write!(f, "the notification service is unavailable: {reason}")
            }
            Error::System(message) => write!(f, "the notification service failed: {message}"),
        }
    }
}

impl std::error::Error for Error {}
