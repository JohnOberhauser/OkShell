use std::sync::{Arc, Weak};

use futures::stream::BoxStream;
use tokio_stream::{StreamExt, StreamMap};
use tokio_util::sync::CancellationToken;
use tracing::{debug, warn};
use wayle_core::Property;
use wayle_traits::ModelMonitoring;
use zbus::{Connection, OwnedObjectPath};

use super::{WireGuard, WireGuardTunnel};
use crate::{
    core::{config::ip4_config::Ip4Config, settings_connection::ConnectionSettings},
    error::Error,
    proxy::{
        active_connection::ConnectionActiveProxy, devices::DeviceProxy,
        manager::NetworkManagerProxy,
    },
    types::states::{NMActiveConnectionState, NetworkStatus},
};

impl ModelMonitoring for WireGuard {
    type Error = Error;

    async fn start_monitoring(self: Arc<Self>) -> Result<(), Self::Error> {
        let Some(ref cancellation_token) = self.cancellation_token else {
            return Err(Error::MissingCancellationToken);
        };

        let nm_proxy = NetworkManagerProxy::new(&self.zbus_connection)
            .await
            .map_err(Error::DbusError)?;

        refresh_tunnels(&self, &nm_proxy).await;

        let cancel_token = cancellation_token.clone();
        let weak_self = Arc::downgrade(&self);
        let profiles = self.settings.connections.clone();

        tokio::spawn(async move {
            monitor_wireguard(weak_self, nm_proxy, profiles, cancel_token).await;
        });

        Ok(())
    }
}

async fn monitor_wireguard(
    weak_wg: Weak<WireGuard>,
    nm_proxy: NetworkManagerProxy<'static>,
    profiles: Property<Vec<ConnectionSettings>>,
    cancellation_token: CancellationToken,
) {
    let mut active_connections_changed = nm_proxy.receive_active_connections_changed().await;
    let mut profiles_changed = profiles.watch();
    // The list of active connections doesn't change when one of them goes from
    // connecting to connected, so each one's state is watched as well.
    let mut states_changed: StreamMap<OwnedObjectPath, BoxStream<'static, ()>> = StreamMap::new();

    loop {
        tokio::select! {
            _ = cancellation_token.cancelled() => {
                debug!("WireGuard monitoring cancelled");
                return;
            }
            Some(_) = active_connections_changed.next() => {}
            Some(_) = profiles_changed.next() => {}
            Some(_) = states_changed.next(), if !states_changed.is_empty() => {}
            else => return,
        }

        let Some(wg) = weak_wg.upgrade() else {
            return;
        };

        let active = refresh_tunnels(&wg, &nm_proxy).await;

        let stale: Vec<OwnedObjectPath> = states_changed
            .keys()
            .filter(|path| !active.iter().any(|connection| connection.path == **path))
            .cloned()
            .collect();
        for path in stale {
            states_changed.remove(&path);
        }

        for ActiveConnection { path, proxy, .. } in active {
            if !states_changed.contains_key(&path) {
                let changes = proxy.receive_state_changed().await.map(|_| ());
                states_changed.insert(path, Box::pin(changes));
            }
        }
    }
}

struct ActiveConnection {
    path: OwnedObjectPath,
    uuid: String,
    proxy: ConnectionActiveProxy<'static>,
}

