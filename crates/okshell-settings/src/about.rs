//! About page: versions and hardware, which can be copied into a bug report.

use crate::rows::{clear, detail_row};
use crate::settings_clamp::SettingsClamp;
use futures::{Stream, StreamExt};
use okshell_common::compositor::compositor_name;
use okshell_i18n::t;
use okshell_services::sys_info_service;
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::pin::pin;
use std::time::Duration;
use tokio::process::Command;
use tokio::time::timeout;

/// How long the copy button shows that it worked.
const COPIED_DURATION: Duration = Duration::from_secs(2);
/// How long to wait for a detail before leaving it out.
const READ_TIMEOUT: Duration = Duration::from_secs(5);
const BYTES_PER_GB: f64 = 1024.0 * 1024.0 * 1024.0;

#[derive(Debug, Default)]
pub(crate) struct AboutModel {
    os: String,
    kernel: String,
    compositor: String,
    cpu: String,
    gpus: Vec<String>,
    memory_bytes: u64,
    /// Whether reading the details that take a moment has started.
    requested: bool,
    copied: bool,
}

#[derive(Debug)]
pub(crate) enum AboutInput {
    Shown,
    Copy,
}

#[derive(Debug)]
pub(crate) enum AboutCommandOutput {
    CompositorVersion(Option<String>),
    Cpu(Option<String>),
    Gpus(Option<Vec<String>>),
    Memory(Option<u64>),
    CopiedShown,
}

#[relm4::component(pub)]
impl Component for AboutModel {
    type CommandOutput = AboutCommandOutput;
    type Input = AboutInput;
    type Output = ();
    type Init = ();

