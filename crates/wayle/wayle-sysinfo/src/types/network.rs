/// Network interface metrics.
#[derive(Debug, Clone, PartialEq)]
pub struct NetworkData {
    /// Interface name (e.g., "eth0", "wlan0").
    pub interface: String,

    /// Whether the interface is backed by hardware, unlike loopback, bridges, veths,
    /// and tunnels.
    pub physical: bool,

    /// Bytes received since last poll.
    pub rx_bytes: u64,

    /// Bytes transmitted since last poll.
    pub tx_bytes: u64,

    /// Receive rate in bytes per second.
    pub rx_bytes_per_sec: u64,

    /// Transmit rate in bytes per second.
    pub tx_bytes_per_sec: u64,
}

/// Traffic rates summed over the physical interfaces, which keeps out local traffic
/// and avoids counting VPN traffic twice.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NetworkRates {
    /// Receive rate in bytes per second.
    pub rx_bytes_per_sec: u64,

    /// Transmit rate in bytes per second.
    pub tx_bytes_per_sec: u64,
}

impl NetworkRates {
    pub(crate) fn sum(interfaces: &[NetworkData]) -> Self {
        interfaces
            .iter()
            .filter(|net| net.physical)
            .fold(Self::default(), |sum, net| Self {
                rx_bytes_per_sec: sum.rx_bytes_per_sec + net.rx_bytes_per_sec,
                tx_bytes_per_sec: sum.tx_bytes_per_sec + net.tx_bytes_per_sec,
            })
    }
}
