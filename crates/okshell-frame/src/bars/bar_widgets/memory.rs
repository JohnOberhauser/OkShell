use okshell_config::schema::bars::{ClickActions, UsageClickAction};
use okshell_i18n::t;
use okshell_services::sys_info_service;
use okshell_utils::launch::run_shell_command;
use okshell_utils::sys_info::{format_used_of_total, spawn_memory_watcher};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

use crate::bars::click_actions::connect_click_actions;
use crate::common_widgets::usage_ring::UsageRing;

#[derive(Debug, Clone)]
pub(crate) struct MemoryUsageModel {
    ring: UsageRing,
}

#[derive(Debug)]
pub(crate) enum MemoryUsageInput {}

#[derive(Debug)]
pub(crate) enum MemoryUsageOutput {
    Clicked,
}

pub(crate) struct MemoryUsageInit {
    pub clicks: ClickActions<UsageClickAction>,
}

#[derive(Debug)]
pub(crate) enum MemoryUsageCommandOutput {
    MemoryStateChanged,
}

#[relm4::component(pub)]
impl Component for MemoryUsageModel {
    type CommandOutput = MemoryUsageCommandOutput;
    type Input = MemoryUsageInput;
    type Output = MemoryUsageOutput;
    type Init = MemoryUsageInit;

    view! {
        #[root]
        gtk::Button {
            set_css_classes: &["memory-usage-bar-widget", "ok-button-surface", "ok-bar-widget"],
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
        spawn_memory_watcher(&sender, || MemoryUsageCommandOutput::MemoryStateChanged);

        let model = MemoryUsageModel {
            ring: UsageRing::new("memory-symbolic"),
        };

        let ring_widget = model.ring.widget();
        let widgets = view_output!();

        connect_click_actions(&root, params.clicks, move |click| match click.action {
            UsageClickAction::Nothing => {}
            UsageClickAction::OpenMenu => {
                sender
                    .output(MemoryUsageOutput::Clicked)
                    .unwrap_or_default();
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
            MemoryUsageCommandOutput::MemoryStateChanged => {
                let memory = sys_info_service().memory.get();
                self.ring.set_value(memory.usage_percent as f64);
                let usage = format!(
                    "{} ({:.0}%)",
                    format_used_of_total(memory.used_bytes, memory.total_bytes),
                    memory.usage_percent
                );
                root.set_tooltip_text(Some(&t!("sysinfo-tooltip-memory", usage = usage)));
            }
        }
    }
}