    view! {
        #[root]
        gtk::ScrolledWindow {
            set_vscrollbar_policy: gtk::PolicyType::Automatic,
            set_hscrollbar_policy: gtk::PolicyType::Never,
            set_propagate_natural_height: false,
            set_propagate_natural_width: false,
            set_hexpand: true,
            set_vexpand: true,
            // All pages are created with the window, but this one is rarely opened.
            connect_map => AboutInput::Shown,

            SettingsClamp::new(720) {
                set_hexpand: true,

                #[wrap(Some)]
                set_child = &gtk::Box {
                    add_css_class: "settings-page",
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 24,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,

                        gtk::Label {
                            set_css_classes: &["label-xl-bold", "settings-page-title"],
                            set_label: &t!("about-page-title"),
                            set_halign: gtk::Align::Start,
                            set_hexpand: true,
                        },

                        gtk::Button {
                            set_css_classes: &["label-medium", "ok-button-primary"],
                            set_valign: gtk::Align::Center,
                            #[watch]
                            set_label: &if model.copied { t!("about-copied") } else { t!("about-copy") },
                            connect_clicked => AboutInput::Copy,
                        },
                    },

                    // Filled by show_details().
                    #[name = "details"]
                    gtk::Box {
                        add_css_class: "settings-group",
                        set_orientation: gtk::Orientation::Vertical,
                    },
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = AboutModel {
            os: glib::os_info("PRETTY_NAME")
                .map_or_else(|| "Linux".to_owned(), |name| name.to_string()),
            kernel: std::fs::read_to_string("/proc/sys/kernel/osrelease")
                .map(|release| release.trim().to_owned())
                .unwrap_or_default(),
            compositor: compositor_name(),
            ..Default::default()
        };
        let widgets = view_output!();
        show_details(&widgets.details, &model.details());

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, root: &Self::Root) {
        match message {
            AboutInput::Shown => {
                if !std::mem::replace(&mut self.requested, true) {
                    read_details(&sender, self.compositor.clone());
                }
            }
            AboutInput::Copy => {
                root.clipboard().set_text(&details_text(&self.details()));
                self.copied = true;
                sender.oneshot_command(async {
                    tokio::time::sleep(COPIED_DURATION).await;
                    AboutCommandOutput::CopiedShown
                });
            }
        }
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        let details_changed = !matches!(message, AboutCommandOutput::CopiedShown);
        match message {
            AboutCommandOutput::CompositorVersion(version) => {
                if let Some(version) = version {
                    self.compositor = format!("{} {version}", self.compositor);
                }
            }
            AboutCommandOutput::Cpu(cpu) => self.cpu = cpu.unwrap_or_default(),
            AboutCommandOutput::Gpus(gpus) => self.gpus = gpus.unwrap_or_default(),
            AboutCommandOutput::Memory(bytes) => self.memory_bytes = bytes.unwrap_or_default(),
            AboutCommandOutput::CopiedShown => self.copied = false,
        }
        if details_changed {
            show_details(&widgets.details, &self.details());
        }
        self.update_view(widgets, sender);
    }
}

impl AboutModel {
    /// The titles and values to show. What isn't known, or not yet, is left out.
    fn details(&self) -> Vec<(String, String)> {
        let memory = if self.memory_bytes > 0 {
            format!("{:.1} GB", self.memory_bytes as f64 / BYTES_PER_GB)
        } else {
            String::new()
        };

        let mut details = vec![
            (t!("about-version"), env!("CARGO_PKG_VERSION").to_owned()),
            (t!("about-os"), self.os.clone()),
            (t!("about-kernel"), self.kernel.clone()),
            (t!("about-compositor"), self.compositor.clone()),
            (t!("about-cpu"), self.cpu.clone()),
        ];
        details.extend(self.gpus.iter().map(|gpu| (t!("about-gpu"), gpu.clone())));
        details.push((t!("about-memory"), memory));
        details.retain(|(_, value)| !value.is_empty());
        details
    }
}

fn show_details(list: &gtk::Box, details: &[(String, String)]) {
    clear(list);
    for (title, value) in details {
        list.append(&detail_row(title, value));
    }
}

fn details_text(details: &[(String, String)]) -> String {
    details
        .iter()
        .map(|(title, value)| format!("{title}: {value}\n"))
        .collect()
}

/// Reads each detail once. The system info is only read while it's watched, so
/// the watchers end with the first value.
fn read_details(sender: &ComponentSender<AboutModel>, compositor: String) {
    sender.oneshot_command(async move {
        AboutCommandOutput::CompositorVersion(compositor_version(&compositor).await)
    });
    sender.oneshot_command(async {
        let cpu = first(sys_info_service().cpu.watch(), |cpu| !cpu.model.is_empty()).await;
        AboutCommandOutput::Cpu(cpu.map(|cpu| cpu.model))
    });
    sender.oneshot_command(async {
        let gpus = first(sys_info_service().gpus.watch(), |gpus| !gpus.is_empty()).await;
        AboutCommandOutput::Gpus(gpus.map(|gpus| gpus.into_iter().map(|gpu| gpu.name).collect()))
    });
    sender.oneshot_command(async {
        let memory = first(sys_info_service().memory.watch(), |m| m.total_bytes > 0).await;
        AboutCommandOutput::Memory(memory.map(|memory| memory.total_bytes))
    });
}

/// The first value that is `ready`, unless it takes too long.
async fn first<T>(values: impl Stream<Item = T>, ready: impl Fn(&T) -> bool) -> Option<T> {
    let mut values = pin!(values.filter(|value| std::future::ready(ready(value))));
    timeout(READ_TIMEOUT, values.next()).await.ok().flatten()
}

async fn compositor_version(name: &str) -> Option<String> {
    let (program, arg) = match name {
        "Hyprland" => ("hyprctl", "version"),
        "Niri" => ("niri", "--version"),
        "Sway" => ("sway", "--version"),
        _ => return None,
    };
    let output = Command::new(program).arg(arg).kill_on_drop(true).output();
    let output = timeout(READ_TIMEOUT, output).await.ok()?.ok()?;
    parse_version(&String::from_utf8_lossy(&output.stdout))
}

/// The first word that looks like a version, e.g. "1.11" in "sway version 1.11".
fn parse_version(output: &str) -> Option<String> {
    output
        .split_whitespace()
        .map(|word| word.strip_prefix('v').unwrap_or(word))
        .find(|word| word.starts_with(|c: char| c.is_ascii_digit()) && word.contains('.'))
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_found() {
        for (output, version) in [
            (
                "Hyprland 0.52.1 built from branch v0.52.1 at commit 967c3c7404",
                Some("0.52.1"),
            ),
            ("niri 25.11 (b35bcae)", Some("25.11")),
            ("sway version 1.11", Some("1.11")),
            ("sway version v1.12-dev", Some("1.12-dev")),
            ("", None),
        ] {
            assert_eq!(parse_version(output).as_deref(), version);
        }
    }

    #[test]
    fn unknown_details_are_left_out() {
        let model = AboutModel {
            os: "Arch Linux".into(),
            gpus: vec!["GPU A".into(), "GPU B".into()],
            ..Default::default()
        };
        let values: Vec<_> = model.details().into_iter().map(|(_, v)| v).collect();
        assert_eq!(
            values,
            [env!("CARGO_PKG_VERSION"), "Arch Linux", "GPU A", "GPU B"]
        );
    }
}
