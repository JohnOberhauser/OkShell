use std::collections::HashMap;

use tracing::{debug, instrument};
use zbus::{Connection, OwnedObjectPath, OwnedVariant};

use crate::{core::settings::Settings, error::Error, proxy::manager::NetworkManagerProxy};

type ConnectionSettings = HashMap<String, HashMap<String, OwnedVariant>>;

pub(super) struct WireGuardControls;

impl WireGuardControls {
    /// Activate an existing WireGuard connection profile.
    #[instrument(skip(connection), fields(profile = %connection_path), err)]
    pub(super) async fn activate(
        connection: &Connection,
        connection_path: &OwnedObjectPath,
    ) -> Result<OwnedObjectPath, Error> {
        let proxy = NetworkManagerProxy::new(connection).await?;

        let empty_path =
            OwnedObjectPath::try_from("/").map_err(|err| Error::DbusError(err.into()))?;

        // For WireGuard, device and specific_object are "/" (auto-detected)
        let active_connection_path = proxy
            .activate_connection(connection_path, &empty_path, &empty_path)
            .await
            .map_err(|err| Error::OperationFailed {
                operation: "activate wireguard connection",
                source: err.into(),
            })?;

        debug!(
            active = %active_connection_path,
            "WireGuard connection activated"
        );

        Ok(active_connection_path)
    }

    /// Deactivate an active WireGuard connection.
    #[instrument(skip(connection), fields(active = %active_connection_path), err)]
    pub(super) async fn deactivate(
        connection: &Connection,
        active_connection_path: &OwnedObjectPath,
    ) -> Result<(), Error> {
        let proxy = NetworkManagerProxy::new(connection).await?;

        proxy
            .deactivate_connection(active_connection_path)
            .await
            .map_err(|err| Error::OperationFailed {
                operation: "deactivate wireguard connection",
                source: err.into(),
            })?;

        debug!("WireGuard connection deactivated");

        Ok(())
    }

    /// Create a new WireGuard connection from individual parameters.
    #[instrument(skip(settings, nm_settings), err)]
    pub(super) async fn create(
        settings: &Settings,
        nm_settings: ConnectionSettings,
    ) -> Result<OwnedObjectPath, Error> {
        let path = settings.add_connection(nm_settings).await?;

        debug!(path = %path, "WireGuard connection created");

        Ok(path)
    }
}
