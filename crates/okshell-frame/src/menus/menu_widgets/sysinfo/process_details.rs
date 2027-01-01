//! The page of the processes widget that shows one process and sends it signals.

use std::io;
use std::sync::Arc;

use okshell_i18n::t;
use okshell_utils::sys_info::format_memory;
use relm4::gtk::prelude::*;
use relm4::gtk::{glib, pango};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use tracing::warn;
use wayle_sysinfo::types::{ProcessData, ProcessState};
use wayle_sysinfo::{ProcessHandle, ProcessSignal};

/// Signals in the dropdown. Terminate and kill have their own buttons.
const OTHER_SIGNALS: [ProcessSignal; 7] = [
    ProcessSignal::Stop,
    ProcessSignal::Continue,
    ProcessSignal::Interrupt,
    ProcessSignal::Hangup,
    ProcessSignal::Quit,
    ProcessSignal::User1,
    ProcessSignal::User2,
];

pub(crate) struct ProcessDetailsModel {
    process: Option<ProcessData>,
    /// Missing once the process has ended.
    handle: Option<ProcessHandle>,
    parent: String,
    signals: gtk::StringList,
    selected_signal: ProcessSignal,
    confirming_kill: bool,
    message: String,
}

#[derive(Debug)]
pub(crate) enum ProcessDetailsInput {
    Open(ProcessData),
    /// Lets go of the process.
    Close,
    /// New readings of all processes.
    Update(Arc<[ProcessData]>),
    SignalSelected(ProcessSignal),
    SendSelected,
    Terminate,
    Kill,
    CancelKill,
    ConfirmKill,
}

#[derive(Debug)]
pub(crate) enum ProcessDetailsOutput {
    Back,
}

#[relm4::component(pub(crate))]
impl Component for ProcessDetailsModel {
    type CommandOutput = ();
    type Input = ProcessDetailsInput;
    type Output = ProcessDetailsOutput;
    type Init = ();

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 12,

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 8,

                gtk::Button {
                    set_css_classes: &["ok-button-surface", "ok-button-medium"],
                    set_tooltip_text: Some(&t!("common-back")),
                    connect_clicked[sender] => move |_| {
                        let _ = sender.output(ProcessDetailsOutput::Back);
                    },

                    gtk::Image {
                        set_icon_name: Some("menu-left-symbolic"),
                    },
                },

