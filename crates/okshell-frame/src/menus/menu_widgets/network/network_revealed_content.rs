use crate::common_widgets::revealer_button::revealer_button::{
    RevealerButtonInit, RevealerButtonInput, RevealerButtonModel,
};
use crate::common_widgets::revealer_button::revealer_button_icon_label::{
    RevealerButtonIconLabelInit, RevealerButtonIconLabelInput, RevealerButtonIconLabelModel,
};
use crate::menus::menu_widgets::network::available_network_revealed_content::{
    AvailableNetworkRevealedContentInit, AvailableNetworkRevealedContentInput,
    AvailableNetworkRevealedContentModel,
};
use crate::menus::menu_widgets::network::disconnect_button::DisconnectButtonModel;
use crate::menus::menu_widgets::network::wireguard_revealed_content::{
    WireguardRevealedContentInit, WireguardRevealedContentModel,
};
use okshell_common::WatcherToken;
use okshell_common::dynamic_box::dynamic_box::{
    DynamicBoxFactory, DynamicBoxInit, DynamicBoxInput, DynamicBoxModel,
};
use okshell_common::dynamic_box::generic_widget_controller::{
    GenericWidgetController, GenericWidgetControllerExtSafe,
};
use okshell_i18n::t;
use okshell_services::network_profiles::import_wireguard;
use okshell_services::network_service;
use okshell_utils::network::{
    get_wifi_icon, get_wifi_icon_for_strength, get_wifi_label,
    spawn_available_wifi_networks_watcher, spawn_network_watcher, spawn_wifi_watcher,
    spawn_wired_watcher, spawn_wireguard_tunnels_watcher, spawn_wireguard_watcher,
};
use relm4::gtk::gio::prelude::FileExt;
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::gtk::{Justification, RevealerTransitionType};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::sync::Arc;
use tracing::error;
use wayle_network::core::access_point::{AccessPoint, Ssid};
use wayle_network::types::states::NetworkStatus;
use wayle_network::wireguard::WireGuardTunnel;

pub(crate) struct NetworkRevealedContentModel {
    active_network_button:
        Controller<RevealerButtonModel<RevealerButtonIconLabelModel, DisconnectButtonModel>>,
    available_networks_dynamic_box_controller: Controller<DynamicBoxModel<Arc<AccessPoint>, Ssid>>,
    wireguard_dynamic_box_controller: Controller<DynamicBoxModel<Arc<WireGuardTunnel>, String>>,
    wifi_watcher_token: WatcherToken,
    wired_watcher_token: WatcherToken,
    wireguard_watcher_token: WatcherToken,
    wifi_connected: bool,
    wired_connected: bool,
    available_network_count: i16,
    available_wg_count: i16,
    scanning: bool,
}

#[derive(Debug)]
pub(crate) enum NetworkRevealedContentInput {
    UpdateState,
    UpdateAvailableNetworks,
    SetScanning(bool),
    Reset,
    ImportClicked,
}

#[derive(Debug)]
pub(crate) enum NetworkRevealedContentOutput {
    OpenSettings,
}

pub(crate) struct NetworkRevealedContentInit {}

#[derive(Debug)]
pub(crate) enum NetworkRevealedContentCommandOutput {
    StateChanged,
    WifiChanged,
    WiredChanged,
    AvailableNetworksChanged,
    WireguardChanged,
    WireguardTunnelsChanged,
}

#[relm4::component(pub)]
impl Component for NetworkRevealedContentModel {
    type CommandOutput = NetworkRevealedContentCommandOutput;
    type Input = NetworkRevealedContentInput;
    type Output = NetworkRevealedContentOutput;
    type Init = NetworkRevealedContentInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 10,

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 10,

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 10,
                    set_hexpand: true,
                    set_halign: gtk::Align::Center,

                    gtk::Box {
                        set_width_request: 30,
                    },

                    gtk::Label {
                        add_css_class: "label-large-bold-variant",
                        set_label: &t!("network-active-network"),
                        set_justify: Justification::Center,
                    },

