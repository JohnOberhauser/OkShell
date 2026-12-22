use crate::common_widgets::hyprland_focus;
use crate::common_widgets::revealer_row::revealer_row::{
    RevealerRowInit, RevealerRowInput, RevealerRowModel, RevealerRowOutput,
};
use crate::common_widgets::revealer_row::revealer_row_label::{
    RevealerRowLabelInit, RevealerRowLabelModel,
};
use crate::menus::menu_widgets::network::network_revealed_content::{
    NetworkRevealedContentInit, NetworkRevealedContentInput, NetworkRevealedContentModel,
    NetworkRevealedContentOutput,
};
use okshell_common::WatcherToken;
use okshell_config::schema::menus::NetworkMenuWidgetConfig;
use okshell_i18n::t;
use okshell_services::{network_service, networking_service};
use okshell_utils::network::{
    is_networking_enabled, set_network_icon, set_network_label, spawn_network_watcher,
    spawn_wifi_watcher, spawn_wired_watcher, spawn_wireguard_tunnels_watcher,
    spawn_wireguard_watcher,
};
use okshell_utils::shell_apps::SETTINGS_CLASS;
use relm4::gtk::glib;
use relm4::gtk::prelude::WidgetExt;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::time::Duration;
use tokio::select;

pub(crate) struct NetworkMenuWidgetModel {
    always_expanded: bool,
    /// The row is showing, so Wi-Fi scans should be running.
    scanning: bool,
    /// Last seen "Wi-Fi can scan" state (networking and radio on), to spot
    /// it coming back.
    wifi_usable: bool,
    revealer_row: Controller<RevealerRowModel<RevealerRowLabelModel, NetworkRevealedContentModel>>,
    wifi_watcher_token: WatcherToken,
    wired_watcher_token: WatcherToken,
    wireguard_watcher_token: WatcherToken,
    scan_token: WatcherToken,
}

#[derive(Debug)]
pub(crate) enum NetworkMenuWidgetInput {
    UpdateState,
    RevealerRowRevealed,
    RevealerRowHidden,
    ActionButtonClicked,
    OpenSettingsClicked,
    ResetChildren,
    ParentRevealChanged(bool),
}

#[derive(Debug)]
pub(crate) enum NetworkMenuWidgetOutput {
    CloseMenu,
}

pub(crate) struct NetworkMenuWidgetInit {
    pub config: NetworkMenuWidgetConfig,
}

#[derive(Debug)]
pub(crate) enum NetworkMenuWidgetCommandOutput {
    StateChanged,
    WifiChanged,
    WiredChanged,
    WireguardChanged,
}

#[relm4::component(pub)]
impl Component for NetworkMenuWidgetModel {
    type CommandOutput = NetworkMenuWidgetCommandOutput;
    type Input = NetworkMenuWidgetInput;
    type Output = NetworkMenuWidgetOutput;
    type Init = NetworkMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "network-menu-widget",

            model.revealer_row.widget().clone() {},
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_network_watcher(
            &sender,
            || NetworkMenuWidgetCommandOutput::StateChanged,
            || NetworkMenuWidgetCommandOutput::WifiChanged,
            || NetworkMenuWidgetCommandOutput::WiredChanged,
        );

        spawn_wireguard_watcher(&sender, || NetworkMenuWidgetCommandOutput::WireguardChanged);

        let row_content = RevealerRowLabelModel::builder()
            .launch(RevealerRowLabelInit {
                label: t!("network-no-connection"),
            })
            .detach();

        let network_revealed_content = NetworkRevealedContentModel::builder()
            .launch(NetworkRevealedContentInit {})
            .forward(sender.input_sender(), |msg| match msg {
                NetworkRevealedContentOutput::OpenSettings => {
                    NetworkMenuWidgetInput::OpenSettingsClicked
                }
            });

        let revealer_row =
            RevealerRowModel::<RevealerRowLabelModel, NetworkRevealedContentModel>::builder()
                .launch(RevealerRowInit {
                    icon_name: "network-wireless-disabled-symbolic".into(),
                    action_button_sensitive: false,
                    always_revealed: params.config.always_expanded,
                    content: row_content,
                    revealed_content: network_revealed_content,
                })
                .forward(sender.input_sender(), |msg| match msg {
                    RevealerRowOutput::ActionButtonClicked => {
                        NetworkMenuWidgetInput::ActionButtonClicked
                    }
                    RevealerRowOutput::Revealed => NetworkMenuWidgetInput::RevealerRowRevealed,
                    RevealerRowOutput::Hidden => NetworkMenuWidgetInput::RevealerRowHidden,
                });

