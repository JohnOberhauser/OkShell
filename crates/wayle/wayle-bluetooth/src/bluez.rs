//! Keeps track of whether BlueZ is running.

use futures::StreamExt;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;
use tracing::info;
use zbus::{
    Connection,
    fdo::DBusProxy,
    names::{BusName, OwnedUniqueName, WellKnownName},
};

use crate::{Error, types::BLUEZ_SERVICE};

/// The connection BlueZ is on, or `None` while it isn't running. A restarted BlueZ
/// has a different one.
pub(crate) type BluezOwner = watch::Receiver<Option<OwnedUniqueName>>;

/// Watches for BlueZ starting and stopping, and asks for it to be started if it
/// isn't running.
pub(crate) async fn watch_owner(
    connection: &Connection,
    cancellation_token: CancellationToken,
) -> Result<BluezOwner, Error> {
    let dbus = DBusProxy::new(connection).await?;
    // Watch before looking, so a change in between isn't missed.
    let mut changes = dbus
        .receive_name_owner_changed_with_args(&[(0, BLUEZ_SERVICE)])
        .await?;
    let owner = dbus
        .get_name_owner(BusName::from_static_str(BLUEZ_SERVICE)?)
        .await
        .ok();
    let running = owner.is_some();
    let (owner_tx, owner_rx) = watch::channel(owner);

    let token = cancellation_token.clone();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                () = token.cancelled() => return,
                Some(change) = changes.next() => {
                    let Ok(args) = change.args() else {
                        continue;
                    };
                    let owner = args.new_owner.as_ref().map(|owner| owner.to_owned().into());
                    owner_tx.send_if_modified(|current| {
                        let changed = *current != owner;
                        *current = owner;
                        changed
                    });
                }
            }
        }
    });

    if !running {
        let name = WellKnownName::from_static_str(BLUEZ_SERVICE)?;
        // Not waited for: without a Bluetooth adapter this can take until it times out.
        tokio::spawn(async move {
            tokio::select! {
                () = cancellation_token.cancelled() => {}
                result = dbus.start_service_by_name(name, 0) => {
                    if let Err(error) = result {
                        info!(error = %error, "BlueZ isn't running, waiting for it");
                    }
                }
            }
        });
    }

    Ok(owner_rx)
}
