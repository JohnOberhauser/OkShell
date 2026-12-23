//! Suspending and hibernating, always behind the lock screen.

use crate::session_lock::session_lock;
use relm4::gtk::glib;
use std::cell::{Cell, RefCell};
use std::process::Stdio;
use std::rc::Rc;
use std::time::Duration;
use tokio::process::Command;
use tokio::sync::oneshot;
use tracing::{error, warn};
use zbus::{Connection, proxy};

/// Time for the lock screen to fade in, so the desktop isn't visible for a
/// moment on wake.
const LOCK_FADE: Duration = Duration::from_millis(500);

#[proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait LoginManager {
    fn can_suspend(&self) -> zbus::Result<String>;
    fn can_hibernate(&self) -> zbus::Result<String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SleepAction {
    Suspend,
    Hibernate,
}

impl SleepAction {
    pub fn icon_name(self) -> &'static str {
        match self {
            Self::Suspend => "system-suspend-symbolic",
            Self::Hibernate => "system-hibernate-symbolic",
        }
    }

    fn verb(self) -> &'static str {
        match self {
            Self::Suspend => "suspend",
            Self::Hibernate => "hibernate",
        }
    }

    /// Whether this can be offered to the user.
    ///
    /// Only a plain "yes" counts. "challenge" needs a password, and that prompt
    /// would be stuck behind the lock screen.
    pub async fn is_available(self) -> bool {
        let answer = async {
            let manager = LoginManagerProxy::new(&Connection::system().await?).await?;
            match self {
                Self::Suspend => manager.can_suspend().await,
                Self::Hibernate => manager.can_hibernate().await,
            }
        };
        match answer.await {
            Ok(answer) => answer == "yes",
            Err(e) => {
                warn!(error = %e, action = self.verb(), "cannot ask logind about sleep support");
                false
            }
        }
    }
}

thread_local! {
    static IN_PROGRESS: Cell<bool> = const { Cell::new(false) };
}

/// Lock the session, then sleep. Stays awake if the session can't be locked.
///
/// Must be called on the GTK main thread.
pub fn lock_and_sleep(action: SleepAction) {
    if IN_PROGRESS.replace(true) {
        return;
    }
    glib::spawn_future_local(async move {
        if lock_for_sleep().await {
            // tokio's process needs its runtime, which the main thread isn't in.
            if let Err(e) = relm4::spawn(run_systemctl(action.verb())).await {
                error!(error = %e, "sleep task failed");
            }
        } else {
            error!(
                action = action.verb(),
                "not sleeping, the session couldn't be locked"
            );
        }
        IN_PROGRESS.set(false);
    });
}

/// Lock the session and wait until the lock screen covers the desktop, so it's
/// safe to sleep. Returns whether the session is locked.
///
/// Must be called on the GTK main thread.
pub async fn lock_for_sleep() -> bool {
    let locked = lock_and_wait().await;
    if locked {
        glib::timeout_future(LOCK_FADE).await;
    }
    locked
}

/// Lock the session and wait for the compositor to confirm it.
async fn lock_and_wait() -> bool {
    let lock = session_lock();
    if lock.is_locked() {
        return true;
    }

    let (tx, rx) = oneshot::channel();
    let tx = Rc::new(RefCell::new(Some(tx)));
    let report = move |locked: bool| {
        if let Some(tx) = tx.borrow_mut().take() {
            let _ = tx.send(locked);
        }
    };
    let on_failed = report.clone();
    let handlers = [
        lock.connect_locked(move |_| report(true)),
        lock.connect_failed(move |_| on_failed(false)),
    ];

    let locked = lock.lock() && rx.await.unwrap_or(false);

    for handler in handlers {
        glib::prelude::ObjectExt::disconnect(&lock, handler);
    }
    locked
}

async fn run_systemctl(verb: &'static str) {
    let result = Command::new("systemctl")
        .arg(verb)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .await;

    match result {
        Ok(out) if out.status.success() => {}
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr);
            error!(status = %out.status, stderr = %stderr.trim(), "systemctl {verb} failed");
        }
        Err(e) => error!(error = %e, "failed to execute systemctl {verb}"),
    }
}
