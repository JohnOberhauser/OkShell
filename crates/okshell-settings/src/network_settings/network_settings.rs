//! Network page: connection details, saved networks and WireGuard.
//!
//! Unlike the other pages this doesn't edit OkShell's config. It shows and
//! changes NetworkManager's state.

use crate::network_settings::saved_network_page::SavedNetworkPageModel;
use crate::settings_navigator::SettingsNavigator;
use okshell_common::{WatcherToken, watch, watch_cancellable};
use okshell_i18n::t;
use okshell_services::network_profiles::{DeviceAddresses, device_addresses, import_wireguard};
use okshell_services::network_service;
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::path::PathBuf;
use tracing::error;
use wayle_network::core::settings_connection::ConnectionSettings;
use wayle_network::types::connectivity::ConnectionType;
use wayle_network::types::states::NetworkStatus;

/// NetworkManager's own editor, offered for everything this page doesn't do.
const ADVANCED_EDITOR: &str = "nm-connection-editor";

pub(crate) struct NetworkSettingsModel {
    navigator: SettingsNavigator,
    /// Connected devices, with their addresses.
    devices: Vec<DeviceStatus>,
    /// Counts loads of `devices`, to ignore all but the latest.
    load_id: u64,
    /// UUID of the saved network whose page is open.
    open_profile: Option<String>,
    import_failed: bool,
    has_advanced_editor: bool,
    wifi_token: WatcherToken,
    wired_token: WatcherToken,
    tunnels_token: WatcherToken,
}

#[derive(Debug, Clone)]
pub(crate) struct DeviceStatus {
    name: String,
    icon: &'static str,
    speed_mbps: u32,
    addresses: DeviceAddresses,
}

#[derive(Debug)]
pub(crate) enum NetworkSettingsInput {
    /// Back to this section's first page (sidebar item clicked).
    ResetNavigation,
    OpenProfile(String),
    ImportClicked,
    ImportFile(PathBuf),
    AdvancedClicked,
}

#[derive(Debug)]
pub(crate) enum NetworkSettingsCommandOutput {
    WifiDeviceChanged,
    WiredDeviceChanged,
    WireguardChanged,
    ConnectionChanged,
    DevicesLoaded(u64, Vec<DeviceStatus>),
    ProfilesChanged,
    ImportFinished(bool),
}

