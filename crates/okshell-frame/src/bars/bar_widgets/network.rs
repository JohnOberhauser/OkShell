use crate::bars::click_actions::connect_click_actions;
use okshell_common::WatcherToken;
use okshell_config::schema::bars::{ClickActions, NetworkClickAction};
use okshell_utils::launch::run_shell_command;
use okshell_utils::network::{
    set_network_icon, spawn_network_watcher, spawn_wifi_watcher, spawn_wired_watcher,
    toggle_airplane_mode, toggle_networking,
};
use relm4::gtk::prelude::WidgetExt;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct NetworkModel {
    wifi_watcher_token: WatcherToken,
    wired_watcher_token: WatcherToken,
}

#[derive(Debug)]
pub(crate) enum NetworkInput {
    UpdateState,
}

#[derive(Debug)]
pub(crate) enum NetworkOutput {
    Clicked,
}

pub(crate) struct NetworkInit {
    pub clicks: ClickActions<NetworkClickAction>,
}

#[derive(Debug)]
pub(crate) enum NetworkCommandOutput {
    StateChanged,
    WifiChanged,
    WiredChanged,
}

#[relm4::component(pub)]
impl Component for NetworkModel {
    type CommandOutput = NetworkCommandOutput;
    type Input = NetworkInput;
    type Output = NetworkOutput;
    type Init = NetworkInit;

    view! {
        #[root]
        gtk::Button {
            set_css_classes: &["ok-button-surface", "ok-bar-widget", "network-bar-widget"],
            set_hexpand: false,
            set_vexpand: false,

            #[name="image"]
            gtk::Image {
                set_hexpand: true,
                set_vexpand: true,
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_network_watcher(
            &sender,
            || NetworkCommandOutput::StateChanged,
            || NetworkCommandOutput::WifiChanged,
            || NetworkCommandOutput::WiredChanged,
        );

        let model = NetworkModel {
            wifi_watcher_token: WatcherToken::new(),
            wired_watcher_token: WatcherToken::new(),
        };

        let widgets = view_output!();

        connect_click_actions(&root, params.clicks, move |click| match click.action {
            NetworkClickAction::Nothing => {}
            NetworkClickAction::OpenMenu => {
                sender.output(NetworkOutput::Clicked).unwrap_or_default();
            }
            NetworkClickAction::ToggleNetworking => {
                tokio::spawn(toggle_networking());
            }
            NetworkClickAction::ToggleAirplaneMode => {
                tokio::spawn(toggle_airplane_mode());
            }
            NetworkClickAction::RunCommand => run_shell_command(&click.command),
        });

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NetworkInput::UpdateState => {
                set_network_icon(&widgets.image);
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
            NetworkCommandOutput::StateChanged => sender.input(NetworkInput::UpdateState),
            NetworkCommandOutput::WifiChanged => {
                let token = self.wifi_watcher_token.reset();
                spawn_wifi_watcher(&sender, token, || NetworkCommandOutput::StateChanged);
            }
            NetworkCommandOutput::WiredChanged => {
                let token = self.wired_watcher_token.reset();
                spawn_wired_watcher(&sender, token, || NetworkCommandOutput::StateChanged);
            }
        }
    }
}
