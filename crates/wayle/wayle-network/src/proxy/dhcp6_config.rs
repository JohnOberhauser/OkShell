//! NetworkManager DHCP6 Configuration interface.

use std::collections::HashMap;

use zbus::{OwnedVariant, proxy};

#[proxy(
    default_service = "org.freedesktop.NetworkManager",
    interface = "org.freedesktop.NetworkManager.DHCP6Config"
)]
pub(crate) trait DHCP6Config {
    /// Configuration options returned by a DHCP server.
    #[zbus(property)]
    fn options(&self) -> zbus::Result<HashMap<String, OwnedVariant>>;
}
