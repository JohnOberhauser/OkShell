//! Runs the tunnel monitoring against a fake NetworkManager, over an in-process
//! connection.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::{collections::HashMap, sync::Arc, time::Duration};

use tokio_stream::StreamExt;
use tokio_util::sync::CancellationToken;
use wayle_traits::Reactive;
use zbus::{
    Connection, Guid, OwnedObjectPath, OwnedVariant, Variant,
    connection::{Builder, socket::Channel},
    interface,
    object_server::SignalEmitter,
};

use super::{LiveWireGuardParams, WireGuard, WireGuardTunnel};
use crate::{
    core::settings::{LiveSettingsParams, Settings},
    types::states::NetworkStatus,
};

const NM: &str = "/org/freedesktop/NetworkManager";
const SETTINGS: &str = "/org/freedesktop/NetworkManager/Settings";
const ACTIVE: &str = "/org/freedesktop/NetworkManager/ActiveConnection/1";
const DEVICE: &str = "/org/freedesktop/NetworkManager/Devices/1";

const ACTIVATING: u32 = 1;
const ACTIVATED: u32 = 2;

fn path(value: &str) -> OwnedObjectPath {
    OwnedObjectPath::try_from(value).unwrap()
}

fn profile_path(uuid: &str) -> String {
    format!("{SETTINGS}/{uuid}")
}

struct FakeManager {
    active: Vec<OwnedObjectPath>,
}

#[interface(name = "org.freedesktop.NetworkManager")]
impl FakeManager {
    #[zbus(property)]
    fn active_connections(&self) -> Vec<OwnedObjectPath> {
        self.active.clone()
    }
}

struct FakeSettings {
    connections: Vec<OwnedObjectPath>,
}

#[interface(name = "org.freedesktop.NetworkManager.Settings")]
impl FakeSettings {
    #[zbus(property)]
    fn connections(&self) -> Vec<OwnedObjectPath> {
        self.connections.clone()
    }

    #[zbus(signal)]
    async fn new_connection(
        emitter: &SignalEmitter<'_>,
        connection: OwnedObjectPath,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn connection_removed(
        emitter: &SignalEmitter<'_>,
        connection: OwnedObjectPath,
    ) -> zbus::Result<()>;
}

struct FakeProfile {
    uuid: String,
}

#[interface(name = "org.freedesktop.NetworkManager.Settings.Connection")]
impl FakeProfile {
    fn get_settings(&self) -> HashMap<String, HashMap<String, OwnedVariant>> {
        let text = |value: &str| Variant::from(value).try_to_owned().unwrap();
        HashMap::from([(
            String::from("connection"),
            HashMap::from([
                (String::from("id"), text(&self.uuid)),
                (String::from("uuid"), text(&self.uuid)),
                (String::from("type"), text("wireguard")),
            ]),
        )])
    }

    #[zbus(property)]
    fn unsaved(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn flags(&self) -> u32 {
        0
    }

    #[zbus(property)]
    fn filename(&self) -> String {
        String::new()
    }
}

struct FakeActive {
    uuid: String,
    state: u32,
}

#[interface(name = "org.freedesktop.NetworkManager.Connection.Active")]
impl FakeActive {
    #[zbus(property)]
    fn uuid(&self) -> String {
        self.uuid.clone()
    }

    #[zbus(property)]
    fn state(&self) -> u32 {
        self.state
    }

    #[zbus(property)]
    fn devices(&self) -> Vec<OwnedObjectPath> {
        vec![path(DEVICE)]
    }
}

struct FakeDevice;

#[interface(name = "org.freedesktop.NetworkManager.Device")]
impl FakeDevice {
    #[zbus(property)]
    fn interface(&self) -> String {
        String::from("wg0")
    }

    #[zbus(property)]
    fn ip4_config(&self) -> OwnedObjectPath {
        path("/")
    }
}

struct Fixture {
    server: Connection,
    wg: Arc<WireGuard>,
    _settings: Arc<Settings>,
    _cancellation_token: CancellationToken,
}

impl Fixture {
    /// Starts with one saved and inactive tunnel, "a".
    async fn new() -> Self {
        let (server, client) = Channel::pair();
        let guid = Guid::generate();
        let server = Builder::authenticated_socket(server, guid.clone())
            .p2p()
            .serve_at(NM, FakeManager { active: vec![] })
            .serve_at(
                SETTINGS,
                FakeSettings {
                    connections: vec![path(&profile_path("a"))],
                },
            )
            .serve_at(profile_path("a"), FakeProfile { uuid: "a".into() })
            .serve_at(DEVICE, FakeDevice)
            .build();
        let client = Builder::authenticated_socket(client, guid).p2p().build();
        let (server, client) = tokio::try_join!(server, client).unwrap();

        let cancellation_token = CancellationToken::new();
        let settings = Settings::get_live(LiveSettingsParams {
            zbus_connection: &client,
            cancellation_token: &cancellation_token,
        })
        .await
        .unwrap();
        let wg = WireGuard::get_live(LiveWireGuardParams {
            connection: &client,
            cancellation_token: &cancellation_token,
            settings: settings.clone(),
        })
        .await
        .unwrap();

        // Let the monitors subscribe before the test changes anything.
        tokio::time::sleep(Duration::from_millis(100)).await;

        Self {
            server,
            wg,
            _settings: settings,
            _cancellation_token: cancellation_token,
        }
    }

