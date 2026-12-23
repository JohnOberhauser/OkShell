//! Follows logind: lock requests, and the system going to sleep and waking up.

use crate::manager::Event;
use anyhow::{Context, Result};
use futures::StreamExt;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};
use tracing::{info, warn};
use zbus::{Connection, OwnedFd, OwnedObjectPath, proxy};

/// Longest wait for the session to lock before sleep. logind has its own limit
/// (`InhibitDelayMaxSec`, 5 seconds by default) and sleeps after that anyway.
const LOCK_TIMEOUT: Duration = Duration::from_secs(10);

#[proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait LoginManager {
    fn get_session(&self, session_id: &str) -> zbus::Result<OwnedObjectPath>;
    fn inhibit(&self, what: &str, who: &str, why: &str, mode: &str) -> zbus::Result<OwnedFd>;
    #[zbus(signal)]
    fn prepare_for_sleep(&self, start: bool) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.freedesktop.login1.Session",
    default_service = "org.freedesktop.login1"
)]
trait LoginSession {
    #[zbus(signal)]
    fn lock(&self) -> zbus::Result<()>;
}

/// Reports logind's signals while `enabled`, and holds back sleep until the
/// session is locked.
pub(crate) async fn run(
    mut enabled: watch::Receiver<bool>,
    events: mpsc::UnboundedSender<Event>,
) -> Result<()> {
    if enabled.wait_for(|on| *on).await.is_err() {
        return Ok(());
    }

    follow(&Connection::system().await?, enabled, events).await
}

pub(crate) async fn follow(
    conn: &Connection,
    mut enabled: watch::Receiver<bool>,
    events: mpsc::UnboundedSender<Event>,
) -> Result<()> {
    let manager = LoginManagerProxy::new(conn).await?;
    let mut sleep_signals = manager.receive_prepare_for_sleep().await?;
    let session = LoginSessionProxy::builder(conn)
        .path(session_path(&manager).await?)
        .build()
        .await?;
    let mut lock_signals = session.receive_lock().await?;

    // Sleep waits for as long as this is held.
    let mut delay = None;
    enabled.mark_changed();

    loop {
        tokio::select! {
            changed = enabled.changed() => {
                if changed.is_err() {
                    return Ok(());
                }
                if !*enabled.borrow_and_update() {
                    delay = None;
                } else if delay.is_none() {
                    delay = delay_sleep(&manager).await;
                }
            }
            signal = lock_signals.next() => {
                signal.context("lost the connection to logind")?;
                if *enabled.borrow() {
                    let _ = events.send(Event::LockRequested);
                }
            }
            signal = sleep_signals.next() => {
                let signal = signal.context("lost the connection to logind")?;
                let on = *enabled.borrow();
                if signal.args()?.start {
                    if on {
                        let (ready, wait) = oneshot::channel();
                        let _ = events.send(Event::PreparingForSleep(ready));
                        if tokio::time::timeout(LOCK_TIMEOUT, wait).await.is_err() {
                            warn!("going to sleep before the session was locked");
                        }
                    }
                    delay = None;
                } else {
                    let _ = events.send(Event::Woke);
                    if on {
                        delay = delay_sleep(&manager).await;
                    }
                }
            }
        }
    }
}

/// The session OkShell runs in. "auto" finds the user's graphical session when
/// OkShell isn't part of one itself, as with a systemd user service.
async fn session_path(manager: &LoginManagerProxy<'_>) -> Result<OwnedObjectPath> {
    if let Ok(id) = std::env::var("XDG_SESSION_ID")
        && let Ok(path) = manager.get_session(&id).await
    {
        return Ok(path);
    }
    manager
        .get_session("auto")
        .await
        .context("cannot find the login session")
}

async fn delay_sleep(manager: &LoginManagerProxy<'_>) -> Option<OwnedFd> {
    match manager
        .inhibit("sleep", "OkShell", "Lock the session before sleep", "delay")
        .await
    {
        Ok(fd) => {
            info!("the session will be locked before sleep");
            Some(fd)
        }
        Err(e) => {
            warn!(error = %e, "cannot delay sleep, the session may not be locked in time");
            None
        }
    }
}
