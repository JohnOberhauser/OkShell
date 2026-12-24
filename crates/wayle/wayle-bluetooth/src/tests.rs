//! Runs the service against a stand-in for BlueZ on a private `dbus-daemon`. Ignored
//! by default, as that has to be installed. Run with
//! `cargo test -p wayle-bluetooth -- --ignored`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
    sync::Arc,
    time::Duration,
};

use futures::{Stream, StreamExt};
use tokio::sync::mpsc;
use zbus::{
    Connection, OwnedObjectPath,
    connection::{AuthMechanism, Builder},
    fdo::ObjectManager,
    interface,
    message::Header,
};

use crate::BluetoothService;

const CONFIG: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../wayle-systray/src/test_bus.conf"
);
const ADAPTER: &str = "/org/bluez/hci0";
const DEVICE: &str = "/org/bluez/hci0/dev_1";

struct Bus {
    daemon: Child,
    address: String,
}

impl Bus {
    fn start() -> Self {
        let mut daemon = Command::new("dbus-daemon")
            .args(["--config-file", CONFIG, "--nofork", "--print-address=1"])
            .stdout(Stdio::piped())
            .spawn()
            .expect("dbus-daemon should be installed");
        let mut address = String::new();
        BufReader::new(daemon.stdout.take().unwrap())
            .read_line(&mut address)
            .unwrap();
        Self {
            daemon,
            address: address.trim().to_string(),
        }
    }

    async fn connect(&self) -> Connection {
        Builder::address(self.address.as_str())
            .auth_mechanism(AuthMechanism::Anonymous)
            .build()
            .await
            .unwrap()
    }

    async fn service(&self) -> BluetoothService {
        BluetoothService::new_on(self.connect().await)
            .await
            .unwrap()
    }

    /// BlueZ with a device, ready to take its name.
    async fn bluez(&self, alias: &str, connected: bool) -> FakeBluez {
        let connection = self.connect().await;
        let (agents_tx, agents) = mpsc::unbounded_channel();
        let server = connection.object_server();
        server.at("/", ObjectManager).await.unwrap();
        server
            .at("/org/bluez", FakeAgentManager { agents: agents_tx })
            .await
            .unwrap();
        server
            .at(ADAPTER, FakeAdapter { powered: true })
            .await
            .unwrap();
        let device = FakeDevice {
            alias: alias.to_string(),
            connected,
        };
        server.at(DEVICE, device).await.unwrap();
        FakeBluez { connection, agents }
    }

    async fn running_bluez(&self, alias: &str, connected: bool) -> FakeBluez {
        let bluez = self.bluez(alias, connected).await;
        bluez.run().await;
        bluez
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
    }
}

struct FakeBluez {
    connection: Connection,
    /// The connections and paths of the agents that registered.
    agents: mpsc::UnboundedReceiver<(String, OwnedObjectPath)>,
}

impl FakeBluez {
    async fn run(&self) {
        self.connection.request_name("org.bluez").await.unwrap();
    }

    /// Goes away without removing its objects first.
    async fn crash(self) {
        self.connection.close().await.unwrap();
    }

    async fn stop(self) {
        let server = self.connection.object_server();
        server.remove::<FakeDevice, _>(DEVICE).await.unwrap();
        server.remove::<FakeAdapter, _>(ADAPTER).await.unwrap();
        self.crash().await;
    }

    async fn agent(&mut self) -> (String, OwnedObjectPath) {
        tokio::time::timeout(Duration::from_secs(5), self.agents.recv())
            .await
            .expect("no agent was registered")
            .unwrap()
    }
}

struct FakeAgentManager {
    agents: mpsc::UnboundedSender<(String, OwnedObjectPath)>,
}

#[interface(name = "org.bluez.AgentManager1")]
impl FakeAgentManager {
    fn register_agent(
        &self,
        agent: OwnedObjectPath,
        _capability: String,
        #[zbus(header)] header: Header<'_>,
    ) {
        let sender = header.sender().unwrap().to_string();
        let _ = self.agents.send((sender, agent));
    }
}

struct FakeAdapter {
    powered: bool,
}

#[interface(name = "org.bluez.Adapter1")]
impl FakeAdapter {
    #[zbus(property)]
    fn powered(&self) -> bool {
        self.powered
    }
}

struct FakeDevice {
    alias: String,
    connected: bool,
}

#[interface(name = "org.bluez.Device1")]
impl FakeDevice {
    #[zbus(property)]
    fn address(&self) -> String {
        String::from("AA:BB")
    }

    #[zbus(property)]
    fn alias(&self) -> String {
        self.alias.clone()
    }

    #[zbus(property)]
    fn connected(&self) -> bool {
        self.connected
    }
}

