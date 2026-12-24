//! Runs the service against a private `dbus-daemon`. Ignored by default, as that has
//! to be installed. Run with `cargo test -p wayle-systray -- --ignored`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::{
    collections::HashMap,
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
    sync::Arc,
    time::Duration,
};

use futures::StreamExt;
use zbus::{
    Connection, OwnedObjectPath, OwnedVariant,
    connection::{AuthMechanism, Builder},
    interface,
    object_server::SignalEmitter,
};

use crate::{
    builder::SystemTrayServiceBuilder,
    core::item::TrayItem,
    proxy::status_notifier_watcher::StatusNotifierWatcherProxy,
    service::SystemTrayService,
    types::{ITEM_OBJECT_PATH, TrayMode, item::RawPixmaps, menu::RawMenuLayout},
};

const CONFIG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/test_bus.conf");

const MENU_PATH: &str = "/Menu";
/// Long enough for anything that is going to happen to have happened.
const SETTLE: Duration = Duration::from_millis(300);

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

    async fn service(&self) -> Arc<SystemTrayService> {
        SystemTrayServiceBuilder::new()
            .mode(TrayMode::Auto)
            .build_on(self.connect().await, Some(self.connect().await))
            .await
            .unwrap()
    }

    /// An app with an item, that hasn't registered it.
    async fn app(&self, icon: &str) -> Connection {
        let app = self.connect().await;
        let item = FakeItem {
            icon: icon.to_string(),
            menu: String::from("/NoMenu"),
        };
        app.object_server()
            .at(ITEM_OBJECT_PATH, item)
            .await
            .unwrap();
        app
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
    }
}

struct FakeItem {
    icon: String,
    menu: String,
}

#[interface(name = "org.kde.StatusNotifierItem")]
impl FakeItem {
    // The same for every item, like with Electron apps.
    #[zbus(property)]
    fn id(&self) -> String {
        String::from("app")
    }

    #[zbus(property)]
    fn icon_name(&self) -> String {
        self.icon.clone()
    }

    #[zbus(property)]
    fn icon_pixmap(&self) -> RawPixmaps {
        vec![]
    }

    #[zbus(property)]
    fn menu(&self) -> OwnedObjectPath {
        OwnedObjectPath::try_from(self.menu.as_str()).unwrap()
    }

