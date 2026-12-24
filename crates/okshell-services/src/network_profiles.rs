//! Connecting to networks and editing their saved NetworkManager profiles.
//!
//! wayle-network has the D-Bus calls; this adds what the menus and settings
//! need on top of them.

use crate::network_service;
use anyhow::{Context, bail};
use futures::StreamExt;
use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;
use wayle_network::core::access_point::AccessPoint;
use wayle_network::core::device::Device;
use wayle_network::core::settings_connection::ConnectionSettings;
use wayle_network::types::connectivity::ConnectionType;
use wayle_network::types::states::NMActiveConnectionState;
use zbus::{OwnedObjectPath, OwnedVariant, Variant};

/// A profile as NetworkManager's D-Bus API represents it: setting name, then
/// property name.
type ProfileSettings = HashMap<String, HashMap<String, OwnedVariant>>;

const WIFI_SECURITY: &str = "802-11-wireless-security";

/// How long to wait for a connection attempt. NetworkManager gives up by
/// itself well before this; it only guards against missing the outcome.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(120);

/// Connects to a Wi-Fi network and waits for the outcome.
///
/// `Wifi::connect` returns as soon as the attempt starts, so on its own it
/// doesn't notice a wrong password.
pub async fn connect_wifi(
    access_point: &AccessPoint,
    password: Option<String>,
) -> anyhow::Result<()> {
    let wifi = network_service().wifi.get().context("no Wi-Fi device")?;
    let active_connection = wifi
        .connect(access_point.object_path().clone(), password)
        .await?;

    tokio::time::timeout(CONNECT_TIMEOUT, wait_until_active(active_connection))
        .await
        .context("timed out")?
}

async fn wait_until_active(path: OwnedObjectPath) -> anyhow::Result<()> {
    let network = network_service();
    let connection = network.connection(path.clone()).await?;
    let changes = connection.active_connection_state_changed_signal().await?;
    let mut changes = std::pin::pin!(changes);

    // Read again now that changes are being received, so none is missed.
    let connection = network.connection(path).await?;
    if connection.uuid.get().is_empty() {
        // A failed connection is removed; reading it then yields defaults.
        bail!("the connection failed");
    }

    let mut state = connection.state.get();
    loop {
        match state {
            NMActiveConnectionState::Activated => return Ok(()),
            NMActiveConnectionState::Deactivating | NMActiveConnectionState::Deactivated => {
                bail!("the connection failed")
            }
            NMActiveConnectionState::Unknown | NMActiveConnectionState::Activating => {}
        }
        state = changes
            .next()
            .await
            .context("lost track of the connection")?
            .state;
    }
}

/// The parts of a saved profile that can be changed in the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProfileDetails {
    pub autoconnect: bool,
    /// The network uses a single shared password (WPA/WPA2/WPA3 personal).
    pub has_password: bool,
}

pub async fn profile_details(profile: &ConnectionSettings) -> anyhow::Result<ProfileDetails> {
    Ok(details(&profile.get_settings().await?))
}

pub async fn set_profile_autoconnect(
    profile: &ConnectionSettings,
    autoconnect: bool,
) -> anyhow::Result<()> {
    // The settings come without passwords. NetworkManager keeps the saved ones
    // when an update has none at all, so don't add any here.
    let mut settings = profile.get_settings().await?;
    apply_autoconnect(&mut settings, autoconnect);
    Ok(profile.update(settings).await?)
}

/// Replaces a Wi-Fi network's saved password. It's used from the next time
/// the network connects.
pub async fn set_profile_password(
    profile: &ConnectionSettings,
    password: String,
) -> anyhow::Result<()> {
    let mut settings = profile.get_settings().await?;
    apply_password(&mut settings, password)?;
    Ok(profile.update(settings).await?)
}

/// Deletes a saved profile, disconnecting it first if it's in use.
pub async fn forget_profile(profile: &ConnectionSettings) -> anyhow::Result<()> {
    profile.delete().await?;

    // Deleted WireGuard profiles stay in the tunnels list. Can be removed
    // if/when wayle-services is fixed.
    if profile.connection_type.get() == ConnectionType::WireGuard
        && let Some(wireguard) = network_service().wireguard.get()
    {
        let mut tunnels = wireguard.tunnels.get();
        tunnels.retain(|tunnel| tunnel.profile.object_path != profile.object_path);
        wireguard.tunnels.replace(tunnels);
    }
    Ok(())
}

/// Imports a WireGuard `.conf` file as a new profile.
pub async fn import_wireguard(path: &Path) -> anyhow::Result<()> {
    // Importing with wayle-network doesn't work yet, so this uses nmcli.
    let output = tokio::process::Command::new("nmcli")
        .args(["connection", "import", "type", "wireguard", "file"])
        .arg(path)
        .output()
        .await
        .context("cannot run nmcli")?;
    if !output.status.success() {
        bail!("{}", String::from_utf8_lossy(&output.stderr).trim());
    }
    Ok(())
}

/// Addresses of a network device, for display.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeviceAddresses {
    /// The profile the device is connected with.
    pub profile_uuid: Option<String>,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
    pub gateways: Vec<String>,
    pub dns: Vec<String>,
    pub mac: String,
}

