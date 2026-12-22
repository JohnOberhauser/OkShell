//! Pairing and connecting Bluetooth devices.
//!
//! wayle-bluetooth has the D-Bus calls and the pairing agent; this adds what
//! the menus, the pairing dialog and the settings need on top of them.

use crate::bluetooth_service;
use std::sync::Arc;
use std::time::Duration;
use tracing::warn;
use wayle_bluetooth::Error;
use wayle_bluetooth::core::adapter::Adapter;
use wayle_bluetooth::core::device::Device;
use wayle_bluetooth::types::agent::PairingRequest;
use zbus::{Connection, proxy};
use zvariant::OwnedObjectPath;

/// How long this PC stays visible to other devices once made discoverable.
pub const DISCOVERABLE_TIME: Duration = Duration::from_mins(3);

/// Why pairing or connecting failed, as far as the user can do something
/// about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BluetoothFailure {
    /// Turned down, here or on the device.
    Canceled,
    /// Usually a wrong code, or a device that forgot about this PC.
    Refused,
    /// The device is off, out of range or not in pairing mode.
    NoResponse,
    Other,
}

impl BluetoothFailure {
    fn new(error: &Error) -> Self {
        // wayle-bluetooth uses another version of zbus, so its error can't be
        // matched on. As text it's "org.bluez.Error.<name>: <message>".
        let Error::Dbus(error) = error else {
            return Self::Other;
        };
        let error = error.to_string();
        let (name, message) = error.split_once(": ").unwrap_or((&error, ""));
        Self::from_bluez(name, message)
    }

    fn from_bluez(name: &str, message: &str) -> Self {
        match name.strip_prefix("org.bluez.Error.").unwrap_or_default() {
            "AuthenticationCanceled" | "AuthenticationRejected" => Self::Canceled,
            "AuthenticationFailed" => Self::Refused,
            "AuthenticationTimeout" | "ConnectionAttemptFailed" => Self::NoResponse,
            // Connecting reports everything as "Failed", with the reason in
            // the message, e.g. "br-connection-page-timeout".
            "Failed" if message.contains("timeout") || message.contains("Host is down") => {
                Self::NoResponse
            }
            "Failed" if message.contains("key-missing") || message.contains("refused") => {
                Self::Refused
            }
            _ => Self::Other,
        }
    }
}

/// Pairs with a device and trusts it, so it can reconnect by itself.
///
/// Finishes even if the caller goes away: once paired, the device moves to
/// another list in the menu, which drops the row that started this.
pub async fn pair_device(device: &Arc<Device>) -> Result<(), BluetoothFailure> {
    let device = device.clone();
    tokio::spawn(async move { pair_and_trust(&device).await })
        .await
        .unwrap_or(Err(BluetoothFailure::Other))
}

async fn pair_and_trust(device: &Device) -> Result<(), BluetoothFailure> {
    let result = device.pair().await;

    // A code shown for typing on the device is no longer needed, and nothing
    // else clears it.
    let bluetooth = bluetooth_service();
    if bluetooth
        .pairing_request
        .get()
        .is_some_and(|request| *request_device(&request) == device.object_path)
    {
        bluetooth.cancel_pending_request().await;
    }

    result.map_err(|e| {
        warn!(error = %e, "cannot pair Bluetooth device");
        BluetoothFailure::new(&e)
    })?;

    if let Err(e) = device.set_trusted(true).await {
        // Still paired, it will only ask before connecting.
        warn!(error = %e, "cannot trust Bluetooth device");
    }
    Ok(())
}

pub async fn connect_device(device: &Device) -> Result<(), BluetoothFailure> {
    device.connect().await.map_err(|e| {
        warn!(error = %e, "cannot connect Bluetooth device");
        BluetoothFailure::new(&e)
    })
}

/// Makes this PC visible to other devices for `DISCOVERABLE_TIME`, or hides
/// it again.
pub async fn set_discoverable(adapter: &Adapter, discoverable: bool) -> Result<(), Error> {
    if discoverable {
        let timeout = DISCOVERABLE_TIME.as_secs() as u32;
        adapter.set_discoverable_timeout(timeout).await?;
        if !adapter.pairable.get() {
            adapter.set_pairable(true).await?;
        }
    }
    adapter.set_discoverable(discoverable).await
}