    fn tunnel(&self) -> Arc<WireGuardTunnel> {
        self.wg.tunnels.get().first().unwrap().clone()
    }

    async fn set_active(&self, active: Vec<OwnedObjectPath>) {
        let manager = self
            .server
            .object_server()
            .interface::<_, FakeManager>(NM)
            .await
            .unwrap();
        manager.get_mut().await.active = active;
        manager
            .get()
            .await
            .active_connections_changed(manager.signal_emitter())
            .await
            .unwrap();
    }

    async fn activate(&self, uuid: &str) {
        let active = FakeActive {
            uuid: uuid.into(),
            state: ACTIVATING,
        };
        self.server
            .object_server()
            .at(ACTIVE, active)
            .await
            .unwrap();
        self.set_active(vec![path(ACTIVE)]).await;
    }

    async fn finish_activating(&self) {
        let active = self
            .server
            .object_server()
            .interface::<_, FakeActive>(ACTIVE)
            .await
            .unwrap();
        active.get_mut().await.state = ACTIVATED;
        active
            .get()
            .await
            .state_changed(active.signal_emitter())
            .await
            .unwrap();
    }
}

async fn wait_for<T>(stream: impl futures::Stream<Item = T>, done: impl Fn(&T) -> bool) {
    let mut stream = std::pin::pin!(stream);
    tokio::time::timeout(Duration::from_secs(5), async {
        while let Some(value) = stream.next().await {
            if done(&value) {
                return;
            }
        }
        panic!("stream ended");
    })
    .await
    .expect("expected value never arrived");
}

#[tokio::test]
async fn watching_a_tunnel_follows_it_through_connecting_and_disconnecting() {
    let fixture = Fixture::new().await;
    let tunnel = fixture.tunnel();
    assert!(!tunnel.active.get());

    fixture.activate("a").await;
    wait_for(tunnel.connectivity.watch(), |status| {
        *status == NetworkStatus::Connecting
    })
    .await;
    wait_for(tunnel.active.watch(), |active| *active).await;
    assert_eq!(tunnel.interface_name.get().as_deref(), Some("wg0"));

    // The list of active connections stays the same here.
    fixture.finish_activating().await;
    wait_for(tunnel.connectivity.watch(), |status| {
        *status == NetworkStatus::Connected
    })
    .await;

    fixture.set_active(vec![]).await;
    wait_for(tunnel.active.watch(), |active| !active).await;
    assert_eq!(tunnel.connectivity.get(), NetworkStatus::Disconnected);
    assert_eq!(tunnel.interface_name.get(), None);
    assert!(tunnel.active_connection_path.get().is_none());

    assert!(Arc::ptr_eq(&tunnel, &fixture.tunnel()));
}

#[tokio::test]
async fn tunnel_list_emits_when_a_tunnel_changes_state() {
    let fixture = Fixture::new().await;
    let mut tunnels = Box::pin(fixture.wg.tunnels.watch());
    tunnels.next().await;

    fixture.activate("a").await;
    wait_for(tunnels, |tunnels| tunnels[0].active.get()).await;
}

#[tokio::test]
async fn tunnel_list_follows_saved_profiles() {
    let fixture = Fixture::new().await;
    let original = fixture.tunnel();
    let server = fixture.server.object_server();
    let settings = server.interface::<_, FakeSettings>(SETTINGS).await.unwrap();

    let added = path(&profile_path("b"));
    server
        .at(&added, FakeProfile { uuid: "b".into() })
        .await
        .unwrap();
    FakeSettings::new_connection(settings.signal_emitter(), added.clone())
        .await
        .unwrap();
    wait_for(fixture.wg.tunnels.watch(), |tunnels| tunnels.len() == 2).await;
    assert!(Arc::ptr_eq(&original, &fixture.tunnel()));

    FakeSettings::connection_removed(settings.signal_emitter(), path(&profile_path("a")))
        .await
        .unwrap();
    wait_for(fixture.wg.tunnels.watch(), |tunnels| tunnels.len() == 1).await;
    assert_eq!(fixture.tunnel().profile.object_path, added);
}