/// Brings the tunnel list in line with NetworkManager, keeping the tunnels that
/// still exist so that anything watching them sees the change.
///
/// Returns the active connections that belong to a tunnel.
async fn refresh_tunnels(
    wg: &WireGuard,
    nm_proxy: &NetworkManagerProxy<'_>,
) -> Vec<ActiveConnection> {
    let profiles = wg.saved_connections();
    let mut active = active_connections(&wg.zbus_connection, nm_proxy).await;
    active.retain(|connection| {
        profiles
            .iter()
            .any(|profile| profile.uuid.get() == connection.uuid)
    });

    let current = wg.tunnels.get();
    let mut tunnels = Vec::with_capacity(profiles.len());
    let mut changed = false;

    for profile in profiles {
        let existing = current
            .iter()
            .find(|tunnel| tunnel.profile.object_path == profile.object_path);
        let tunnel = existing
            .cloned()
            .unwrap_or_else(|| Arc::new(WireGuardTunnel::new(profile)));

        let uuid = tunnel.profile.uuid.get();
        let state = match active.iter().find(|connection| connection.uuid == uuid) {
            Some(connection) => TunnelState::fetch(&wg.zbus_connection, connection).await,
            None => TunnelState::inactive(),
        };
        changed |= state.apply(&tunnel);

        tunnels.push(tunnel);
    }

    // Tunnels compare by profile alone, so a change of state needs `replace`.
    if changed || tunnels != current {
        wg.tunnels.replace(tunnels);
    }

    active
}

async fn active_connections(
    connection: &Connection,
    nm_proxy: &NetworkManagerProxy<'_>,
) -> Vec<ActiveConnection> {
    let paths = nm_proxy.active_connections().await.unwrap_or_else(|err| {
        warn!(error = %err, "cannot read active connections");
        vec![]
    });

    let mut active = Vec::with_capacity(paths.len());
    for path in paths {
        // One that fails has been deactivated in the meantime.
        if let Ok(proxy) = ConnectionActiveProxy::new(connection, path.clone()).await
            && let Ok(uuid) = proxy.uuid().await
        {
            active.push(ActiveConnection { path, uuid, proxy });
        }
    }
    active
}

#[derive(PartialEq)]
struct TunnelState {
    active: bool,
    connectivity: NetworkStatus,
    ip4_address: Option<String>,
    interface_name: Option<String>,
    active_connection_path: Option<OwnedObjectPath>,
}

impl TunnelState {
    fn inactive() -> Self {
        Self {
            active: false,
            connectivity: NetworkStatus::Disconnected,
            ip4_address: None,
            interface_name: None,
            active_connection_path: None,
        }
    }

    async fn fetch(connection: &Connection, active: &ActiveConnection) -> Self {
        let connectivity = match active
            .proxy
            .state()
            .await
            .map(NMActiveConnectionState::from_u32)
        {
            Ok(NMActiveConnectionState::Activated) => NetworkStatus::Connected,
            Ok(NMActiveConnectionState::Activating) => NetworkStatus::Connecting,
            _ => NetworkStatus::Disconnected,
        };

        let mut state = Self {
            active: true,
            connectivity,
            active_connection_path: Some(active.path.clone()),
            ..Self::inactive()
        };

        if let Ok(devices) = active.proxy.devices().await
            && let Some(device_path) = devices.first()
            && let Ok(device_proxy) = DeviceProxy::new(connection, device_path.clone()).await
        {
            if let Ok(ip4_path) = device_proxy.ip4_config().await {
                state.ip4_address = Ip4Config::resolve_address(connection, ip4_path).await;
            }
            state.interface_name = device_proxy.interface().await.ok();
        }

        state
    }

    fn of(tunnel: &WireGuardTunnel) -> Self {
        Self {
            active: tunnel.active.get(),
            connectivity: tunnel.connectivity.get(),
            ip4_address: tunnel.ip4_address.get(),
            interface_name: tunnel.interface_name.get(),
            active_connection_path: tunnel.active_connection_path.get(),
        }
    }

    /// Updates the tunnel, and returns whether that changed anything.
    fn apply(self, tunnel: &WireGuardTunnel) -> bool {
        if self == Self::of(tunnel) {
            return false;
        }

        tunnel
            .active_connection_path
            .set(self.active_connection_path);
        tunnel.ip4_address.set(self.ip4_address);
        tunnel.interface_name.set(self.interface_name);
        tunnel.connectivity.set(self.connectivity);
        tunnel.active.set(self.active);
        true
    }
}
