//! Bluetooth page: this PC's visibility and name, and the paired devices.
//!
//! Like the network page, this changes the system rather than OkShell's config.

use crate::bluetooth_settings::device_page::DevicePageModel;
use crate::rows::{clear, nav_row, note_row};
use crate::settings_navigator::SettingsNavigator;
use okshell_common::{WatcherToken, watch, watch_cancellable};
use okshell_i18n::t;
use okshell_services::bluetooth_devices::set_discoverable;
use okshell_services::bluetooth_service;
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;
use tracing::error;
use wayle_bluetooth::core::device::Device;

pub(crate) struct BluetoothSettingsModel {
    navigator: SettingsNavigator,
    available: bool,
    enabled: bool,
    discoverable: bool,
    name: String,
    /// Address of the device whose page is open.
    open_device: Option<String>,
    failed: bool,
    adapter_token: WatcherToken,
    devices_token: WatcherToken,
}

#[derive(Debug)]
pub(crate) enum BluetoothSettingsInput {
    /// Back to this section's first page (sidebar item clicked).
    ResetNavigation,
    EnabledToggled(bool),
    DiscoverableToggled(bool),
    SaveName,
    OpenDevice(String),
}

#[derive(Debug)]
pub(crate) enum BluetoothSettingsCommandOutput {
    PrimaryAdapterChanged,
    AdapterChanged,
    DevicesChanged,
    DeviceChanged,
    /// Whether a change worked.
    Done(bool),
}

#[relm4::component(pub)]
impl Component for BluetoothSettingsModel {
    type CommandOutput = BluetoothSettingsCommandOutput;
    type Input = BluetoothSettingsInput;
    type Output = ();
    type Init = ();