#[relm4::component(pub)]
impl Component for NetworkSettingsModel {
    type CommandOutput = NetworkSettingsCommandOutput;
    type Input = NetworkSettingsInput;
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
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("network-settings-status-section"),
                        set_halign: gtk::Align::Start,
                    },

                    #[name = "device_list"]
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("network-settings-saved-section"),
                        set_halign: gtk::Align::Start,
                    },

                    #[name = "saved_list"]
                    gtk::Box {
                        add_css_class: "settings-group",
                        set_orientation: gtk::Orientation::Vertical,
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 16,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("network-settings-wireguard-section"),
                            set_halign: gtk::Align::Start,
                            set_valign: gtk::Align::Center,
                            set_hexpand: true,
                        },

                        gtk::Button {
                            set_css_classes: &["label-medium", "ok-button-primary"],
                            set_label: &t!("network-import-from-file"),
                            set_valign: gtk::Align::Center,
                            connect_clicked => NetworkSettingsInput::ImportClicked,
                        },
                    },

                    gtk::Label {
                        set_css_classes: &["label-small", "settings-error"],
                        set_label: &t!("network-settings-import-failed"),
                        set_halign: gtk::Align::Start,
                        #[watch]
                        set_visible: model.import_failed,
                    },

                    #[name = "wireguard_list"]
                    gtk::Box {
                        add_css_class: "settings-group",
                        set_orientation: gtk::Orientation::Vertical,
                    },
                },

                gtk::Box {
                    add_css_class: "settings-group",
                    set_orientation: gtk::Orientation::Vertical,
                    set_visible: model.has_advanced_editor,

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
                                set_label: &t!("network-settings-advanced"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("network-settings-advanced-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                            set_label: &t!("network-settings-advanced-open"),
                            set_valign: gtk::Align::Center,
                            connect_clicked => NetworkSettingsInput::AdvancedClicked,
                        },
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
        let network = network_service();
        watch!(sender, [network.wifi.watch()], |out| {
            let _ = out.send(NetworkSettingsCommandOutput::WifiDeviceChanged);
        });
        watch!(sender, [network.wired.watch()], |out| {
            let _ = out.send(NetworkSettingsCommandOutput::WiredDeviceChanged);
        });
        watch!(sender, [network.wireguard.watch()], |out| {
            let _ = out.send(NetworkSettingsCommandOutput::WireguardChanged);
        });
        watch!(sender, [network.settings.connections.watch()], |out| {
            let _ = out.send(NetworkSettingsCommandOutput::ProfilesChanged);
        });

        let model = NetworkSettingsModel {
            navigator: SettingsNavigator::new(),
            devices: Vec::new(),
            load_id: 0,
            open_profile: None,
            import_failed: false,
            has_advanced_editor: glib::find_program_in_path(ADVANCED_EDITOR).is_some(),
            wifi_token: WatcherToken::new(),
            wired_token: WatcherToken::new(),
            tunnels_token: WatcherToken::new(),
        };
        let widgets = view_output!();

        root.remove(&widgets.root_page);
        model
            .navigator
            .push_root(&t!("network-page-title"), &widgets.root_page);
        root.append(&model.navigator.widget());

        model.rebuild_devices(&widgets.device_list);
        model.rebuild_profiles(&widgets, &sender);

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            NetworkSettingsInput::ResetNavigation => {
                self.navigator.pop_to_root();
                self.load_devices(&sender);
            }
            NetworkSettingsInput::OpenProfile(uuid) => {
                if let Some(profile) = profiles().into_iter().find(|p| p.uuid.get() == uuid) {
                    self.navigator.push_controller(
                        &profile_name(&profile),
                        Some(&t!("network-page-title")),
                        SavedNetworkPageModel::builder().launch(profile).detach(),
                    );
                    self.open_profile = Some(uuid);
                }
            }
            NetworkSettingsInput::ImportClicked => {
                self.import_failed = false;
                choose_wireguard_file(root, &sender);
            }
            NetworkSettingsInput::ImportFile(path) => {
                sender.oneshot_command(async move {
                    let result = import_wireguard(&path).await;
                    if let Err(e) = &result {
                        error!(error = %e, "cannot import WireGuard config");
                    }
                    NetworkSettingsCommandOutput::ImportFinished(result.is_ok())
                });
            }
            NetworkSettingsInput::AdvancedClicked => {
                tokio::spawn(async {
                    if let Err(e) = tokio::process::Command::new(ADVANCED_EDITOR).status().await {
                        error!(error = %e, "cannot start {ADVANCED_EDITOR}");
                    }
                });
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
        let network = network_service();
        match message {
            NetworkSettingsCommandOutput::WifiDeviceChanged => {
                let token = self.wifi_token.reset();
                if let Some(wifi) = network.wifi.get() {
                    watch_cancellable!(
                        sender,
                        token,
                        [
                            wifi.connectivity.watch(),
                            wifi.ssid.watch(),
                            wifi.ip4_address.watch()
                        ],
                        |out| {
                            let _ = out.send(NetworkSettingsCommandOutput::ConnectionChanged);
                        }
                    );
                }
                self.load_devices(&sender);
            }
            NetworkSettingsCommandOutput::WiredDeviceChanged => {
                let token = self.wired_token.reset();
                if let Some(wired) = network.wired.get() {
                    watch_cancellable!(
                        sender,
                        token,
                        [wired.connectivity.watch(), wired.ip4_address.watch()],
                        |out| {
                            let _ = out.send(NetworkSettingsCommandOutput::ConnectionChanged);
                        }
                    );
                }
                self.load_devices(&sender);
            }
            NetworkSettingsCommandOutput::WireguardChanged => {
                let token = self.tunnels_token.reset();
                if let Some(wireguard) = network.wireguard.get() {
                    watch_cancellable!(sender, token, [wireguard.tunnels.watch()], |out| {
                        let _ = out.send(NetworkSettingsCommandOutput::ProfilesChanged);
                    });
                }
            }
            NetworkSettingsCommandOutput::ConnectionChanged => self.load_devices(&sender),
            NetworkSettingsCommandOutput::DevicesLoaded(id, devices) => {
                if id == self.load_id {
                    self.devices = devices;
                    self.rebuild_devices(&widgets.device_list);
                    self.rebuild_profiles(widgets, &sender);
                }
            }
            NetworkSettingsCommandOutput::ProfilesChanged => {
                self.rebuild_profiles(widgets, &sender);

                // Its network was forgotten, here or by another program.
                if let Some(open) = &self.open_profile
                    && !profiles().iter().any(|p| p.uuid.get() == *open)
                {
                    self.open_profile = None;
                    self.navigator.pop_to_root();
                }
            }
            NetworkSettingsCommandOutput::ImportFinished(imported) => {
                self.import_failed = !imported;
            }
        }

        self.update_view(widgets, sender);
    }
}

impl NetworkSettingsModel {
    fn load_devices(&mut self, sender: &ComponentSender<Self>) {
        self.load_id += 1;
        let id = self.load_id;
        sender.oneshot_command(async move {
            NetworkSettingsCommandOutput::DevicesLoaded(id, connected_devices().await)
        });
    }

    fn rebuild_devices(&self, list: &gtk::Box) {
        clear(list);

        if self.devices.is_empty() {
            let group = gtk::Box::new(gtk::Orientation::Vertical, 0);
            group.add_css_class("settings-group");
            group.append(&note_row(&t!("network-not-connected")));
            list.append(&group);
        }

        for device in &self.devices {
            let group = gtk::Box::new(gtk::Orientation::Vertical, 0);
            group.add_css_class("settings-group");

            let header = gtk::Box::new(gtk::Orientation::Horizontal, 16);
            header.add_css_class("settings-row");
            header.append(&gtk::Image::from_icon_name(device.icon));
            header.append(&title_label(&device.name));
            group.append(&header);

            let addresses = &device.addresses;
            let speed = if device.speed_mbps > 0 {
                t!("network-settings-speed-value", speed = device.speed_mbps)
            } else {
                String::new()
            };
            for (title, value) in [
                (t!("network-settings-ipv4"), addresses.ipv4.join("\n")),
                (t!("network-settings-ipv6"), addresses.ipv6.join("\n")),
                (
                    t!("network-settings-gateway"),
                    addresses.gateways.join("\n"),
                ),
                (t!("network-settings-dns"), addresses.dns.join("\n")),
                (t!("network-settings-mac"), addresses.mac.clone()),
                (t!("network-settings-speed"), speed),
            ] {
                if !value.is_empty() {
                    group.append(&detail_row(&title, &value));
                }
            }
            list.append(&group);
        }
    }

    fn rebuild_profiles(
        &self,
        widgets: &<Self as Component>::Widgets,
        sender: &ComponentSender<Self>,
    ) {
        clear(&widgets.saved_list);
        clear(&widgets.wireguard_list);

        let active_tunnels: Vec<String> = network_service()
            .wireguard
            .get()
            .map(|wireguard| wireguard.tunnels.get())
            .unwrap_or_default()
            .iter()
            .filter(|tunnel| tunnel.active.get())
            .map(|tunnel| tunnel.profile.uuid.get())
            .collect();

        for profile in profiles() {
            let uuid = profile.uuid.get();
            let (list, icon, connected) = match profile.connection_type.get() {
                ConnectionType::WireGuard => (
                    &widgets.wireguard_list,
                    "shield-check-symbolic",
                    active_tunnels.contains(&uuid),
                ),
                kind => (
                    &widgets.saved_list,
                    if kind == ConnectionType::Wired {
                        "network-wired-symbolic"
                    } else {
                        "network-wireless-signal-excellent-symbolic"
                    },
                    self.devices
                        .iter()
                        .any(|device| device.addresses.profile_uuid.as_ref() == Some(&uuid)),
                ),
            };
            list.append(&profile_row(&profile, icon, connected, sender));
        }

        if widgets.saved_list.first_child().is_none() {
            widgets
                .saved_list
                .append(&note_row(&t!("network-settings-no-saved")));
        }
        if widgets.wireguard_list.first_child().is_none() {
            widgets
                .wireguard_list
                .append(&note_row(&t!("network-settings-no-wireguard")));
        }
    }
}

/// The saved profiles this page handles, by name. Leaves out the likes of
/// loopback and container bridges.
fn profiles() -> Vec<ConnectionSettings> {
    let mut profiles = network_service().settings.connections.get();
    profiles.retain(|profile| {
        matches!(
            profile.connection_type.get(),
            ConnectionType::Wifi | ConnectionType::Wired | ConnectionType::WireGuard
        )
    });
    profiles.sort_by_key(|profile| profile_name(profile).to_lowercase());
    profiles
}

fn profile_name(profile: &ConnectionSettings) -> String {
    profile.id.get()
}

async fn connected_devices() -> Vec<DeviceStatus> {
    let network = network_service();
    let mut devices = Vec::new();

    // Read the devices again rather than using the service's copies, whose
    // addresses and speed aren't kept up to date.
    if let Some(wired) = network.wired.get()
        && wired.connectivity.get() == NetworkStatus::Connected
        && let Ok(device) = network
            .device_wired(wired.device.core.object_path.clone())
            .await
    {
        devices.push(DeviceStatus {
            name: t!("network-wired"),
            icon: "network-wired-symbolic",
            speed_mbps: device.speed.get(),
            addresses: device_addresses(&device.core).await,
        });
    }
    if let Some(wifi) = network.wifi.get()
        && wifi.connectivity.get() == NetworkStatus::Connected
        && let Ok(device) = network
            .device_wifi(wifi.device.core.object_path.clone())
            .await
    {
        devices.push(DeviceStatus {
            name: wifi
                .ssid
                .get()
                .unwrap_or_else(|| t!("network-wifi-connected")),
            icon: "network-wireless-signal-excellent-symbolic",
            speed_mbps: device.bitrate.get() / 1000,
            addresses: device_addresses(&device.core).await,
        });
    }

    devices
}

fn choose_wireguard_file(root: &gtk::Box, sender: &ComponentSender<NetworkSettingsModel>) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(&t!("network-wireguard-file-filter")));
    filter.add_pattern("*.conf");
    let filters = gtk::gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);

    let dialog = gtk::FileDialog::builder()
        .title(t!("network-wireguard-import-dialog-title"))
        .accept_label(t!("network-wireguard-import-dialog-open"))
        .filters(&filters)
        .default_filter(&filter)
        .modal(true)
        .build();

    let window = root.root().and_downcast::<gtk::Window>();
    let sender = sender.clone();
    dialog.open(
        window.as_ref(),
        None::<&gtk::gio::Cancellable>,
        move |file| {
            if let Some(path) = file.ok().and_then(|file| file.path()) {
                sender.input(NetworkSettingsInput::ImportFile(path));
            }
        },
    );
}

