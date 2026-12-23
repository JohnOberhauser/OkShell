use okshell_config::schema::bars::{ClickActions, UsageClickAction};
use okshell_i18n::t;
use okshell_services::sys_info_service;
use okshell_utils::launch::run_shell_command;
use okshell_utils::sys_info::spawn_cpu_watcher;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

use crate::bars::click_actions::connect_click_actions;
use crate::common_widgets::usage_ring::UsageRing;

#[derive(Debug, Clone)]
pub(crate) struct CpuUsageModel {
    ring: UsageRing,
}

#[derive(Debug)]
pub(crate) enum CpuUsageInput {}

#[derive(Debug)]
pub(crate) enum CpuUsageOutput {
    Clicked,
}

pub(crate) struct CpuUsageInit {
    pub clicks: ClickActions<UsageClickAction>,
}

#[derive(Debug)]
pub(crate) enum CpuUsageCommandOutput {
    CpuStateChanged,
}

#[relm4::component(pub)]
impl Component for CpuUsageModel {
    type CommandOutput = CpuUsageCommandOutput;
    type Input = CpuUsageInput;
    type Output = CpuUsageOutput;
    type Init = CpuUsageInit;

    view! {
        #[root]
        gtk::Button {
            set_css_classes: &["cpu-usage-bar-widget", "ok-button-surface", "ok-bar-widget"],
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
        spawn_cpu_watcher(&sender, || CpuUsageCommandOutput::CpuStateChanged);

        let model = CpuUsageModel {
            ring: UsageRing::new("cpu-symbolic"),
        };

        let ring_widget = model.ring.widget();
        let widgets = view_output!();

        connect_click_actions(&root, params.clicks, move |click| match click.action {
            UsageClickAction::Nothing => {}
            UsageClickAction::OpenMenu => {
                sender.output(CpuUsageOutput::Clicked).unwrap_or_default();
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
            CpuUsageCommandOutput::CpuStateChanged => {
                let cpu = sys_info_service().cpu.get();
                self.ring.set_value(cpu.usage_percent as f64);

                let mut usage = format!("{:.0}%", cpu.usage_percent);
                if let Some(temp) = cpu.temperature_celsius {
                    usage.push_str(&format!("  {temp:.0}°C"));
                }
                root.set_tooltip_text(Some(&t!("sysinfo-tooltip-cpu", usage = usage)));
            }
        }
    }
}
