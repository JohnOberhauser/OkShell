use okshell_config::schema::bars::{NetworkUsageBarConfig, UsageClickAction};
use okshell_i18n::t;
use okshell_utils::launch::run_shell_command;
use okshell_utils::network_usage::{NetworkUsage, format_rate, rate_percent};
use okshell_utils::sys_info::spawn_network_usage_watcher;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

use crate::bars::click_actions::connect_click_actions;
use crate::common_widgets::usage_ring::SplitUsageRing;

/// Download (left) and upload (right) speed as two half rings.
#[derive(Debug, Clone)]
pub(crate) struct NetworkUsageModel {
    ring: SplitUsageRing,
    /// Mbit/s at which an arc is full.
    max_speed_mbps: u32,
}

#[derive(Debug)]
pub(crate) enum NetworkUsageInput {}

#[derive(Debug)]
pub(crate) enum NetworkUsageOutput {
    Clicked,
}

pub(crate) struct NetworkUsageInit {
    pub(crate) config: NetworkUsageBarConfig,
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
        gtk::Button {
            set_css_classes: &["network-usage-bar-widget", "ok-button-surface", "ok-bar-widget"],
            set_hexpand: false,
            set_vexpand: false,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            #[local_ref]
            ring_widget -> gtk::Overlay {
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,
            },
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
            max_speed_mbps: params.config.usage.max_speed_mbps,
        };

        let ring_widget = model.ring.widget();
        let widgets = view_output!();

        connect_click_actions(&root, params.config.clicks, move |click| {
            match click.action {
                UsageClickAction::Nothing => {}
                UsageClickAction::OpenMenu => {
                    sender
                        .output(NetworkUsageOutput::Clicked)
                        .unwrap_or_default();
                }
                UsageClickAction::RunCommand => run_shell_command(&click.command),
            }
        });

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
                let usage = NetworkUsage::current();

                self.ring.set_values(
                    rate_percent(usage.download_rate, self.max_speed_mbps),
                    rate_percent(usage.upload_rate, self.max_speed_mbps),
                );
                root.set_tooltip_text(Some(&t!(
                    "sysinfo-tooltip-network",
                    download = format_rate(usage.download_rate),
                    upload = format_rate(usage.upload_rate)
                )));
            }
        }
    }
}
