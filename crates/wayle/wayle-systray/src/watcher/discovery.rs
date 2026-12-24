use std::time::Duration;

use futures::stream::{self, StreamExt};
use tracing::{debug, info, warn};
use zbus::{Connection, fdo::DBusProxy};

use crate::{proxy::status_notifier_item::StatusNotifierItemProxy, registrar::RegistrarHandle};

const PROBE_TIMEOUT: Duration = Duration::from_millis(500);
const PROBE_CONCURRENCY: usize = 16;

/// Finds items that registered with a previous watcher and don't do so again
/// when a new one appears. Runs once, after acquiring the watcher name.
///
/// An app that is found here and also registers again ends up as one item, as
/// the registrar goes by the connection that owns it.
pub(crate) fn spawn_startup_discovery(
    conn: Connection,
    registrar: RegistrarHandle,
    own_names: Vec<String>,
) {
    tokio::spawn(async move {
        discover(&conn, &registrar, &own_names).await;
    });
}

async fn discover(conn: &Connection, registrar: &RegistrarHandle, own_names: &[String]) {
    let Ok(dbus) = DBusProxy::new(conn).await else {
        warn!("cannot create DBus proxy for startup discovery");
        return;
    };
    let Ok(names) = dbus.list_names().await else {
        warn!("cannot list bus names for startup discovery");
        return;
    };

    let candidates: Vec<String> = names
        .into_iter()
        .map(|name| name.as_str().to_string())
        .filter(|name| name.starts_with(':') && !own_names.contains(name))
        .collect();

    debug!(
        count = candidates.len(),
        "probing bus for orphaned SNI items"
    );

    // Concurrently, so an app that hangs doesn't hold up the rest.
    let found: Vec<String> = stream::iter(candidates)
        .map(|name| async move { probe_sni(conn, &name).await.then_some(name) })
        .buffered(PROBE_CONCURRENCY)
        .filter_map(|result| async move { result })
        .collect()
        .await;

    if !found.is_empty() {
        info!(count = found.len(), "recovered orphaned SNI items");
    }
    for name in found {
        registrar.register(name, None);
    }
}

async fn probe_sni(conn: &Connection, bus_name: &str) -> bool {
    let probe = async {
        let proxy = StatusNotifierItemProxy::builder(conn)
            .destination(bus_name)
            .build()
            .await?;
        proxy.id().await
    };

    matches!(tokio::time::timeout(PROBE_TIMEOUT, probe).await, Ok(Ok(_)))
}