                gtk::Label {
                    add_css_class: "label-large-bold",
                    set_hexpand: true,
                    set_xalign: 0.0,
                    set_ellipsize: pango::EllipsizeMode::End,
                    #[watch]
                    set_label: model.process.as_ref().map_or("", |p| p.name.as_str()),
                },
            },

            #[name = "grid"]
            gtk::Grid {
                set_column_spacing: 16,
                set_row_spacing: 6,
            },

            gtk::Label {
                add_css_class: "label-small-variant",
                set_xalign: 0.0,
                set_wrap: true,
                #[watch]
                set_visible: !model.message.is_empty(),
                #[watch]
                set_label: &model.message,
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_homogeneous: true,
                set_spacing: 8,
                #[watch]
                set_visible: model.handle.is_some() && !model.confirming_kill,

                gtk::Button {
                    set_css_classes: &["ok-button-surface", "ok-button-surface-bordered"],
                    set_tooltip_text: Some(&t!("sysinfo-process-terminate-description")),
                    connect_clicked => ProcessDetailsInput::Terminate,

                    gtk::Label {
                        set_label: &t!("sysinfo-process-terminate"),
                    },
                },

                gtk::Button {
                    set_css_classes: &["ok-button-error", "ok-button-surface-bordered"],
                    set_tooltip_text: Some(&t!("sysinfo-process-kill-description")),
                    connect_clicked => ProcessDetailsInput::Kill,

                    gtk::Label {
                        set_label: &t!("sysinfo-process-kill"),
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 8,
                #[watch]
                set_visible: model.handle.is_some() && model.confirming_kill,

                gtk::Label {
                    add_css_class: "label-small",
                    set_xalign: 0.0,
                    set_wrap: true,
                    set_label: &t!("sysinfo-process-kill-confirm"),
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_homogeneous: true,
                    set_spacing: 8,

                    gtk::Button {
                        set_css_classes: &["ok-button-surface", "ok-button-surface-bordered"],
                        connect_clicked => ProcessDetailsInput::CancelKill,

                        gtk::Label {
                            set_label: &t!("common-cancel"),
                        },
                    },

                    gtk::Button {
                        set_css_classes: &["ok-button-error", "ok-button-surface-bordered"],
                        connect_clicked => ProcessDetailsInput::ConfirmKill,

                        gtk::Label {
                            set_label: &t!("sysinfo-process-kill"),
                        },
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 8,
                #[watch]
                set_visible: model.handle.is_some() && !model.confirming_kill,

                gtk::DropDown {
                    set_hexpand: true,
                    set_model: Some(&model.signals),
                    connect_selected_notify[sender] => move |dropdown| {
                        if let Some(signal) = OTHER_SIGNALS.get(dropdown.selected() as usize) {
                            sender.input(ProcessDetailsInput::SignalSelected(*signal));
                        }
                    },
                },

                gtk::Button {
                    set_css_classes: &["ok-button-surface", "ok-button-surface-bordered"],
                    connect_clicked => ProcessDetailsInput::SendSelected,

                    gtk::Label {
                        set_label: &t!("sysinfo-process-send-signal"),
                    },
                },
            },
        },

        #[name = "pid"]
        value_label() -> gtk::Label {
            #[watch]
            set_label: &model.value(|p| p.pid.to_string()),
        },
        #[name = "parent"]
        value_label() -> gtk::Label {
            #[watch]
            set_label: &model.parent,
        },
        #[name = "user"]
        value_label() -> gtk::Label {
            #[watch]
            set_label: &model.value(|p| p.user.clone()),
        },
        #[name = "state"]
        value_label() -> gtk::Label {
            #[watch]
            set_label: &model.value(|p| state_name(p.state)),
        },
        #[name = "cpu"]
        value_label() -> gtk::Label {
            #[watch]
            set_label: &model.value(|p| format!("{:.1}%", p.cpu_percent)),
        },
        #[name = "memory"]
        value_label() -> gtk::Label {
            #[watch]
            set_label: &model.value(|p| format_memory(p.memory_bytes)),
        },
        #[name = "started"]
        value_label() -> gtk::Label {
            #[watch]
            set_label: &model.value(|p| format_time(p.start_time)),
        },
        #[name = "command"]
        value_label() -> gtk::Label {
            #[watch]
            set_label: &model.value(|p| super::processes::short_command(p).to_owned()),
        },
    }

    fn init(
        _: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let names = OTHER_SIGNALS.map(signal_label);
        let model = ProcessDetailsModel {
            process: None,
            handle: None,
            parent: String::new(),
            signals: gtk::StringList::new(&names.each_ref().map(String::as_str)),
            selected_signal: OTHER_SIGNALS[0],
            confirming_kill: false,
            message: String::new(),
        };
        let widgets = view_output!();

        let rows = [
            (t!("sysinfo-process-pid"), &widgets.pid),
            (t!("sysinfo-process-parent"), &widgets.parent),
            (t!("sysinfo-process-user"), &widgets.user),
            (t!("sysinfo-process-state"), &widgets.state),
            (t!("sysinfo-cpu"), &widgets.cpu),
            (t!("sysinfo-memory"), &widgets.memory),
            (t!("sysinfo-process-started"), &widgets.started),
            (t!("sysinfo-process-command"), &widgets.command),
        ];
        for (row, (name, value)) in (0..).zip(rows) {
            let name = gtk::Label::builder()
                .label(name)
                .css_classes(["label-small-bold"])
                .xalign(0.0)
                .valign(gtk::Align::Start)
                .build();
            widgets.grid.attach(&name, 0, row, 1, 1);
            widgets.grid.attach(value, 1, row, 1, 1);
        }

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            ProcessDetailsInput::Open(process) => {
                self.confirming_kill = false;
                self.message.clear();
                self.parent = process
                    .parent_pid
                    .map(|p| p.to_string())
                    .unwrap_or_default();
                match ProcessHandle::open(&process) {
                    Ok(handle) => self.handle = Some(handle),
                    Err(err) => {
                        warn!(error = %err, pid = process.pid, "cannot open process");
                        self.set_ended();
                    }
                }
                self.process = Some(process);
            }
            ProcessDetailsInput::Close => self.handle = None,
            ProcessDetailsInput::Update(processes) => self.refresh(&processes),
            ProcessDetailsInput::SignalSelected(signal) => self.selected_signal = signal,
            ProcessDetailsInput::SendSelected => self.send(self.selected_signal),
            ProcessDetailsInput::Terminate => self.send(ProcessSignal::Terminate),
            ProcessDetailsInput::Kill => {
                self.message.clear();
                self.confirming_kill = true;
            }
            ProcessDetailsInput::CancelKill => self.confirming_kill = false,
            ProcessDetailsInput::ConfirmKill => {
                self.confirming_kill = false;
                self.send(ProcessSignal::Kill);
            }
        }
    }
}