                    gtk::Button {
                        add_css_class: "ok-button-surface",
                        set_tooltip_text: Some(&t!("network-open-settings")),
                        connect_clicked[sender] => move |_| {
                            let _ = sender.output(NetworkRevealedContentOutput::OpenSettings);
                        },

                        gtk::Image {
                            set_hexpand: true,
                            set_vexpand: true,
                            set_halign: gtk::Align::Center,
                            set_valign: gtk::Align::Center,
                            set_icon_name: Some("settings-symbolic"),
                        }
                    },
                },

                gtk::Label {
                    add_css_class: "label-medium",
                    set_label: &t!("network-not-connected"),
                    set_hexpand: true,
                    set_justify: Justification::Center,
                    #[watch]
                    set_visible: !model.wifi_connected && !model.wired_connected,
                },

                // Not a button: a disconnected cable has no way to
                // reconnect from here.
                gtk::Box {
                    add_css_class: "network-wired-row",
                    #[watch]
                    set_visible: model.wired_connected,

                    gtk::Image {
                        add_css_class: "revealer-button-icon-label-icon",
                        set_margin_end: 12,
                        set_icon_name: Some("network-wired-symbolic"),
                    },

                    gtk::Label {
                        add_css_class: "label-small",
                        set_label: &t!("network-wired"),
                        set_halign: gtk::Align::Start,
                        set_hexpand: true,
                    },
                },

                #[local_ref]
                active_network_widget -> gtk::Box {
                    #[watch]
                    set_visible: model.wifi_connected,
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 10,

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 10,
                    set_hexpand: true,
                    set_halign: gtk::Align::Center,

                    gtk::Box {
                        set_width_request: 30,
                    },

                    gtk::Label {
                        add_css_class: "label-large-bold-variant",
                        set_label: &t!("network-wireguard-connections"),
                        set_justify: Justification::Center,
                    },

                    gtk::Button {
                        add_css_class: "ok-button-surface",
                        set_tooltip_text: Some(&t!("network-import-from-file")),
                        connect_clicked[sender] => move |_| {
                            sender.input(NetworkRevealedContentInput::ImportClicked);
                        },

                        #[name="image"]
                        gtk::Image {
                            set_hexpand: true,
                            set_vexpand: true,
                            set_halign: gtk::Align::Center,
                            set_valign: gtk::Align::Center,
                            set_icon_name: Some("plus-symbolic"),
                        }
                    },
                },

                gtk::Label {
                    add_css_class: "label-medium",
                    set_label: &t!("network-no-wireguard-connections"),
                    set_hexpand: true,
                    set_justify: Justification::Center,
                    #[watch]
                    set_visible: model.available_wg_count == 0,
                },

                model.wireguard_dynamic_box_controller.widget().clone() {},
            },

            #[name = "available_networks_container"]
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 10,

                gtk::Label {
                    add_css_class: "label-large-bold-variant",
                    set_label: &t!("network-available-networks"),
                    set_hexpand: true,
                    set_justify: Justification::Center,
                },

                gtk::Label {
                    add_css_class: "label-medium",
                    set_label: &t!("network-no-available-networks"),
                    set_hexpand: true,
                    set_justify: Justification::Center,
                    #[watch]
                    set_visible: model.available_network_count == 0 && !model.scanning,
                },

                model.available_networks_dynamic_box_controller.widget().clone() {},

                gtk::Label {
                    add_css_class: "label-medium",
                    set_label: &t!("network-scanning"),
                    set_hexpand: true,
                    set_justify: Justification::Center,
                    #[watch]
                    set_visible: model.scanning,
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_network_watcher(
            &sender,
            || NetworkRevealedContentCommandOutput::StateChanged,
            || NetworkRevealedContentCommandOutput::WifiChanged,
            || NetworkRevealedContentCommandOutput::WiredChanged,
        );

        spawn_wireguard_watcher(&sender, || {
            NetworkRevealedContentCommandOutput::WireguardChanged
        });

        let active_network_content = RevealerButtonIconLabelModel::builder()
            .launch(RevealerButtonIconLabelInit {
                label: t!("network-not-connected"),
                icon_name: "network-wireless-disabled-symbolic".to_string(),
                secondary_icon_name: "".to_string(),
            })
            .detach();

        let active_network_revealed_content = DisconnectButtonModel::builder().launch(()).detach();

        let active_network_button = RevealerButtonModel::builder()
            .launch(RevealerButtonInit {
                content: active_network_content,
                revealed_content: active_network_revealed_content,
            })
            .detach();

        let available_networks_dynamic_box_factory = DynamicBoxFactory::<Arc<AccessPoint>, Ssid> {
            id: Box::new(|item| item.ssid.get()),
            create: Box::new(move |item| {
                let available_network_content = RevealerButtonIconLabelModel::builder()
                    .launch(RevealerButtonIconLabelInit {
                        label: item.ssid.get().to_string(),
                        icon_name: get_wifi_icon_for_strength(item.strength.get()).to_string(),
                        secondary_icon_name: "".to_string(),
                    })
                    .detach();

                let access_point = item.clone();
                let available_network_revealed_content =
                    AvailableNetworkRevealedContentModel::builder()
                        .launch(AvailableNetworkRevealedContentInit { access_point })
                        .detach();

                let available_network_button = RevealerButtonModel::builder()
                    .launch(RevealerButtonInit {
                        content: available_network_content,
                        revealed_content: available_network_revealed_content,
                    })
                    .detach();

                Box::new(available_network_button) as Box<dyn GenericWidgetController>
            }),
            update: None,
        };

        let available_networks_dynamic_box_controller: Controller<
            DynamicBoxModel<Arc<AccessPoint>, Ssid>,
        > = DynamicBoxModel::builder()
            .launch(DynamicBoxInit {
                factory: available_networks_dynamic_box_factory,
                orientation: gtk::Orientation::Vertical,
                spacing: 0,
                transition_type: RevealerTransitionType::SlideDown,
                transition_duration_ms: 200,
                reverse: false,
                retain_entries: false,
                allow_drag_and_drop: false,
            })
            .detach();

        let wireguard_dynamic_box_factory = DynamicBoxFactory::<Arc<WireGuardTunnel>, String> {
            id: Box::new(|item| item.profile.uuid.get()),
            create: Box::new(move |item| {
                let icon_name;
                if item.active.get() {
                    icon_name = "shield-check-symbolic";
                } else {
                    icon_name = "";
                }
                let content = RevealerButtonIconLabelModel::builder()
                    .launch(RevealerButtonIconLabelInit {
                        label: item.profile.id.get().to_string(),
                        icon_name: icon_name.to_string(),
                        secondary_icon_name: "".to_string(),
                    })
                    .detach();

                let wg = item.clone();
                let revealed_content = WireguardRevealedContentModel::builder()
                    .launch(WireguardRevealedContentInit { wg })
                    .detach();

                let button = RevealerButtonModel::builder()
                    .launch(RevealerButtonInit {
                        content: content,
                        revealed_content: revealed_content,
                    })
                    .detach();

                Box::new(button) as Box<dyn GenericWidgetController>
            }),
            update: None,
        };

        let wireguard_dynamic_box_controller: Controller<
            DynamicBoxModel<Arc<WireGuardTunnel>, String>,
        > = DynamicBoxModel::builder()
            .launch(DynamicBoxInit {
                factory: wireguard_dynamic_box_factory,
                orientation: gtk::Orientation::Vertical,
                spacing: 0,
                transition_type: RevealerTransitionType::SlideDown,
                transition_duration_ms: 200,
                reverse: false,
                retain_entries: false,
                allow_drag_and_drop: false,
            })
            .detach();

        let model = NetworkRevealedContentModel {
            active_network_button,
            available_networks_dynamic_box_controller,
            wireguard_dynamic_box_controller,
            wifi_watcher_token: WatcherToken::new(),
            wired_watcher_token: WatcherToken::new(),
            wireguard_watcher_token: WatcherToken::new(),
            wifi_connected: false,
            wired_connected: false,
            available_network_count: 0,
            available_wg_count: 0,
            scanning: false,
        };

        let active_network_widget = model.active_network_button.widget();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NetworkRevealedContentInput::UpdateState => {
                let network = network_service();
                let wifi = network.wifi.get();
                let wifi_exists = wifi.is_some();
                self.wifi_connected = wifi.is_some_and(|w| w.ssid.get().is_some());
                self.wired_connected = network
                    .wired
                    .get()
                    .is_some_and(|w| w.connectivity.get() == NetworkStatus::Connected);

                // Always about Wi-Fi, even while wired is the primary
                // connection: the button's action disconnects Wi-Fi.
                let button = self.active_network_button.model();
                if let Some(label) = get_wifi_label(&network) {
                    button.content.widgets().label.set_label(&label);
                }
                button
                    .content
                    .widgets()
                    .image
                    .set_icon_name(get_wifi_icon(&network));

                widgets
                    .available_networks_container
                    .set_visible(wifi_exists);
            }
            NetworkRevealedContentInput::UpdateAvailableNetworks => {
                let network = network_service();

                if let Some(wifi) = network.wifi.get() {
                    let access_points: Vec<Arc<AccessPoint>> = wifi
                        .access_points
                        .get()
                        .iter()
                        .filter(|a| {
                            a.ssid.get().to_string() != wifi.ssid.get().unwrap_or("".to_string())
                        })
                        .cloned()
                        .collect();

                    self.available_network_count = access_points.len() as i16;
                    self.available_networks_dynamic_box_controller
                        .emit(DynamicBoxInput::SetItems(access_points))
                }
            }
            NetworkRevealedContentInput::SetScanning(scanning) => {
                self.scanning = scanning;
            }
            NetworkRevealedContentInput::Reset => {
                self.active_network_button
                    .emit(RevealerButtonInput::SetRevealed(false));
                self.available_networks_dynamic_box_controller
                    .model()
                    .for_each_entry(|_, entry| {
                        if let Some(ctrl) = entry.controller.as_ref().downcast_ref::<Controller<
                            RevealerButtonModel<
                                RevealerButtonIconLabelModel,
                                AvailableNetworkRevealedContentModel,
                            >,
                        >>() {
                            ctrl.emit(RevealerButtonInput::SetRevealed(false));
                            ctrl.model()
                                .revealed_content
                                .emit(AvailableNetworkRevealedContentInput::Reset);
                        }
                    });
                self.wireguard_dynamic_box_controller
                    .model()
                    .for_each_entry(|_, entry| {
                        if let Some(ctrl) = entry.controller.as_ref().downcast_ref::<Controller<
                            RevealerButtonModel<
                                RevealerButtonIconLabelModel,
                                WireguardRevealedContentModel,
                            >,
                        >>() {
                            ctrl.emit(RevealerButtonInput::SetRevealed(false));
                        }
                    })
            }
            NetworkRevealedContentInput::ImportClicked => {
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

                dialog.open(
                    None::<&gtk::Window>,
                    None::<&gtk::gio::Cancellable>,
                    move |result| {
                        if let Ok(file) = result {
                            if let Some(path) = file.path() {
                                tokio::spawn(async move {
                                    if let Err(e) = import_wireguard(&path).await {
                                        error!(error = %e, "cannot import WireGuard config");
                                    }
                                });
                            }
                        }
                    },
                );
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
            NetworkRevealedContentCommandOutput::StateChanged => {
                sender.input(NetworkRevealedContentInput::UpdateState);
            }
            NetworkRevealedContentCommandOutput::AvailableNetworksChanged => {
                sender.input(NetworkRevealedContentInput::UpdateAvailableNetworks);
                sender.input(NetworkRevealedContentInput::SetScanning(false));
            }
            NetworkRevealedContentCommandOutput::WifiChanged => {
                let token = self.wifi_watcher_token.reset();
                let token_clone = token.clone();
                spawn_wifi_watcher(&sender, token_clone, || {
                    NetworkRevealedContentCommandOutput::StateChanged
                });
                let token_clone = token.clone();
                spawn_available_wifi_networks_watcher(&sender, token_clone, || {
                    NetworkRevealedContentCommandOutput::AvailableNetworksChanged
                });
            }
            NetworkRevealedContentCommandOutput::WiredChanged => {
                let token = self.wired_watcher_token.reset();
                spawn_wired_watcher(&sender, token, || {
                    NetworkRevealedContentCommandOutput::StateChanged
                });
            }
            NetworkRevealedContentCommandOutput::WireguardChanged => {
                let token = self.wireguard_watcher_token.reset();
                spawn_wireguard_tunnels_watcher(&sender, token, || {
                    NetworkRevealedContentCommandOutput::WireguardTunnelsChanged
                });
            }
            NetworkRevealedContentCommandOutput::WireguardTunnelsChanged => {
                let Some(wg) = network_service().wireguard.get() else {
                    self.available_wg_count = 0;
                    return;
                };

                let tunnels = wg.tunnels.get();

                self.available_wg_count = tunnels.len() as i16;
                self.wireguard_dynamic_box_controller
                    .emit(DynamicBoxInput::SetItems(tunnels));

                self.wireguard_dynamic_box_controller
                    .model()
                    .for_each_entry(|id, entry| {
                        if let Some(ctrl) = entry.controller.as_ref().downcast_ref::<Controller<
                            RevealerButtonModel<
                                RevealerButtonIconLabelModel,
                                WireguardRevealedContentModel,
                            >,
                        >>() {
                            let tunnels = wg.tunnels.get();
                            let wg = tunnels.iter().find(|tun| tun.profile.uuid.get() == *id);

                            let Some(wg) = wg else {
                                return;
                            };

                            if wg.active.get() {
                                ctrl.model().content.emit(
                                    RevealerButtonIconLabelInput::SetPrimaryIconName(
                                        "shield-check-symbolic".to_string(),
                                    ),
                                );
                            } else {
                                ctrl.model().content.emit(
                                    RevealerButtonIconLabelInput::SetPrimaryIconName(
                                        "".to_string(),
                                    ),
                                );
                            }
                        }
                    })
            }
        }

        self.update_view(widgets, sender);
    }
}
