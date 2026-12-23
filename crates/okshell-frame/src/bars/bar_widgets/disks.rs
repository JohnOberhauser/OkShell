use std::path::Path;

use okshell_config::schema::bars::{ClickActions, UsageClickAction};
use okshell_i18n::t;
use okshell_services::sys_info_service;
use okshell_utils::launch::run_shell_command;
use okshell_utils::sys_info::{format_used_of_total, spawn_disk_watcher};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

use crate::bars::click_actions::connect_click_actions;
use crate::common_widgets::usage_ring::UsageRing;

#[derive(Debug, Clone)]
pub(crate) struct DisksUsageModel {
    ring: UsageRing,
}

#[derive(Debug)]
pub(crate) enum DisksUsageInput {}

#[derive(Debug)]
pub(crate) enum DisksUsageOutput {
    Clicked,
}

pub(crate) struct DisksUsageInit {
    pub clicks: ClickActions<UsageClickAction>,
}

#[derive(Debug)]
pub(crate) enum DisksUsageCommandOutput {
    DisksStateChanged,
}

#[relm4::component(pub)]
impl Component for DisksUsageModel {
    type CommandOutput = DisksUsageCommandOutput;
    type Input = DisksUsageInput;
    type Output = DisksUsageOutput;
    type Init = DisksUsageInit;

    view! {
        #[root]
        gtk::Button {
            set_css_classes: &["disk-usage-bar-widget", "ok-button-surface", "ok-bar-widget"],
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
        spawn_disk_watcher(&sender, || DisksUsageCommandOutput::DisksStateChanged);

        let model = DisksUsageModel {
            ring: UsageRing::new("disk-symbolic"),
        };

        let ring_widget = model.ring.widget();
        let widgets = view_output!();

        connect_click_actions(&root, params.clicks, move |click| match click.action {
            UsageClickAction::Nothing => {}
            UsageClickAction::OpenMenu => {
                sender.output(DisksUsageOutput::Clicked).unwrap_or_default();
            }
            UsageClickAction::RunCommand => run_shell_command(&click.command),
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
            DisksUsageCommandOutput::DisksStateChanged => {
                let disks = sys_info_service().disks.get();
                if let Some(disk) = disks.iter().find(|d| d.mount_point == Path::new("/")) {
                    self.ring.set_value(disk.usage_percent as f64);
                    let usage = format!(
                        "{} ({:.0}%)",
                        format_used_of_total(disk.used_bytes, disk.total_bytes),
                        disk.usage_percent
                    );
                    root.set_tooltip_text(Some(&t!("sysinfo-tooltip-disk", usage = usage)));
                }
            }
        }
    }
}