        let model = NetworkMenuWidgetModel {
            always_expanded: params.config.always_expanded,
            scanning: false,
            wifi_usable: false,
            revealer_row,
            wifi_watcher_token: WatcherToken::new(),
            wired_watcher_token: WatcherToken::new(),
            wireguard_watcher_token: WatcherToken::new(),
            scan_token: WatcherToken::new(),
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        _widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NetworkMenuWidgetInput::UpdateState => {
                set_network_icon(&self.revealer_row.widgets().action_icon_image);
                set_network_label(&self.revealer_row.model().content.widgets().label);

                self.revealer_row
                    .emit(RevealerRowInput::SetActionButtonSensitive(
                        networking_service().is_some(),
                    ));

                let wifi_usable = is_networking_enabled()
                    && network_service()
                        .wifi
                        .get()
                        .is_some_and(|wifi| wifi.enabled.get());
                if wifi_usable && !self.wifi_usable && self.scanning {
                    // Scans fail while networking or the radio is off;
                    // restart them now.
                    sender.input(NetworkMenuWidgetInput::RevealerRowRevealed);
                }
                self.wifi_usable = wifi_usable;
            }
            NetworkMenuWidgetInput::RevealerRowRevealed => {
                self.scanning = true;
                let network = network_service();
                if let Some(wifi) = network.wifi.get() {
                    self.revealer_row
                        .model()
                        .revealed_content
                        .emit(NetworkRevealedContentInput::SetScanning(true));
                    let sender = self.revealer_row.model().revealed_content.sender().clone();

                    let token = self.scan_token.reset(); // cancel previous, get new token
                    tokio::spawn(async move {
                        let _ = wifi.device.request_scan().await;
                        select! {
                            _ = tokio::time::sleep(Duration::from_secs(15)) => {
                                glib::idle_add_once(move || {
                                    sender.emit(NetworkRevealedContentInput::SetScanning(false));
                                });
                            }
                            _ = token.cancelled() => {}
                        }
                        loop {
                            select! {
                                _ = tokio::time::sleep(Duration::from_secs(30)) => {
                                    let _ = wifi.device.request_scan().await;
                                }
                                _ = token.cancelled() => return,
                            }
                        }
                    });
                }
            }
            NetworkMenuWidgetInput::RevealerRowHidden => {
                self.scanning = false;
                sender.input(NetworkMenuWidgetInput::ResetChildren);
            }
            NetworkMenuWidgetInput::ActionButtonClicked => {
                // Turns all networking off or on (`nmcli networking`), not
                // just the Wi-Fi radio.
                if let Some(networking) = networking_service() {
                    let enable = !networking.enabled();
                    tokio::spawn(async move {
                        let _ = networking.set_enabled(enable).await;
                    });
                }
            }
            NetworkMenuWidgetInput::OpenSettingsClicked => {
                let _ = sender.output(NetworkMenuWidgetOutput::CloseMenu);
                okshell_settings::open_network_settings();
                // If it was already open, it may be on another workspace.
                hyprland_focus::focus_class(SETTINGS_CLASS);
            }
            NetworkMenuWidgetInput::ResetChildren => {
                self.scan_token.reset();
                self.revealer_row
                    .model()
                    .revealed_content
                    .emit(NetworkRevealedContentInput::Reset);
            }
            NetworkMenuWidgetInput::ParentRevealChanged(revealed) => {
                if !revealed {
                    sender.input(NetworkMenuWidgetInput::ResetChildren);
                    self.revealer_row.emit(RevealerRowInput::SetRevealed(false))
                } else if self.always_expanded {
                    // Always-expanded rows start scanning when the menu opens.
                    self.revealer_row.emit(RevealerRowInput::SetRevealed(true))
                }
            }
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NetworkMenuWidgetCommandOutput::StateChanged => {
                sender.input(NetworkMenuWidgetInput::UpdateState)
            }
            NetworkMenuWidgetCommandOutput::WifiChanged => {
                let token = self.wifi_watcher_token.reset();
                spawn_wifi_watcher(&sender, token, || {
                    NetworkMenuWidgetCommandOutput::StateChanged
                });
            }
            NetworkMenuWidgetCommandOutput::WiredChanged => {
                let token = self.wired_watcher_token.reset();
                spawn_wired_watcher(&sender, token, || {
                    NetworkMenuWidgetCommandOutput::StateChanged
                });
            }
            NetworkMenuWidgetCommandOutput::WireguardChanged => {
                let token = self.wireguard_watcher_token.reset();
                spawn_wireguard_tunnels_watcher(&sender, token, || {
                    NetworkMenuWidgetCommandOutput::StateChanged
                });
            }
        }
    }
}