impl ProcessDetailsModel {
    fn refresh(&mut self, processes: &[ProcessData]) {
        // After the process ended, keep showing what it last was.
        let (Some(process), Some(_)) = (&self.process, &self.handle) else {
            return;
        };
        let Some(current) = processes.iter().find(|p| p.is_same_process(process)) else {
            self.set_ended();
            return;
        };
        self.parent = match current.parent_pid {
            Some(pid) => processes
                .iter()
                .find(|p| p.pid == pid)
                .map_or_else(|| pid.to_string(), |p| format!("{} ({pid})", p.name)),
            None => t!("common-none"),
        };
        self.process = Some(current.clone());
    }

    fn send(&mut self, signal: ProcessSignal) {
        let Some(handle) = &self.handle else {
            return;
        };
        match handle.send(signal) {
            Ok(()) => self.message = t!("sysinfo-process-signal-sent", signal = signal.name()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => self.set_ended(),
            Err(err) if err.kind() == io::ErrorKind::PermissionDenied => {
                self.message = t!("sysinfo-process-not-permitted");
            }
            Err(err) => {
                warn!(error = %err, signal = signal.name(), "cannot send signal");
                self.message = t!("sysinfo-process-signal-failed", signal = signal.name());
            }
        }
    }

    fn set_ended(&mut self) {
        self.handle = None;
        self.confirming_kill = false;
        self.message = t!("sysinfo-process-ended");
    }

    fn value(&self, value: impl Fn(&ProcessData) -> String) -> String {
        self.process.as_ref().map(value).unwrap_or_default()
    }
}

fn value_label() -> gtk::Label {
    gtk::Label::builder()
        .css_classes(["label-small"])
        .hexpand(true)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(pango::WrapMode::WordChar)
        .build()
}

fn state_name(state: ProcessState) -> String {
    match state {
        ProcessState::Running => t!("sysinfo-process-state-running"),
        ProcessState::Sleeping => t!("sysinfo-process-state-sleeping"),
        ProcessState::WaitingForDisk => t!("sysinfo-process-state-waiting-for-disk"),
        ProcessState::Idle => t!("sysinfo-process-state-idle"),
        ProcessState::Paused => t!("sysinfo-process-state-paused"),
        ProcessState::Zombie => t!("sysinfo-process-state-zombie"),
        ProcessState::Unknown => t!("sysinfo-process-state-unknown"),
    }
}

fn signal_label(signal: ProcessSignal) -> String {
    let action = match signal {
        ProcessSignal::Terminate => t!("sysinfo-process-terminate"),
        ProcessSignal::Kill => t!("sysinfo-process-kill"),
        ProcessSignal::Interrupt => t!("sysinfo-process-signal-interrupt"),
        ProcessSignal::Hangup => t!("sysinfo-process-signal-hangup"),
        ProcessSignal::Quit => t!("sysinfo-process-signal-quit"),
        ProcessSignal::Stop => t!("sysinfo-process-signal-stop"),
        ProcessSignal::Continue => t!("sysinfo-process-signal-continue"),
        ProcessSignal::User1 => t!("sysinfo-process-signal-user1"),
        ProcessSignal::User2 => t!("sysinfo-process-signal-user2"),
    };
    format!("{action} ({})", signal.name())
}

/// The date and time in the format of the user's locale.
fn format_time(seconds: u64) -> String {
    i64::try_from(seconds)
        .ok()
        .and_then(|seconds| glib::DateTime::from_unix_local(seconds).ok())
        .and_then(|time| time.format("%x %X").ok())
        .map(String::from)
        .unwrap_or_default()
}