pub async fn device_addresses(device: &Device) -> DeviceAddresses {
    let network = network_service();
    let mut addresses = DeviceAddresses {
        mac: device.hw_address.get(),
        ..Default::default()
    };

    if let Some(path) = object(device.active_connection.get())
        && let Ok(connection) = network.connection(path).await
    {
        addresses.profile_uuid = Some(connection.uuid.get()).filter(|uuid| !uuid.is_empty());
    }

    if let Some(path) = object(device.ip4_config.get())
        && let Ok(config) = network.ip4_config(path).await
    {
        addresses.ipv4 = strings(config.address_data.get().iter().map(|a| a.address));
        addresses.gateways.extend(strings(config.gateway.get()));
        addresses.dns.extend(strings(config.nameserver_data.get()));
    }

    if let Some(path) = object(device.ip6_config.get())
        && let Ok(config) = network.ip6_config(path).await
    {
        addresses.ipv6 = strings(
            config
                .address_data
                .get()
                .iter()
                .map(|a| a.address)
                .filter(|address| !address.is_unicast_link_local()),
        );
        addresses.gateways.extend(strings(config.gateway.get()));
        addresses.dns.extend(strings(config.nameservers.get()));
    }

    addresses
}

/// NetworkManager uses the path "/" for "none".
fn object(path: OwnedObjectPath) -> Option<OwnedObjectPath> {
    (path.as_str() != "/" && !path.as_str().is_empty()).then_some(path)
}

fn strings<T: ToString>(items: impl IntoIterator<Item = T>) -> Vec<String> {
    items.into_iter().map(|item| item.to_string()).collect()
}

fn details(settings: &ProfileSettings) -> ProfileDetails {
    ProfileDetails {
        // Left out when it has the default value, which is true.
        autoconnect: settings
            .get("connection")
            .and_then(|connection| connection.get("autoconnect"))
            .and_then(|value| bool::try_from(value).ok())
            .unwrap_or(true),
        has_password: has_password(settings),
    }
}

fn has_password(settings: &ProfileSettings) -> bool {
    settings
        .get(WIFI_SECURITY)
        .and_then(|security| security.get("key-mgmt"))
        .and_then(|value| <&str>::try_from(value).ok())
        .is_some_and(|key_mgmt| matches!(key_mgmt, "wpa-psk" | "sae"))
}

fn apply_autoconnect(settings: &mut ProfileSettings, autoconnect: bool) {
    settings
        .entry("connection".to_string())
        .or_default()
        .insert("autoconnect".to_string(), OwnedVariant::from(autoconnect));
}

fn apply_password(settings: &mut ProfileSettings, password: String) -> anyhow::Result<()> {
    if !has_password(settings) {
        bail!("the network has no shared password");
    }
    let security = settings.entry(WIFI_SECURITY.to_string()).or_default();
    security.insert("psk".to_string(), Variant::from(password).try_into()?);
    // Let NetworkManager store it. Otherwise it could be handed to a secret
    // agent, and lost if none is running.
    security.insert("psk-flags".to_string(), OwnedVariant::from(0u32));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> OwnedVariant {
        Variant::from(value).try_into().unwrap()
    }

    fn wifi_profile(key_mgmt: &str) -> ProfileSettings {
        HashMap::from([
            (
                "connection".to_string(),
                HashMap::from([("id".to_string(), text("Home"))]),
            ),
            (
                WIFI_SECURITY.to_string(),
                HashMap::from([("key-mgmt".to_string(), text(key_mgmt))]),
            ),
        ])
    }

    #[test]
    fn autoconnect_defaults_to_on() {
        assert!(details(&wifi_profile("wpa-psk")).autoconnect);
        assert!(details(&HashMap::new()).autoconnect);
    }

    #[test]
    fn autoconnect_changes_nothing_else() {
        let mut settings = wifi_profile("wpa-psk");
        apply_autoconnect(&mut settings, false);
        assert!(!details(&settings).autoconnect);

        settings
            .get_mut("connection")
            .unwrap()
            .remove("autoconnect");
        // In particular no password: that would make NetworkManager drop the
        // saved ones instead of keeping them.
        assert_eq!(settings, wifi_profile("wpa-psk"));
    }

    #[test]
    fn password_is_only_for_shared_password_networks() {
        for key_mgmt in ["wpa-psk", "sae"] {
            let mut settings = wifi_profile(key_mgmt);
            assert!(details(&settings).has_password);
            apply_password(&mut settings, "new password".to_string()).unwrap();
            let security = &settings[WIFI_SECURITY];
            assert_eq!(security["psk"], text("new password"));
            assert_eq!(security["key-mgmt"], text(key_mgmt));
        }
        for key_mgmt in ["wpa-eap", "none"] {
            let mut settings = wifi_profile(key_mgmt);
            assert!(!details(&settings).has_password);
            assert!(apply_password(&mut settings, "x".to_string()).is_err());
            assert_eq!(settings, wifi_profile(key_mgmt));
        }
        assert!(!details(&HashMap::new()).has_password);
    }
}
