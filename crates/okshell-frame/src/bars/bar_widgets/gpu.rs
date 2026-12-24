use okshell_config::schema::bars::{ClickActions, UsageClickAction};
use okshell_i18n::t;
use okshell_services::sys_info_service;
use okshell_utils::launch::run_shell_command;
use okshell_utils::sys_info::spawn_gpu_watcher;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use wayle_sysinfo::types::GpuData;

use crate::bars::click_actions::connect_click_actions;
use crate::common_widgets::usage_ring::UsageRing;

#[derive(Debug, Clone)]
pub(crate) struct GpuUsageModel {
    ring: UsageRing,
}

#[derive(Debug)]
pub(crate) enum GpuUsageInput {}

#[derive(Debug)]
pub(crate) enum GpuUsageOutput {
    Clicked,
}

pub(crate) struct GpuUsageInit {
    pub clicks: ClickActions<UsageClickAction>,
}

#[derive(Debug)]
pub(crate) enum GpuUsageCommandOutput {
    GpusChanged,
}

#[relm4::component(pub)]
impl Component for GpuUsageModel {
    type CommandOutput = GpuUsageCommandOutput;
    type Input = GpuUsageInput;
    type Output = GpuUsageOutput;
    type Init = GpuUsageInit;

    view! {
        #[root]
        gtk::Button {
            set_css_classes: &["gpu-usage-bar-widget", "ok-button-surface", "ok-bar-widget"],
            // Until it's known that there is a GPU.
            set_visible: false,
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
        spawn_gpu_watcher(&sender, || GpuUsageCommandOutput::GpusChanged);

        let model = GpuUsageModel {
            ring: UsageRing::new("gpu-symbolic"),
        };

        let ring_widget = model.ring.widget();
        let widgets = view_output!();

        connect_click_actions(&root, params.clicks, move |click| match click.action {
            UsageClickAction::Nothing => {}
            UsageClickAction::OpenMenu => {
                sender.output(GpuUsageOutput::Clicked).unwrap_or_default();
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
            GpuUsageCommandOutput::GpusChanged => {
                let gpus = sys_info_service().gpus.get();
                root.set_visible(!gpus.is_empty());

                // The one doing the work, e.g. not the one built into the CPU.
                let usage = gpus
                    .iter()
                    .filter_map(|gpu| gpu.usage_percent)
                    .fold(0.0, f32::max);
                self.ring.set_value(usage as f64);
                root.set_tooltip_text(Some(&tooltip(&gpus)));
            }
        }
    }
}

fn tooltip(gpus: &[GpuData]) -> String {
    match gpus {
        [gpu] => t!("sysinfo-tooltip-gpu", usage = summary(gpu)).to_string(),
        gpus => gpus
            .iter()
            .map(|gpu| format!("{}: {}", gpu.name, summary(gpu)))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// For example "45%  62°C".
fn summary(gpu: &GpuData) -> String {
    if gpu.asleep {
        return t!("sysinfo-gpu-asleep").to_string();
    }
    let usage = gpu.usage_percent.map(|usage| format!("{usage:.0}%"));
    let temp = gpu.temperature_celsius.map(|temp| format!("{temp:.0}°C"));
    [usage, temp]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("  ")
}