async fn wait_for<T>(stream: impl Stream<Item = T>, what: &str, done: impl Fn(&T) -> bool) {
    let mut stream = std::pin::pin!(stream);
    tokio::time::timeout(Duration::from_secs(5), async {
        while let Some(value) = stream.next().await {
            if done(&value) {
                return;
            }
        }
        panic!("stream ended waiting for {what}");
    })
    .await
    .unwrap_or_else(|_| panic!("timed out waiting for {what}"));
}

async fn wait_for_device(service: &BluetoothService, alias: &str) {
    wait_for(service.devices.watch(), alias, |devices| {
        devices.len() == 1 && devices[0].alias.get() == alias
    })
    .await;
}

async fn wait_until_empty(service: &BluetoothService) {
    wait_for(service.devices.watch(), "no devices", Vec::is_empty).await;
    wait_for(service.connected.watch(), "no connections", Vec::is_empty).await;
    wait_for(service.available.watch(), "no adapter", |a| !a).await;
    wait_for(service.enabled.watch(), "Bluetooth off", |e| !e).await;
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn starts_without_bluez() {
    let bus = Bus::start();
    let service = bus.service().await;
    assert!(!service.available.get());

    let mut bluez = bus.running_bluez("buds", true).await;
    wait_for_device(&service, "buds").await;
    wait_for(service.enabled.watch(), "Bluetooth on", |e| *e).await;
    wait_for(service.connected.watch(), "a connection", |c| {
        *c == ["AA:BB"]
    })
    .await;
    bluez.agent().await;
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn is_loaded_when_bluez_is_running() {
    let bus = Bus::start();
    let mut bluez = bus.running_bluez("buds", true).await;
    let service = bus.service().await;

    assert!(service.available.get() && service.enabled.get());
    assert_eq!(service.devices.get().len(), 1);
    assert_eq!(service.connected.get(), ["AA:BB"]);
    bluez.agent().await;
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn crashed_bluez_is_cleared_and_loaded_again() {
    let bus = Bus::start();
    let mut bluez = bus.running_bluez("before", true).await;
    let service = bus.service().await;
    bluez.agent().await;

    bluez.crash().await;
    wait_until_empty(&service).await;

    let mut bluez = bus.running_bluez("after", false).await;
    wait_for_device(&service, "after").await;
    wait_for(service.enabled.watch(), "Bluetooth on", |e| *e).await;
    assert!(service.connected.get().is_empty());
    bluez.agent().await;
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn restarted_bluez_gets_the_agent_again() {
    let bus = Bus::start();
    let mut bluez = bus.running_bluez("before", true).await;
    let service = bus.service().await;
    let before = bluez.agent().await;

    bluez.stop().await;
    wait_until_empty(&service).await;

    let mut bluez = bus.running_bluez("after", false).await;
    assert_eq!(bluez.agent().await, before);
    wait_for_device(&service, "after").await;
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn nothing_old_is_left_after_a_quick_restart() {
    let bus = Bus::start();
    let old = bus.running_bluez("before", true).await;
    let service = bus.service().await;
    let old_adapter = service.primary_adapter.get().unwrap();

    let new = bus.bluez("after", false).await;
    old.crash().await;
    new.run().await;
    wait_for_device(&service, "after").await;
    wait_for(service.primary_adapter.watch(), "the new adapter", |a| {
        a.as_ref().is_some_and(|a| !Arc::ptr_eq(a, &old_adapter))
    })
    .await;

    // Changes still arrive.
    let server = new.connection.object_server();
    let adapter = server.interface::<_, FakeAdapter>(ADAPTER).await.unwrap();
    wait_for(service.enabled.watch(), "Bluetooth on", |e| *e).await;
    adapter.get_mut().await.powered = false;
    adapter
        .get()
        .await
        .powered_changed(adapter.signal_emitter())
        .await
        .unwrap();
    wait_for(service.enabled.watch(), "Bluetooth off", |e| !e).await;
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn pairing_request_ends_with_bluez() {
    let bus = Bus::start();
    let mut bluez = bus.running_bluez("buds", false).await;
    let service = bus.service().await;
    let (owner, path) = bluez.agent().await;

    let connection = bluez.connection.clone();
    let request = tokio::spawn(async move {
        let device = OwnedObjectPath::try_from(DEVICE).unwrap();
        connection
            .call_method(
                Some(owner.as_str()),
                &path,
                Some("org.bluez.Agent1"),
                "RequestConfirmation",
                &(device, 123_456_u32),
            )
            .await
    });
    wait_for(
        service.pairing_request.watch(),
        "a request",
        Option::is_some,
    )
    .await;

    bluez.crash().await;
    wait_for(
        service.pairing_request.watch(),
        "no request",
        Option::is_none,
    )
    .await;
    assert!(service.pairing_responder.lock().await.is_none());
    request.abort();
}