/// The device a pairing request is about.
pub fn request_device(request: &PairingRequest) -> &OwnedObjectPath {
    match request {
        PairingRequest::RequestPinCode { device_path }
        | PairingRequest::DisplayPinCode { device_path, .. }
        | PairingRequest::RequestPasskey { device_path }
        | PairingRequest::DisplayPasskey { device_path, .. }
        | PairingRequest::RequestConfirmation { device_path, .. }
        | PairingRequest::RequestAuthorization { device_path }
        | PairingRequest::RequestServiceAuthorization { device_path, .. } => device_path,
    }
}

/// Whether `code` can be the answer to a request for one.
pub fn is_valid_code(request: &PairingRequest, code: &str) -> bool {
    match request {
        PairingRequest::RequestPinCode { .. } => (1..=16).contains(&code.len()),
        PairingRequest::RequestPasskey { .. } => {
            (1..=6).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_digit())
        }
        _ => true,
    }
}

/// Accepts a pairing request. `code` is for the requests that ask for one.
pub async fn accept_request(request: &PairingRequest, code: String) -> Result<(), Error> {
    let bluetooth = bluetooth_service();
    match request {
        PairingRequest::RequestPinCode { .. } => bluetooth.provide_pin(code).await,
        PairingRequest::RequestPasskey { .. } => match code.parse() {
            Ok(passkey) => bluetooth.provide_passkey(passkey).await,
            Err(_) => {
                bluetooth.cancel_pending_request().await;
                Ok(())
            }
        },
        PairingRequest::RequestConfirmation { .. } => bluetooth.provide_confirmation(true).await,
        PairingRequest::RequestAuthorization { .. } => bluetooth.provide_authorization(true).await,
        PairingRequest::RequestServiceAuthorization { .. } => {
            bluetooth.provide_service_authorization(true).await
        }
        // These only show something.
        PairingRequest::DisplayPinCode { .. } | PairingRequest::DisplayPasskey { .. } => Ok(()),
    }
}

/// Turns down a pairing request, or stops the pairing it's showing a code for.
pub async fn reject_request(request: &PairingRequest) {
    let bluetooth = bluetooth_service();
    if matches!(
        request,
        PairingRequest::DisplayPinCode { .. } | PairingRequest::DisplayPasskey { .. }
    ) {
        let path = request_device(request);
        let devices = bluetooth.devices.get();
        if let Some(device) = devices.iter().find(|d| d.object_path == *path)
            && let Err(e) = device.cancel_pairing().await
        {
            warn!(error = %e, "cannot cancel Bluetooth pairing");
        }
    }
    bluetooth.cancel_pending_request().await;
}

#[proxy(interface = "org.bluez.Device1", default_service = "org.bluez")]
trait Device1 {
    #[zbus(property(emits_changed_signal = "false"))]
    fn wake_allowed(&self) -> zbus::Result<bool>;
}

/// Whether the device can wake this PC from suspend. BlueZ leaves the property
/// out for devices that can't, which wayle-bluetooth reports as `false`.
pub async fn supports_wake(device: &Device) -> bool {
    let read = async {
        let connection = Connection::system().await?;
        Device1Proxy::builder(&connection)
            .path(device.object_path.as_str())
            .build()
            .await?
            .wake_allowed()
            .await
    };
    read.await.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failures_are_recognized() {
        for (name, message, expected) in [
            ("AuthenticationRejected", "", BluetoothFailure::Canceled),
            ("AuthenticationFailed", "", BluetoothFailure::Refused),
            (
                "ConnectionAttemptFailed",
                "Page Timeout",
                BluetoothFailure::NoResponse,
            ),
            (
                "Failed",
                "br-connection-page-timeout",
                BluetoothFailure::NoResponse,
            ),
            (
                "Failed",
                "br-connection-key-missing",
                BluetoothFailure::Refused,
            ),
            ("Failed", "br-connection-unknown", BluetoothFailure::Other),
            ("NotReady", "", BluetoothFailure::Other),
        ] {
            let name = format!("org.bluez.Error.{name}");
            assert_eq!(BluetoothFailure::from_bluez(&name, message), expected);
        }
    }

    #[test]
    fn codes_are_checked() {
        let device_path = OwnedObjectPath::try_from("/dev").unwrap();
        let pin = PairingRequest::RequestPinCode {
            device_path: device_path.clone(),
        };
        let passkey = PairingRequest::RequestPasskey { device_path };
        assert!(is_valid_code(&pin, "0000") && is_valid_code(&pin, "abc"));
        assert!(!is_valid_code(&pin, "") && !is_valid_code(&pin, "12345678901234567"));
        assert!(is_valid_code(&passkey, "012345"));
        for bad in ["", "1234567", "12a4", "+123"] {
            assert!(!is_valid_code(&passkey, bad), "{bad}");
        }
    }
}
