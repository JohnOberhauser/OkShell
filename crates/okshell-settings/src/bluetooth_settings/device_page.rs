//! One paired Bluetooth device: name, permissions, details, forget.

use crate::rows::{clear, detail_row};
use okshell_common::{WatcherToken, watch_cancellable};
use okshell_i18n::t;
use okshell_services::bluetooth_devices::supports_wake;
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;
use tracing::error;
use wayle_bluetooth::Error;
use wayle_bluetooth::core::device::Device;

pub(crate) struct DevicePageModel {
    device: Arc<Device>,
    name: String,
    trusted: bool,
    wake_allowed: bool,
    supports_wake: bool,
    blocked: bool,
    confirming_forget: bool,
    failed: bool,
    _device_token: WatcherToken,
}

#[derive(Debug)]
pub(crate) enum DevicePageInput {
    SaveName,
    TrustedToggled(bool),
    WakeToggled(bool),
    BlockedToggled(bool),
    ForgetClicked,
    ForgetCanceled,
    ForgetConfirmed,
}

#[derive(Debug)]
pub(crate) enum DevicePageCommandOutput {
    DeviceChanged,
    WakeChecked(bool),
    /// Whether a change worked. After forgetting, the page closes since the
    /// device is gone from the list.
    Done(bool),
}

#[relm4::component(pub)]
impl Component for DevicePageModel {
    type CommandOutput = DevicePageCommandOutput;
    type Input = DevicePageInput;
    type Output = ();
    type Init = Arc<Device>;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 24,

            gtk::Box {
                add_css_class: "settings-group",
                set_orientation: gtk::Orientation::Vertical,

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        set_label: &t!("bluetooth-settings-device-name"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bluetooth-settings-device-name-description"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 8,

                        #[name = "name_entry"]
                        gtk::Entry {
                            add_css_class: "ok-entry-with-border",
                            set_hexpand: true,
                            set_text: &model.name,
                            connect_activate => DevicePageInput::SaveName,
                        },
                        gtk::Button {
                            set_css_classes: &["label-medium", "ok-button-primary"],
                            set_label: &t!("bluetooth-settings-save"),
                            set_valign: gtk::Align::Center,
                            connect_clicked => DevicePageInput::SaveName,
                        },
                    },
                },

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 16,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_hexpand: true,
                        set_valign: gtk::Align::Center,

                        gtk::Label {
                            set_css_classes: &["label-medium", "settings-row-title"],
                            set_label: &t!("bluetooth-settings-trusted"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_label: &t!("bluetooth-settings-trusted-description"),
                            set_halign: gtk::Align::Start,
                        },
                    },

