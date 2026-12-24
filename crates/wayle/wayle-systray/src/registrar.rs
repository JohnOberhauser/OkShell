//! Central registrar: the single owner of tray item state.
//!
//! All changes go through one task ([`run_registrar`]) with the ordered list of
//! items. [`SystemTrayService::items`] and the `org.kde.StatusNotifierWatcher`
//! D-Bus object only reflect that list.
//!
//! Each item has a task of its own ([`item_lifecycle`]) that loads the item and
//! removes it when its owner disappears.
//!
//! [`SystemTrayService::items`]: crate::service::SystemTrayService::items

use std::sync::Arc;

use futures::{Stream, StreamExt};
use tokio::sync::{mpsc, oneshot};
use tokio_util::sync::CancellationToken;
use tracing::{debug, warn};
use wayle_core::Property;
use wayle_traits::Reactive;
use zbus::{
    Connection,
    fdo::{DBusProxy, NameOwnerChanged},
    names::{BusName, OwnedUniqueName},
};

use crate::{
    core::item::{LiveTrayItemParams, TrayItem},
    types::{ITEM_OBJECT_PATH, WATCHER_INTERFACE, WATCHER_OBJECT_PATH},
};

/// Identifies a tray item by the connection that owns it and its object path.
///
/// An app can register the same item by a well-known name, by its connection's
/// unique name, or by path only. Those all resolve to the same key.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) struct ItemKey {
    owner: OwnedUniqueName,
    path: String,
}

struct Entry {
    key: ItemKey,
    /// The callable service string (becomes `TrayItem::bus_name`) and the value exposed
    /// via the watcher's `RegisteredStatusNotifierItems` property / signals.
    service: String,
    item: Arc<TrayItem>,
    /// Cancels this item's lifecycle task and its property monitor.
    cancel: CancellationToken,
}

/// Messages accepted by the registrar actor.
pub(crate) enum RegistrarMsg {
    /// A registration request. `sender` is the connection that made it, if known.
    Register {
        service: String,
        sender: Option<OwnedUniqueName>,
    },
    /// Host-mode external `StatusNotifierItemUnregistered`: correlate by exact string,
    /// since the external watcher emits the raw string it stored (after owner death, so
    /// the owner is no longer resolvable).
    RemoveByService { service: String },
    /// A prepared item is ready to publish (sent by a lifecycle task).
    Insert {
        key: ItemKey,
        service: String,
        item: Arc<TrayItem>,
        cancel: CancellationToken,
    },
    /// Tear down an item by identity (its owner disappeared).
    Remove { key: ItemKey },
    /// Reply with the current registered service strings (for the D-Bus property).
    Query { reply: oneshot::Sender<Vec<String>> },
}

/// Cloneable handle used by producers (the watcher interface, discovery, host-mode
/// signal listeners) to talk to the registrar actor.
#[derive(Clone)]
pub(crate) struct RegistrarHandle {
    tx: mpsc::UnboundedSender<RegistrarMsg>,
}

impl RegistrarHandle {
    /// Requests registration of `service`, by the connection `sender` if known.
    pub(crate) fn register(&self, service: String, sender: Option<OwnedUniqueName>) {
        let _ = self.tx.send(RegistrarMsg::Register { service, sender });
    }

    /// Removes an item correlated by its exact registered string (host mode).
    pub(crate) fn remove_by_service(&self, service: String) {
        let _ = self.tx.send(RegistrarMsg::RemoveByService { service });
    }

    /// Returns the current registered service strings.
    pub(crate) async fn registered_services(&self) -> Vec<String> {
        let (reply, rx) = oneshot::channel();
        if self.tx.send(RegistrarMsg::Query { reply }).is_err() {
            return Vec::new();
        }
        rx.await.unwrap_or_default()
    }

    fn send(&self, msg: RegistrarMsg) {
        let _ = self.tx.send(msg);
    }
}