    view! {
        #[root]
        gtk::Box {
            set_hexpand: true,
            set_vexpand: true,

            // Built here, then moved into the navigator as its root page in init().
            #[name = "root_page"]
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 24,

                gtk::Box {
                    add_css_class: "settings-group",
                    set_orientation: gtk::Orientation::Vertical,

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
                                set_label: &t!("bluetooth-title"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("bluetooth-settings-unavailable"),
                                set_halign: gtk::Align::Start,
                                #[watch]
                                set_visible: !model.available,
                            },
                        },

                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            #[watch]
                            set_sensitive: model.available,
                            #[watch]
                            #[block_signal(enabled_handler)]
                            set_active: model.enabled,
                            connect_state_set[sender] => move |_, enabled| {
                                sender.input(BluetoothSettingsInput::EnabledToggled(enabled));
                                glib::Propagation::Proceed
                            } @enabled_handler,
                        },
                    },
                },

                gtk::Label {
                    set_css_classes: &["label-small", "settings-error"],
                    set_label: &t!("bluetooth-settings-failed"),
                    set_halign: gtk::Align::Start,
                    #[watch]
                    set_visible: model.failed,
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,
                    #[watch]
                    set_sensitive: model.enabled,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("bluetooth-settings-this-pc-section"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Box {
                        add_css_class: "settings-group",
                        set_orientation: gtk::Orientation::Vertical,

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
                                    set_label: &t!("bluetooth-settings-discoverable"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("bluetooth-settings-discoverable-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Switch {
                                set_valign: gtk::Align::Center,
                                #[watch]
                                #[block_signal(discoverable_handler)]
                                set_active: model.discoverable,
                                connect_state_set[sender] => move |_, enabled| {
                                    sender.input(BluetoothSettingsInput::DiscoverableToggled(enabled));
                                    glib::Propagation::Proceed
                                } @discoverable_handler,
                            },
                        },

                        gtk::Box {
                            add_css_class: "settings-row",
                            set_orientation: gtk::Orientation::Vertical,
                            set_spacing: 8,

                            gtk::Label {
                                set_css_classes: &["label-medium", "settings-row-title"],
                                set_label: &t!("bluetooth-settings-pc-name"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("bluetooth-settings-pc-name-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 8,

                                #[name = "name_entry"]
                                gtk::Entry {
                                    add_css_class: "ok-entry-with-border",
                                    set_hexpand: true,
                                    connect_activate => BluetoothSettingsInput::SaveName,
                                },
                                gtk::Button {
                                    set_css_classes: &["label-medium", "ok-button-primary"],
                                    set_label: &t!("bluetooth-settings-save"),
                                    set_valign: gtk::Align::Center,
                                    connect_clicked => BluetoothSettingsInput::SaveName,
                                },
                            },
                        },
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("bluetooth-settings-devices-section"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-section-note"],
                        set_label: &t!("bluetooth-settings-devices-note"),
                        set_halign: gtk::Align::Start,
                    },

                    #[name = "device_list"]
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
        let bluetooth = bluetooth_service();
        watch!(sender, [bluetooth.primary_adapter.watch()], |out| {
            let _ = out.send(BluetoothSettingsCommandOutput::PrimaryAdapterChanged);
        });
        watch!(
            sender,
            [bluetooth.available.watch(), bluetooth.enabled.watch()],
            |out| {
                let _ = out.send(BluetoothSettingsCommandOutput::AdapterChanged);
            }
        );
        watch!(sender, [bluetooth.devices.watch()], |out| {
            let _ = out.send(BluetoothSettingsCommandOutput::DevicesChanged);
        });

        let model = BluetoothSettingsModel {
            navigator: SettingsNavigator::new(),
            available: false,
            enabled: false,
            discoverable: false,
            name: String::new(),
            open_device: None,
            failed: false,
            adapter_token: WatcherToken::new(),
            devices_token: WatcherToken::new(),
        };
        let widgets = view_output!();

        root.remove(&widgets.root_page);
        model
            .navigator
            .push_root(&t!("bluetooth-title"), &widgets.root_page);
        root.append(&model.navigator.widget());

        rebuild_devices(&widgets.device_list, &sender);

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        let bluetooth = bluetooth_service();
        self.failed = false;
        match message {
            BluetoothSettingsInput::ResetNavigation => self.navigator.pop_to_root(),
            BluetoothSettingsInput::EnabledToggled(enabled) => {
                self.enabled = enabled;
                sender.oneshot_command(async move {
                    done(if enabled {
                        bluetooth.enable().await
                    } else {
                        bluetooth.disable().await
                    })
                });
            }
            BluetoothSettingsInput::DiscoverableToggled(discoverable) => {
                self.discoverable = discoverable;
                if let Some(adapter) = bluetooth.primary_adapter.get() {
                    sender.oneshot_command(async move {
                        done(set_discoverable(&adapter, discoverable).await)
                    });
                }
            }
            BluetoothSettingsInput::SaveName => {
                let name = widgets.name_entry.text().trim().to_string();
                if let Some(adapter) = bluetooth.primary_adapter.get() {
                    sender.oneshot_command(async move { done(adapter.set_alias(&name).await) });
                }
            }
            BluetoothSettingsInput::OpenDevice(address) => {
                if let Some(device) = paired_devices()
                    .into_iter()
                    .find(|device| device.address.get() == address)
                {
                    self.navigator.push_controller(
                        &device.alias.get(),
                        Some(&t!("bluetooth-title")),
                        DevicePageModel::builder().launch(device).detach(),
                    );
                    self.open_device = Some(address);
                }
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
            BluetoothSettingsCommandOutput::PrimaryAdapterChanged => {
                let token = self.adapter_token.reset();
                if let Some(adapter) = bluetooth_service().primary_adapter.get() {
                    watch_cancellable!(
                        sender,
                        token,
                        [adapter.discoverable.watch(), adapter.alias.watch()],
                        |out| {
                            let _ = out.send(BluetoothSettingsCommandOutput::AdapterChanged);
                        }
                    );
                }
            }
            BluetoothSettingsCommandOutput::AdapterChanged => self.read_adapter(widgets),
            BluetoothSettingsCommandOutput::DevicesChanged => {
                let token = self.devices_token.reset();
                for device in bluetooth_service().devices.get() {
                    watch_cancellable!(
                        sender,
                        token.clone(),
                        [
                            device.paired.watch(),
                            device.connected.watch(),
                            device.blocked.watch(),
                            device.alias.watch(),
                            device.battery_percentage.watch()
                        ],
                        |out| {
                            let _ = out.send(BluetoothSettingsCommandOutput::DeviceChanged);
                        }
                    );
                }
                self.devices_changed(widgets, &sender);
            }
            BluetoothSettingsCommandOutput::DeviceChanged => {
                self.devices_changed(widgets, &sender);
            }
            BluetoothSettingsCommandOutput::Done(worked) => {
                self.failed = !worked;
                if !worked {
                    // Put the switches back.
                    self.read_adapter(widgets);
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

impl BluetoothSettingsModel {
    fn read_adapter(&mut self, widgets: &<Self as Component>::Widgets) {
        let bluetooth = bluetooth_service();
        self.available = bluetooth.available.get();
        self.enabled = bluetooth.enabled.get();

        let adapter = bluetooth.primary_adapter.get();
        self.discoverable = adapter.as_ref().is_some_and(|a| a.discoverable.get());
        let name = adapter.map(|a| a.alias.get()).unwrap_or_default();
        // Only when it changed, to keep what's being typed.
        if name != self.name {
            widgets.name_entry.set_text(&name);
            self.name = name;
        }
    }

    fn devices_changed(
        &mut self,
        widgets: &<Self as Component>::Widgets,
        sender: &ComponentSender<Self>,
    ) {
        rebuild_devices(&widgets.device_list, sender);

        // It was forgotten, here or in the menu.
        if let Some(open) = &self.open_device
            && !paired_devices().iter().any(|d| d.address.get() == *open)
        {
            self.open_device = None;
            self.navigator.pop_to_root();
        }
    }
}

fn done(result: Result<(), wayle_bluetooth::Error>) -> BluetoothSettingsCommandOutput {
    if let Err(e) = &result {
        error!(error = %e, "cannot change Bluetooth settings");
    }
    BluetoothSettingsCommandOutput::Done(result.is_ok())
}

/// Connected ones first, then by name.
fn paired_devices() -> Vec<Arc<Device>> {
    let mut devices = bluetooth_service().devices.get();
    devices.retain(|device| device.paired.get());
    devices.sort_by_key(|device| (!device.connected.get(), device.alias.get().to_lowercase()));
    devices
}

fn rebuild_devices(list: &gtk::Box, sender: &ComponentSender<BluetoothSettingsModel>) {
    clear(list);

    let devices = paired_devices();
    if devices.is_empty() {
        list.append(&note_row(&t!("bluetooth-no-paired-devices")));
    }
    for device in devices {
        let status = if device.blocked.get() {
            Some(t!("bluetooth-settings-blocked"))
        } else if !device.connected.get() {
            None
        } else if let Some(battery) = device.battery_percentage.get() {
            Some(t!(
                "bluetooth-settings-connected-battery",
                battery = battery
            ))
        } else {
            Some(t!("bluetooth-settings-connected"))
        };
        let sender = sender.clone();
        let address = device.address.get();
        list.append(&nav_row(
            &device_icon(&device),
            &device.alias.get(),
            status.as_deref(),
            move || sender.input(BluetoothSettingsInput::OpenDevice(address.clone())),
        ));
    }
}

fn device_icon(device: &Device) -> String {
    let theme = gtk::IconTheme::for_display(&gtk::gdk::Display::default().unwrap());
    device
        .icon
        .get()
        .map(|icon| format!("{icon}-symbolic"))
        .filter(|icon| theme.has_icon(icon))
        .unwrap_or_else(|| "bluetooth-active-symbolic".to_string())
}
