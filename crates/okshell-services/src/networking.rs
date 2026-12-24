//! NetworkManager's global networking switch (`nmcli networking on|off`) and
//! whether it considers us online.
//!
//! wayle-network doesn't expose these, so it talks to NetworkManager directly.

use futures::StreamExt;
use std::sync::Arc;
use tokio::sync::watch;
use tokio_stream::wrappers::WatchStream;
use tracing::warn;
use wayle_network::types::states::NMState;
use zbus::{Connection, proxy};

#[proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
trait NetworkManager {
    /// When false, NetworkManager deactivates every interface it manages.
    fn enable(&self, enable: bool) -> zbus::Result<()>;

    #[zbus(property)]
    fn networking_enabled(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;
}

pub struct NetworkingService {
    proxy: NetworkManagerProxy<'static>,
    enabled: watch::Sender<bool>,
    online: watch::Sender<bool>,
}

impl NetworkingService {
    pub async fn new() -> zbus::Result<Arc<Self>> {
        let connection = Connection::system().await?;
        let proxy = NetworkManagerProxy::new(&connection).await?;
        let initial = proxy.networking_enabled().await?;
        let (enabled, _) = watch::channel(initial);
        let (online, _) = watch::channel(is_online(proxy.state().await?));

        let service = Arc::new(Self {
            proxy,
            enabled,
            online,
        });

        let monitor = service.clone();
        tokio::spawn(async move {
            let mut changes = monitor.proxy.receive_networking_enabled_changed().await;
            while let Some(change) = changes.next().await {
                match change.get().await {
                    Ok(value) => set_if_changed(&monitor.enabled, value),
                    Err(err) => warn!(error = %err, "cannot read NetworkingEnabled"),
                }
            }
        });

        let monitor = service.clone();
        tokio::spawn(async move {
            let mut changes = monitor.proxy.receive_state_changed().await;
            while let Some(change) = changes.next().await {
                match change.get().await {
                    Ok(state) => set_if_changed(&monitor.online, is_online(state)),
                    Err(err) => warn!(error = %err, "cannot read NetworkManager's state"),
                }
            }
        });

        Ok(service)
    }

    /// Whether networking as a whole is on.
    pub fn enabled(&self) -> bool {
        *self.enabled.borrow()
    }

    /// Yields the current value, then every change.
    pub fn watch(&self) -> WatchStream<bool> {
        WatchStream::new(self.enabled.subscribe())
    }

    /// Yields every change in whether NetworkManager has full internet access,
    /// starting with the next one.
    pub fn watch_online_changes(&self) -> WatchStream<bool> {
        WatchStream::from_changes(self.online.subscribe())
    }

    pub async fn set_enabled(&self, enabled: bool) -> zbus::Result<()> {
        self.proxy.enable(enabled).await
    }
}

/// `ConnectedGlobal` excludes captive portals that haven't been signed in to,
/// when NetworkManager's connectivity check is on.
fn is_online(state: u32) -> bool {
    NMState::from_u32(state) == NMState::ConnectedGlobal
}

fn set_if_changed(sender: &watch::Sender<bool>, value: bool) {
    sender.send_if_modified(|current| {
        let changed = *current != value;
        *current = value;
        changed
    });
}