/// Spawns the registrar actor and returns a handle to it.
///
/// `items` is the reactive property kept in sync (single source of truth). `watcher_conn`
/// is `Some` in watcher mode — the connection owning `org.kde.StatusNotifierWatcher`, used
/// to emit `StatusNotifierItem(Un)Registered`; `None` in host mode.
pub(crate) fn spawn_registrar(
    conn: Connection,
    watcher_conn: Option<Connection>,
    items: Property<Vec<Arc<TrayItem>>>,
    cancellation_token: CancellationToken,
) -> RegistrarHandle {
    let (tx, rx) = mpsc::unbounded_channel();
    let handle = RegistrarHandle { tx };
    tokio::spawn(run_registrar(
        rx,
        handle.clone(),
        conn,
        watcher_conn,
        items,
        cancellation_token,
    ));
    handle
}

async fn run_registrar(
    mut rx: mpsc::UnboundedReceiver<RegistrarMsg>,
    handle: RegistrarHandle,
    conn: Connection,
    watcher_conn: Option<Connection>,
    items: Property<Vec<Arc<TrayItem>>>,
    cancellation_token: CancellationToken,
) {
    // Authoritative, insertion-ordered item list (small N; linear lookup is fine, and
    // the stable order keeps the tray from reshuffling on every change).
    let mut entries: Vec<Entry> = Vec::new();

    loop {
        tokio::select! {
            () = cancellation_token.cancelled() => {
                for entry in entries.drain(..) {
                    entry.cancel.cancel();
                }
                return;
            }
            msg = rx.recv() => {
                let Some(msg) = msg else { return };
                match msg {
                    RegistrarMsg::Register { service, sender } => {
                        // A duplicate is dropped when it gets to `Insert`. Reserving a
                        // slot here instead could swallow a second registration
                        // while the first one is failing.
                        tokio::spawn(item_lifecycle(
                            handle.clone(),
                            conn.clone(),
                            cancellation_token.child_token(),
                            service,
                            sender,
                        ));
                    }
                    RegistrarMsg::Insert { key, service, item, cancel } => {
                        if entries.iter().any(|e| e.key == key) {
                            // Same connection already registered under another shape, or a
                            // concurrent register for the same key won the race.
                            cancel.cancel();
                        } else {
                            entries.push(Entry { key, service: service.clone(), item, cancel });
                            publish(&items, &entries);
                            emit_signal(&watcher_conn, "StatusNotifierItemRegistered", &service).await;
                        }
                    }
                    RegistrarMsg::Remove { key } => {
                        if let Some(pos) = entries.iter().position(|e| e.key == key) {
                            let entry = entries.remove(pos);
                            entry.cancel.cancel();
                            publish(&items, &entries);
                            emit_signal(&watcher_conn, "StatusNotifierItemUnregistered", &entry.service).await;
                        }
                    }
                    RegistrarMsg::RemoveByService { service } => {
                        if let Some(pos) = entries.iter().position(|e| e.service == service) {
                            let entry = entries.remove(pos);
                            entry.cancel.cancel();
                            publish(&items, &entries);
                            // Host mode: the external watcher owns the signals; we don't emit.
                        }
                    }
                    RegistrarMsg::Query { reply } => {
                        let _ = reply.send(entries.iter().map(|e| e.service.clone()).collect());
                    }
                }
            }
        }
    }
}

fn publish(items: &Property<Vec<Arc<TrayItem>>>, entries: &[Entry]) {
    items.set(entries.iter().map(|e| e.item.clone()).collect());
}

async fn emit_signal(watcher_conn: &Option<Connection>, member: &str, service: &str) {
    let Some(conn) = watcher_conn else { return };
    conn.emit_signal(
        None::<()>,
        WATCHER_OBJECT_PATH,
        WATCHER_INTERFACE,
        member,
        &service,
    )
    .await
    .unwrap_or_else(|error| {
        warn!(error = %error, member = %member, service = %service, "cannot emit watcher signal");
    });
}

