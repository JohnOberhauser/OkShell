//! Network throughput, shared by the bar and menu usage widgets.

use okshell_services::sys_info_service;
use std::path::Path;

/// Rates at or below this (bytes per second) count as idle.
const MIN_RATE: f64 = 1_000.0;
const BYTES_PER_SEC_PER_MBPS: f64 = 125_000.0;

/// Traffic summed over the physical interfaces.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NetworkUsage {
    /// Bytes per second.
    pub download_rate: u64,
    /// Bytes per second.
    pub upload_rate: u64,
    /// Bytes received since the interfaces came up, normally at boot.
    pub downloaded: u64,
    /// Bytes sent since the interfaces came up, normally at boot.
    pub uploaded: u64,
}

impl NetworkUsage {
    pub fn current() -> Self {
        sys_info_service()
            .network
            .get()
            .iter()
            .filter(|net| is_physical(&net.interface))
            .fold(Self::default(), |sum, net| Self {
                download_rate: sum.download_rate + net.rx_bytes_per_sec,
                upload_rate: sum.upload_rate + net.tx_bytes_per_sec,
                downloaded: sum.downloaded + net.rx_bytes,
                uploaded: sum.uploaded + net.tx_bytes,
            })
    }
}

/// Only interfaces backed by hardware have a `device` link. Skipping the rest
/// (loopback, bridges, veths, tunnels) keeps out local traffic and avoids
/// counting VPN traffic twice.
fn is_physical(interface: &str) -> bool {
    Path::new("/sys/class/net")
        .join(interface)
        .join("device")
        .exists()
}

/// Where `rate` (bytes per second) sits between idle and `max_speed_mbps` on a
/// log scale, as a percentage.
pub fn rate_percent(rate: u64, max_speed_mbps: u32) -> f64 {
    let rate = rate as f64;
    if rate <= MIN_RATE {
        return 0.0;
    }
    let max_rate = max_speed_mbps.max(1) as f64 * BYTES_PER_SEC_PER_MBPS;
    ((rate / MIN_RATE).ln() / (max_rate / MIN_RATE).ln() * 100.0).min(100.0)
}

pub fn format_rate(bytes_per_sec: u64) -> String {
    format!("{}/s", format_bytes(bytes_per_sec))
}

pub fn format_bytes(bytes: u64) -> String {
    let bytes = bytes as f64;
    // The cutoffs sit just below the next unit so rounding never shows "1000 KB".
    if bytes < 1e3 {
        format!("{bytes:.0} B")
    } else if bytes < 999.5e3 {
        format!("{:.0} KB", bytes / 1e3)
    } else if bytes < 999.95e6 {
        format!("{:.1} MB", bytes / 1e6)
    } else if bytes < 999.95e9 {
        format!("{:.1} GB", bytes / 1e9)
    } else {
        format!("{:.1} TB", bytes / 1e12)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_percent_covers_the_whole_range() {
        assert_eq!(rate_percent(0, 1000), 0.0);
        assert_eq!(rate_percent(1_000, 1000), 0.0);
        assert_eq!(rate_percent(125_000_000, 1000), 100.0);
        assert_eq!(rate_percent(u64::MAX, 1000), 100.0);
    }

    #[test]
    fn rate_percent_gives_each_factor_of_ten_an_equal_step() {
        let first = rate_percent(10_000, 1000);
        let second = rate_percent(100_000, 1000);
        assert!((second - 2.0 * first).abs() < 1e-9);
    }

    #[test]
    fn rate_percent_works_with_the_lowest_maximum() {
        assert_eq!(rate_percent(125_000, 1), 100.0);
        assert_eq!(rate_percent(50_000, 0), rate_percent(50_000, 1));
        let percent = rate_percent(50_000, 1);
        assert!(percent > 0.0 && percent < 100.0);
    }

    #[test]
    fn format_bytes_picks_readable_units() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(340_000), "340 KB");
        assert_eq!(format_bytes(999_900), "1.0 MB");
        assert_eq!(format_bytes(12_400_000), "12.4 MB");
        assert_eq!(format_bytes(999_990_000), "1.0 GB");
        assert_eq!(format_bytes(2_500_000_000_000), "2.5 TB");
        assert_eq!(format_rate(12_400_000), "12.4 MB/s");
    }
}
