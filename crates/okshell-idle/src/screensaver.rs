//! Serves `org.freedesktop.ScreenSaver`, which apps such as browsers and video
//! players use to block idle.

use crate::manager::Event;
use anyhow::{Context, Result};
use futures::StreamExt;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::{mpsc, watch};
use tracing::{info, warn};
use zbus::fdo::{DBusProxy, RequestNameFlags, RequestNameReply};
use zbus::message::Header;
use zbus::{Connection, interface};

const NAME: &str = "org.freedesktop.ScreenSaver";
/// Apps use either of these.
const PATHS: [&str; 2] = ["/org/freedesktop/ScreenSaver", "/ScreenSaver"];

/// The apps blocking idle right now.
#[derive(Default)]
struct Blockers {
    last_cookie: u32,
    /// The bus name of the app holding each cookie.
    owners: HashMap<u32, String>,
}

impl Blockers {
    fn add(&mut self, owner: &str) -> u32 {
        // Zero is left out, since some apps take it to mean "none".
        loop {
            self.last_cookie = self.last_cookie.wrapping_add(1);
            if self.last_cookie != 0 && !self.owners.contains_key(&self.last_cookie) {
                break;
            }
        }
        self.owners.insert(self.last_cookie, owner.to_owned());
        self.last_cookie
    }

    /// Apps can only release their own cookies.
    fn remove(&mut self, cookie: u32, owner: &str) {
        if self.owners.get(&cookie).is_some_and(|o| o == owner) {
            self.owners.remove(&cookie);
        }
    }

    fn remove_owner(&mut self, owner: &str) {
        self.owners.retain(|_, o| o != owner);
    }
}

#[derive(Clone)]
struct ScreenSaver {
    blockers: Arc<Mutex<Blockers>>,
    events: mpsc::UnboundedSender<Event>,
}

impl ScreenSaver {
    /// Changes the blockers and reports it if that starts or stops blocking.
    fn update<T>(&self, change: impl FnOnce(&mut Blockers) -> T) -> T {
        let mut blockers = self.blockers.lock().unwrap_or_else(|e| e.into_inner());
        let was_blocked = !blockers.owners.is_empty();
        let result = change(&mut blockers);
        let blocked = !blockers.owners.is_empty();
        if blocked != was_blocked {
            // Sent under the lock, so reports can't arrive out of order.
            let _ = self.events.send(Event::Blocked(blocked));
        }
        result
    }
}

#[interface(name = "org.freedesktop.ScreenSaver")]
impl ScreenSaver {
    fn inhibit(
        &self,
        application_name: &str,
        reason_for_inhibit: &str,
        #[zbus(header)] header: Header<'_>,
    ) -> zbus::fdo::Result<u32> {
        let sender = header
            .sender()
            .ok_or_else(|| zbus::fdo::Error::Failed("no sender".into()))?;
        info!(
            app = application_name,
            reason = reason_for_inhibit,
            "idle blocked"
        );
        Ok(self.update(|b| b.add(sender.as_str())))
    }

    fn un_inhibit(&self, cookie: u32, #[zbus(header)] header: Header<'_>) {
        if let Some(sender) = header.sender() {
            self.update(|b| b.remove(cookie, sender.as_str()));
        }
    }
}

/// Serves the interface while `enabled`. `conflict` is set while another
/// program has the name, and cleared when OkShell gets it.
pub(crate) async fn run(
    mut enabled: watch::Receiver<bool>,
    events: mpsc::UnboundedSender<Event>,
    conflict: watch::Sender<bool>,
) -> Result<()> {
    if enabled.wait_for(|on| *on).await.is_err() {
        return Ok(());
    }

    let service = ScreenSaver {
        blockers: Arc::default(),
        events,
    };
    let conn = Connection::session().await?;
    for path in PATHS {
        conn.object_server().at(path, service.clone()).await?;
    }
    let bus = DBusProxy::new(&conn).await?;
    let mut owner_changes = bus.receive_name_owner_changed().await?;
    let mut acquired = bus.receive_name_acquired().await?;

    enabled.mark_changed();
    loop {
        tokio::select! {
            changed = enabled.changed() => {
                if changed.is_err() {
                    return Ok(());
                }
                if *enabled.borrow_and_update() {
                    // Without DO_NOT_QUEUE, OkShell gets the name as soon as
                    // the other program stops.
                    let reply = conn
                        .request_name_with_flags(NAME, RequestNameFlags::empty())
                        .await?;
                    let taken = reply == RequestNameReply::InQueue;
                    if taken {
                        warn!("another program is managing idle, it should be stopped");
                    }
                    conflict.send_replace(taken);
                } else {
                    conn.release_name(NAME).await?;
                    conflict.send_replace(false);
                    service.update(|b| b.owners.clear());
                }
            }
            signal = acquired.next() => {
                let signal = signal.context("lost the session bus")?;
                if signal.args()?.name.as_str() == NAME {
                    conflict.send_replace(false);
                }
            }
            // Apps that quit or crash don't release their cookies.
            signal = owner_changes.next() => {
                let signal = signal.context("lost the session bus")?;
                let args = signal.args()?;
                if args.new_owner.is_none() {
                    service.update(|b| b.remove_owner(args.name.as_str()));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_owner_releases_a_cookie() {
        let mut blockers = Blockers::default();
        let cookie = blockers.add(":1.1");
        blockers.remove(cookie, ":1.2");
        assert_eq!(blockers.owners.len(), 1);
        blockers.remove(cookie, ":1.1");
        assert!(blockers.owners.is_empty());
    }

    #[test]
    fn leaving_the_bus_releases_all_of_an_apps_cookies() {
        let mut blockers = Blockers::default();
        blockers.add(":1.1");
        blockers.add(":1.1");
        let other = blockers.add(":1.2");
        blockers.remove_owner(":1.1");
        assert_eq!(blockers.owners.keys().collect::<Vec<_>>(), [&other]);
    }

    #[test]
    fn cookies_are_never_zero_or_reused() {
        let mut blockers = Blockers::default();
        let first = blockers.add(":1.1");
        blockers.last_cookie = u32::MAX;
        let second = blockers.add(":1.1");
        assert_ne!(second, 0);
        assert_ne!(second, first);
    }
}