/// Works out which connection owns a registered service and how to reach it.
///
/// `sender` made the registration. It isn't always the owner: KDE's
/// `xembedsniproxy` registers every item over one connection, but gives each item
/// a connection of its own.
async fn resolve(
    conn: &Connection,
    service: String,
    sender: Option<OwnedUniqueName>,
) -> Option<(String, ItemKey)> {
    let (name, path) = split_service(&service);
    let path = path.to_string();

    // Only an object path, which is on the connection that registered it.
    if name.is_empty() {
        let owner = sender?;
        return Some((format!("{owner}{path}"), ItemKey { owner, path }));
    }

    if let Ok(owner) = OwnedUniqueName::try_from(name) {
        return Some((service, ItemKey { owner, path }));
    }

    let bus_name = BusName::try_from(name).ok()?;
    let dbus = DBusProxy::new(conn).await.ok()?;
    if let Ok(owner) = dbus.get_name_owner(bus_name).await {
        return Some((service, ItemKey { owner, path }));
    }

    // The app hasn't acquired the name (yet), so go by its connection.
    let owner = sender?;
    Some((format!("{owner}{path}"), ItemKey { owner, path }))
}

/// Loads a tray item, publishes it, and has it removed when its owner disappears.
async fn item_lifecycle(
    handle: RegistrarHandle,
    conn: Connection,
    cancel: CancellationToken,
    service: String,
    sender: Option<OwnedUniqueName>,
) {
    let Some((service, key)) = resolve(&conn, service, sender).await else {
        debug!("cannot resolve the owner of a tray item");
        return;
    };
    let (name, _) = split_service(&service);
    let Ok(bus_name) = BusName::try_from(name) else {
        return;
    };
    let Ok(dbus) = DBusProxy::new(&conn).await else {
        return;
    };

    // Watch before checking, so losing the owner in between isn't missed. For an
    // item with a well-known name that name is watched, not its connection: an app
    // can give up the name and stay connected.
    let mut owner_changes = match dbus
        .receive_name_owner_changed_with_args(&[(0, name)])
        .await
    {
        Ok(stream) => stream,
        Err(error) => {
            warn!(error = %error, service = %service, "cannot watch tray item owner");
            return;
        }
    };
    match dbus.get_name_owner(bus_name).await {
        Ok(owner) if owner == key.owner => {}
        _ => return,
    }

    let params = LiveTrayItemParams {
        connection: &conn,
        service: service.clone(),
        cancellation_token: &cancel,
    };
    let item = tokio::select! {
        result = TrayItem::get_live(params) => match result {
            Ok(item) => item,
            Err(error) => {
                debug!(error = %error, service = %service, "cannot load tray item");
                return;
            }
        },
        () = wait_owner_gone(&mut owner_changes, &key.owner) => return,
        () = cancel.cancelled() => return,
    };

    handle.send(RegistrarMsg::Insert {
        key: key.clone(),
        service,
        item,
        cancel: cancel.clone(),
    });

    // Item is live: wait for its owner to vanish (or for a shutdown/dedup cancel), then
    // ask the registrar to remove it.
    tokio::select! {
        () = wait_owner_gone(&mut owner_changes, &key.owner) => {
            handle.send(RegistrarMsg::Remove { key });
        }
        () = cancel.cancelled() => {}
    }
}

/// Resolves once the watched name no longer belongs to `owner`.
async fn wait_owner_gone<S>(stream: &mut S, owner: &OwnedUniqueName)
where
    S: Stream<Item = NameOwnerChanged> + Unpin,
{
    while let Some(signal) = stream.next().await {
        if let Ok(args) = signal.args()
            && args
                .new_owner
                .as_ref()
                .is_none_or(|new_owner| new_owner.as_str() != owner.as_str())
        {
            return;
        }
    }
}

/// Splits a service into its bus name and object path. The bus name is empty if
/// the service is only a path.
fn split_service(service: &str) -> (&str, &str) {
    match service.find('/') {
        Some(idx) => service.split_at(idx),
        None => (service, ITEM_OBJECT_PATH),
    }
}