    #[zbus(signal)]
    async fn new_icon(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn new_menu(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;
}

struct FakeMenu {
    label: String,
}

#[interface(name = "com.canonical.dbusmenu")]
impl FakeMenu {
    fn get_layout(&self, _parent: i32, _depth: i32, _properties: Vec<String>) -> RawMenuLayout {
        let label = OwnedVariant::try_from(zbus::Variant::from(self.label.as_str())).unwrap();
        (
            1,
            (0, HashMap::from([("label".to_string(), label)]), vec![]),
        )
    }

    #[zbus(signal)]
    async fn layout_updated(
        emitter: &SignalEmitter<'_>,
        revision: u32,
        parent: i32,
    ) -> zbus::Result<()>;
}

fn unique_name(connection: &Connection) -> String {
    connection.unique_name().unwrap().to_string()
}

async fn register(from: &Connection, service: &str) {
    let watcher = StatusNotifierWatcherProxy::new(from).await.unwrap();
    watcher
        .register_status_notifier_item(service)
        .await
        .unwrap();
}

async fn wait_for<T>(
    stream: impl futures::Stream<Item = T>,
    what: &str,
    done: impl Fn(&T) -> bool,
) -> T {
    let mut stream = std::pin::pin!(stream);
    tokio::time::timeout(Duration::from_secs(5), async {
        while let Some(value) = stream.next().await {
            if done(&value) {
                return value;
            }
        }
        panic!("stream ended waiting for {what}");
    })
    .await
    .unwrap_or_else(|_| panic!("timed out waiting for {what}"))
}

async fn wait_for_count(service: &SystemTrayService, count: usize) -> Vec<Arc<TrayItem>> {
    let what = format!("{count} items");
    wait_for(service.items.watch(), &what, |items| items.len() == count).await
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn items_registered_over_another_connection_are_all_shown() {
    let bus = Bus::start();
    let service = bus.service().await;
    tokio::time::sleep(SETTLE).await;

    // Like xembedsniproxy.
    let proxy = bus.connect().await;
    let (first, second) = (bus.app("first").await, bus.app("second").await);
    register(&proxy, &unique_name(&first)).await;
    register(&proxy, &unique_name(&second)).await;

    wait_for_count(&service, 2).await;
    drop(first);
    let left = wait_for_count(&service, 1).await;
    assert_eq!(left[0].icon_name.get().as_deref(), Some("second"));
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn item_registered_in_several_ways_is_shown_once() {
    let bus = Bus::start();
    let service = bus.service().await;
    let app = bus.app("icon").await;
    app.request_name("org.example.Tray").await.unwrap();

    register(&app, ITEM_OBJECT_PATH).await;
    register(&app, &unique_name(&app)).await;
    register(&app, "org.example.Tray").await;

    wait_for_count(&service, 1).await;
    tokio::time::sleep(SETTLE).await;
    assert_eq!(service.items.get().len(), 1);
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn item_is_removed_when_its_name_is_released() {
    let bus = Bus::start();
    let service = bus.service().await;
    tokio::time::sleep(SETTLE).await;
    let app = bus.app("icon").await;
    app.request_name("org.example.Tray").await.unwrap();
    register(&app, "org.example.Tray").await;
    wait_for_count(&service, 1).await;

    app.release_name("org.example.Tray").await.unwrap();
    wait_for_count(&service, 0).await;
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn item_registered_before_it_has_its_name_is_shown() {
    let bus = Bus::start();
    let service = bus.service().await;
    tokio::time::sleep(SETTLE).await;
    let app = bus.app("icon").await;
    register(&app, "org.example.Tray").await;

    let items = wait_for_count(&service, 1).await;
    assert_eq!(items[0].icon_name.get().as_deref(), Some("icon"));
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn app_that_quits_right_after_registering_leaves_nothing() {
    let bus = Bus::start();
    let service = bus.service().await;
    for _ in 0..20 {
        let app = bus.app("icon").await;
        register(&app, ITEM_OBJECT_PATH).await;
        app.close().await.unwrap();
    }

    let app = bus.app("last").await;
    register(&app, ITEM_OBJECT_PATH).await;
    wait_for(service.items.watch(), "only the last item", |items| {
        items.len() == 1 && items[0].icon_name.get().as_deref() == Some("last")
    })
    .await;
    tokio::time::sleep(SETTLE).await;
    assert_eq!(service.items.get().len(), 1);
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn icon_and_menu_set_after_registering_are_picked_up() {
    let bus = Bus::start();
    let service = bus.service().await;
    let app = bus.app("").await;
    register(&app, ITEM_OBJECT_PATH).await;
    let item = wait_for_count(&service, 1).await.remove(0);
    // Past the point where the item is read again, so this relies on the signals.
    tokio::time::sleep(SETTLE).await;

    let menu = FakeMenu {
        label: String::from("first"),
    };
    app.object_server().at(MENU_PATH, menu).await.unwrap();
    let fake = app
        .object_server()
        .interface::<_, FakeItem>(ITEM_OBJECT_PATH)
        .await
        .unwrap();
    {
        let mut fake = fake.get_mut().await;
        fake.icon = String::from("late");
        fake.menu = String::from(MENU_PATH);
    }
    FakeItem::new_icon(fake.signal_emitter()).await.unwrap();
    FakeItem::new_menu(fake.signal_emitter()).await.unwrap();

    wait_for(item.icon_name.watch(), "the icon", |icon| {
        icon.as_deref() == Some("late")
    })
    .await;
    let has_label = |label: &'static str| {
        move |menu: &Option<crate::types::menu::MenuItem>| {
            menu.as_ref()
                .is_some_and(|menu| menu.label.as_deref() == Some(label))
        }
    };
    wait_for(item.menu.watch(), "the menu", has_label("first")).await;

    // Updates have to come from the new menu path.
    let menu = app
        .object_server()
        .interface::<_, FakeMenu>(MENU_PATH)
        .await
        .unwrap();
    menu.get_mut().await.label = String::from("second");
    FakeMenu::layout_updated(menu.signal_emitter(), 2, 0)
        .await
        .unwrap();
    wait_for(item.menu.watch(), "the menu update", has_label("second")).await;
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn item_from_before_the_service_started_is_found() {
    let bus = Bus::start();
    let app = bus.app("icon").await;
    let service = bus.service().await;
    wait_for_count(&service, 1).await;

    // Apps that notice the new watcher also register again.
    register(&app, ITEM_OBJECT_PATH).await;
    tokio::time::sleep(SETTLE).await;
    assert_eq!(service.items.get().len(), 1);
}

#[tokio::test]
#[ignore = "needs dbus-daemon"]
async fn second_service_follows_the_first() {
    let bus = Bus::start();
    let watcher = bus.service().await;
    let early = bus.app("early").await;
    register(&early, ITEM_OBJECT_PATH).await;
    wait_for_count(&watcher, 1).await;

    let host = bus.service().await;
    assert!(watcher.is_watcher);
    assert!(!host.is_watcher);
    wait_for_count(&host, 1).await;

    let late = bus.app("late").await;
    register(&late, ITEM_OBJECT_PATH).await;
    wait_for_count(&host, 2).await;
    drop(late);
    wait_for_count(&host, 1).await;
}