fn clear(list: &gtk::Box) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
}

fn title_label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_css_classes(&["label-medium", "settings-row-title"]);
    label.set_halign(gtk::Align::Start);
    label.set_valign(gtk::Align::Center);
    label.set_hexpand(true);
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    label
}

fn dim_label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_css_classes(&["label-small", "settings-row-subtitle"]);
    label
}

/// A row with only a dim text, for empty lists.
fn note_row(text: &str) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    row.add_css_class("settings-row");
    row.append(&dim_label(text));
    row
}

fn detail_row(title: &str, value: &str) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    row.add_css_class("settings-row");
    row.append(&title_label(title));

    let value = dim_label(value);
    value.set_selectable(true);
    value.set_justify(gtk::Justification::Right);
    value.set_valign(gtk::Align::Center);
    row.append(&value);
    row
}

fn profile_row(
    profile: &ConnectionSettings,
    icon: &str,
    connected: bool,
    sender: &ComponentSender<NetworkSettingsModel>,
) -> gtk::Button {
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    content.append(&gtk::Image::from_icon_name(icon));
    content.append(&title_label(&profile_name(profile)));
    if connected {
        content.append(&dim_label(&t!("network-settings-connected")));
    }
    content.append(&gtk::Image::from_icon_name("menu-right-symbolic"));

    let button = gtk::Button::new();
    button.set_css_classes(&["settings-row", "settings-nav-row"]);
    button.set_child(Some(&content));
    let sender = sender.clone();
    let uuid = profile.uuid.get();
    button.connect_clicked(move |_| {
        sender.input(NetworkSettingsInput::OpenProfile(uuid.clone()));
    });
    button
}
