//! NetworkManager's global networking switch (`nmcli networking on|off`).
//!
//! wayle-network doesn't expose this, so it talks to NetworkManager directly.

use futures::StreamExt;
use std::sync::Arc;
use tokio::sync::watch;
use tokio_stream::wrappers::WatchStream;
use tracing::warn;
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
}

pub struct NetworkingService {
    proxy: NetworkManagerProxy<'static>,
    enabled: watch::Sender<bool>,
}

impl NetworkingService {
    pub async fn new() -> zbus::Result<Arc<Self>> {
        let connection = Connection::system().await?;
        let proxy = NetworkManagerProxy::new(&connection).await?;
        let initial = proxy.networking_enabled().await?;
        let (enabled, _) = watch::channel(initial);

        let service = Arc::new(Self { proxy, enabled });

        let monitor = service.clone();
        tokio::spawn(async move {
            let mut changes = monitor.proxy.receive_networking_enabled_changed().await;
            while let Some(change) = changes.next().await {
                match change.get().await {
                    Ok(value) => {
                        monitor.enabled.send_if_modified(|current| {
                            let changed = *current != value;
                            *current = value;
                            changed
                        });
                    }
                    Err(err) => warn!(error = %err, "cannot read NetworkingEnabled"),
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

    pub async fn set_enabled(&self, enabled: bool) -> zbus::Result<()> {
        self.proxy.enable(enabled).await
    }
}