                    gtk::Switch {
                        set_valign: gtk::Align::Center,
                        #[watch]
                        #[block_signal(trusted_handler)]
                        set_active: model.trusted,
                        connect_state_set[sender] => move |_, enabled| {
                            sender.input(DevicePageInput::TrustedToggled(enabled));
                            glib::Propagation::Proceed
                        } @trusted_handler,
                    },
                },

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 16,
                    #[watch]
                    set_visible: model.supports_wake,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_hexpand: true,
                        set_valign: gtk::Align::Center,

                        gtk::Label {
                            set_css_classes: &["label-medium", "settings-row-title"],
                            set_label: &t!("bluetooth-settings-wake"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_label: &t!("bluetooth-settings-wake-description"),
                            set_halign: gtk::Align::Start,
                        },
                    },

                    gtk::Switch {
                        set_valign: gtk::Align::Center,
                        #[watch]
                        #[block_signal(wake_handler)]
                        set_active: model.wake_allowed,
                        connect_state_set[sender] => move |_, enabled| {
                            sender.input(DevicePageInput::WakeToggled(enabled));
                            glib::Propagation::Proceed
                        } @wake_handler,
                    },
                },

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 16,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_hexpand: true,
                        set_valign: gtk::Align::Center,

                        gtk::Label {
                            set_css_classes: &["label-medium", "settings-row-title"],
                            set_label: &t!("bluetooth-settings-block"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_label: &t!("bluetooth-settings-block-description"),
                            set_halign: gtk::Align::Start,
                        },
                    },

                    gtk::Switch {
                        set_valign: gtk::Align::Center,
                        #[watch]
                        #[block_signal(blocked_handler)]
                        set_active: model.blocked,
                        connect_state_set[sender] => move |_, enabled| {
                            sender.input(DevicePageInput::BlockedToggled(enabled));
                            glib::Propagation::Proceed
                        } @blocked_handler,
                    },
                },
            },

            #[name = "detail_list"]
            gtk::Box {
                add_css_class: "settings-group",
                set_orientation: gtk::Orientation::Vertical,
            },

            gtk::Label {
                set_css_classes: &["label-small", "settings-error"],
                set_label: &t!("bluetooth-settings-failed"),
                set_halign: gtk::Align::Start,
                #[watch]
                set_visible: model.failed,
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 8,

                gtk::Label {
                    set_css_classes: &["label-medium", "settings-row-title"],
                    set_label: &t!("bluetooth-settings-forget-confirm"),
                    set_hexpand: true,
                    set_halign: gtk::Align::End,
                    set_wrap: true,
                    #[watch]
                    set_visible: model.confirming_forget,
                },
                gtk::Button {
                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                    set_label: &t!("common-cancel"),
                    #[watch]
                    set_visible: model.confirming_forget,
                    connect_clicked => DevicePageInput::ForgetCanceled,
                },
                gtk::Button {
                    set_css_classes: &["label-medium", "ok-button-primary"],
                    set_label: &t!("bluetooth-settings-forget"),
                    #[watch]
                    set_visible: model.confirming_forget,
                    connect_clicked => DevicePageInput::ForgetConfirmed,
                },
                gtk::Button {
                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                    set_label: &t!("bluetooth-settings-forget"),
                    set_hexpand: true,
                    set_halign: gtk::Align::End,
                    #[watch]
                    set_visible: !model.confirming_forget,
                    connect_clicked => DevicePageInput::ForgetClicked,
                },
            },
        }
    }

    fn init(
        device: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut device_token = WatcherToken::new();
        watch_cancellable!(
            sender,
            device_token.reset(),
            [
                device.alias.watch(),
                device.trusted.watch(),
                device.wake_allowed.watch(),
                device.blocked.watch(),
                device.battery_percentage.watch()
            ],
            |out| {
                let _ = out.send(DevicePageCommandOutput::DeviceChanged);
            }
        );
        let checked = device.clone();
        sender.oneshot_command(async move {
            DevicePageCommandOutput::WakeChecked(supports_wake(&checked).await)
        });

        let model = DevicePageModel {
            name: device.alias.get(),
            trusted: device.trusted.get(),
            wake_allowed: device.wake_allowed.get(),
            supports_wake: false,
            blocked: device.blocked.get(),
            confirming_forget: false,
            failed: false,
            _device_token: device_token,
            device,
        };
        let widgets = view_output!();
        rebuild_details(&widgets.detail_list, &model.device);

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        let device = self.device.clone();
        self.failed = false;
        match message {
            DevicePageInput::SaveName => {
                let name = widgets.name_entry.text().trim().to_string();
                sender.oneshot_command(async move { done(device.set_alias(&name).await) });
            }
            DevicePageInput::TrustedToggled(trusted) => {
                self.trusted = trusted;
                sender.oneshot_command(async move { done(device.set_trusted(trusted).await) });
            }
            DevicePageInput::WakeToggled(allowed) => {
                self.wake_allowed = allowed;
                sender.oneshot_command(async move { done(device.set_wake_allowed(allowed).await) });
            }
            DevicePageInput::BlockedToggled(blocked) => {
                self.blocked = blocked;
                sender.oneshot_command(async move { done(device.set_blocked(blocked).await) });
            }
            DevicePageInput::ForgetClicked => self.confirming_forget = true,
            DevicePageInput::ForgetCanceled => self.confirming_forget = false,
            DevicePageInput::ForgetConfirmed => {
                self.confirming_forget = false;
                sender.oneshot_command(async move { done(device.forget().await) });
            }
        }

        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            DevicePageCommandOutput::DeviceChanged => self.read_device(widgets),
            DevicePageCommandOutput::WakeChecked(supported) => self.supports_wake = supported,
            DevicePageCommandOutput::Done(worked) => {
                self.failed = !worked;
                if !worked {
                    // Put the switches back.
                    self.read_device(widgets);
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

impl DevicePageModel {
    fn read_device(&mut self, widgets: &<Self as Component>::Widgets) {
        self.trusted = self.device.trusted.get();
        self.wake_allowed = self.device.wake_allowed.get();
        self.blocked = self.device.blocked.get();
        // Only when it changed, to keep what's being typed.
        let name = self.device.alias.get();
        if name != self.name {
            widgets.name_entry.set_text(&name);
            self.name = name;
        }
        rebuild_details(&widgets.detail_list, &self.device);
    }
}

fn done(result: Result<(), Error>) -> DevicePageCommandOutput {
    if let Err(e) = &result {
        error!(error = %e, "cannot change Bluetooth device");
    }
    DevicePageCommandOutput::Done(result.is_ok())
}

fn rebuild_details(list: &gtk::Box, device: &Device) {
    clear(list);
    if let Some(kind) = device.icon.get().and_then(|icon| device_type(&icon)) {
        list.append(&detail_row(&t!("bluetooth-settings-type"), &kind));
    }
    if let Some(battery) = device.battery_percentage.get() {
        list.append(&detail_row(
            &t!("bluetooth-settings-battery"),
            &t!("bluetooth-settings-battery-value", battery = battery),
        ));
    }
    list.append(&detail_row(
        &t!("bluetooth-settings-address"),
        &device.address.get(),
    ));
}

/// BlueZ describes a device's type with an icon name.
fn device_type(icon: &str) -> Option<String> {
    Some(match icon {
        "audio-headset" | "audio-headphones" => t!("bluetooth-settings-type-headphones"),
        "audio-card" | "multimedia-player" => t!("bluetooth-settings-type-speaker"),
        "phone" => t!("bluetooth-settings-type-phone"),
        "computer" => t!("bluetooth-settings-type-computer"),
        "input-keyboard" => t!("bluetooth-settings-type-keyboard"),
        "input-mouse" => t!("bluetooth-settings-type-mouse"),
        "input-gaming" => t!("bluetooth-settings-type-gamepad"),
        "input-tablet" => t!("bluetooth-settings-type-tablet"),
        "printer" => t!("bluetooth-settings-type-printer"),
        _ => return None,
    })
}
