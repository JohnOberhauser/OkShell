use std::path::Path;

use okshell_config::schema::bars::NetworkUsageConfig;
use okshell_services::sys_info_service;
use okshell_utils::sys_info::spawn_network_usage_watcher;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

use crate::common_widgets::usage_ring::SplitUsageRing;

/// Rates at or below this (bytes per second) show as an empty arc.
const MIN_RATE: f64 = 1_000.0;
const BYTES_PER_SEC_PER_MBPS: f64 = 125_000.0;

/// Download (left) and upload (right) speed as two half rings.
#[derive(Debug, Clone)]
pub(crate) struct NetworkUsageModel {
    ring: SplitUsageRing,
    /// Bytes per second at which an arc is full.
    max_rate: f64,
}

#[derive(Debug)]
pub(crate) enum NetworkUsageInput {}

#[derive(Debug)]
pub(crate) enum NetworkUsageOutput {}

pub(crate) struct NetworkUsageInit {
    pub(crate) config: NetworkUsageConfig,
}

#[derive(Debug)]
pub(crate) enum NetworkUsageCommandOutput {
    UsageChanged,
}

#[relm4::component(pub)]
impl Component for NetworkUsageModel {
    type CommandOutput = NetworkUsageCommandOutput;
    type Input = NetworkUsageInput;
    type Output = NetworkUsageOutput;
    type Init = NetworkUsageInit;

    view! {
        #[root]
        gtk::Box {
            set_css_classes: &["network-usage-bar-widget", "ok-button-surface", "ok-bar-widget"],
            set_hexpand: false,
            set_vexpand: false,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            #[local_ref]
            ring_widget -> gtk::Overlay {},
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_network_usage_watcher(&sender, || NetworkUsageCommandOutput::UsageChanged);

        let model = NetworkUsageModel {
            ring: SplitUsageRing::new("network-transmit-receive-symbolic"),
            max_rate: params.config.max_speed_mbps.max(1) as f64 * BYTES_PER_SEC_PER_MBPS,
        };

        let ring_widget = model.ring.widget();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            NetworkUsageCommandOutput::UsageChanged => {
                let (download, upload) = sys_info_service()
                    .network
                    .get()
                    .iter()
                    .filter(|net| is_physical(&net.interface))
                    .fold((0, 0), |(rx, tx), net| {
                        (rx + net.rx_bytes_per_sec, tx + net.tx_bytes_per_sec)
                    });

                self.ring.set_values(
                    rate_percent(download, self.max_rate),
                    rate_percent(upload, self.max_rate),
                );
                root.set_tooltip_text(Some(&format!(
                    "↓ {}  ↑ {}",
                    format_rate(download),
                    format_rate(upload)
                )));
            }
        }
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

/// Where `rate` sits between `MIN_RATE` and `max_rate` on a log scale, as a
/// percentage.
fn rate_percent(rate: u64, max_rate: f64) -> f64 {
    let rate = rate as f64;
    if rate <= MIN_RATE {
        return 0.0;
    }
    ((rate / MIN_RATE).ln() / (max_rate / MIN_RATE).ln() * 100.0).min(100.0)
}

fn format_rate(rate: u64) -> String {
    let rate = rate as f64;
    // The cutoffs sit just below the next unit so rounding never shows "1000 KB/s".
    if rate < 1e3 {
        format!("{rate:.0} B/s")
    } else if rate < 999.5e3 {
        format!("{:.0} KB/s", rate / 1e3)
    } else if rate < 999.95e6 {
        format!("{:.1} MB/s", rate / 1e6)
    } else {
        format!("{:.1} GB/s", rate / 1e9)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIGABIT: f64 = 1000.0 * BYTES_PER_SEC_PER_MBPS;

    #[test]
    fn rate_percent_covers_the_whole_range() {
        assert_eq!(rate_percent(0, GIGABIT), 0.0);
        assert_eq!(rate_percent(1_000, GIGABIT), 0.0);
        assert_eq!(rate_percent(125_000_000, GIGABIT), 100.0);
        assert_eq!(rate_percent(u64::MAX, GIGABIT), 100.0);
    }

    #[test]
    fn rate_percent_gives_each_factor_of_ten_an_equal_step() {
        let first = rate_percent(10_000, GIGABIT);
        let second = rate_percent(100_000, GIGABIT);
        assert!((second - 2.0 * first).abs() < 1e-9);
    }

    #[test]
    fn rate_percent_works_with_the_lowest_maximum() {
        assert_eq!(rate_percent(125_000, BYTES_PER_SEC_PER_MBPS), 100.0);
        let percent = rate_percent(50_000, BYTES_PER_SEC_PER_MBPS);
        assert!(percent > 0.0 && percent < 100.0);
    }

    #[test]
    fn format_rate_picks_readable_units() {
        assert_eq!(format_rate(0), "0 B/s");
        assert_eq!(format_rate(340_000), "340 KB/s");
        assert_eq!(format_rate(999_900), "1.0 MB/s");
        assert_eq!(format_rate(12_400_000), "12.4 MB/s");
        assert_eq!(format_rate(999_990_000), "1.0 GB/s");
    }
}
